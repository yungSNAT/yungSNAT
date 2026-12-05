#!/usr/bin/env bash
# Rewrites the list between the activity markers in a README: the 8 most
# recently merged pull requests that the account opened in the active
# repositories the README lists as '- [Name](https://github.com/yungSNAT/Name)',
# newest first, each as 'date: [Repo #n](link): title'.
# Public repositories only; a title is cut at 72 characters and made inert
# Markdown. If the search fails, the README is left as it is: a transient
# failure of the last search (server error, rate limit, network, or results
# that cannot prove the list, partial results included) logs a notice and
# exits 0; any other failure, including an empty answer or nothing to list,
# warns and exits 1, as update.sh does for a failed API call.
# Shell, not Rust: it sits beside update.sh, which runs in the same job with no
# build step. Needs an authenticated gh and jq.
set -euo pipefail
export LC_ALL=C

readme=${1:?usage: activity.sh README.md}
script_dir=$(cd "$(dirname "$0")" && pwd)
bullet_repos="$script_dir/../lib/bullet-repos.awk"
if [ ! -f "$bullet_repos" ]; then
  echo "::error::Missing $bullet_repos." >&2
  exit 2
fi
start='<!-- activity:start -->'
end='<!-- activity:end -->'

# Exactly one start marker, then exactly one end marker.
if ! awk -f "$script_dir/../lib/release-markers.awk" -v s="$start" -v e="$end" "$readme"; then
  echo "::error::$readme needs one '$start' line followed by one '$end' line." >&2
  exit 2
fi
repos=$(awk -f "$bullet_repos" -v only_active=1 "$readme")
if [ -z "$repos" ]; then
  echo "::error::$readme lists no yungSNAT repository." >&2
  exit 2
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
: >"$work/err"

# The query already limits results to public repositories and to the account's
# own merged pull requests. The filter below repeats those limits and keeps
# only the repositories the README lists, so a private or unlisted repository
# or a bot's pull request cannot appear even if the query's meaning changes.
# Search sorts by update time, not merge time, so the 100 results can miss a
# merge that was updated before the least recently updated result. Rows are
# written only when the results prove them: the search finished (a timeout
# returns partial results), and it returned every match or the 8th row merged
# after that result was updated.
# The date is built from the timestamp's fields: no locale, no GNU date.
jq_list='
def clean: gsub("[\\p{Cc}\\p{Cf}\\p{Zl}\\p{Zp}]"; " ") | gsub(" +"; " ") | sub("^ "; "") | sub(" $"; "");
def short: if length > 72 then (.[:73] | sub("\\s+\\S*$"; "")) + "…" else . end;
def escape: gsub("(?<c>[\\[\\]\\\\`*_~<>&()\"\\x27|:])"; "\\" + .c) | gsub("\\\\://"; "<span>:</span>//") | gsub("(?<w>www)\\."; "\(.w)<span>.</span>"; "i") | gsub("(?<c>[$@])"; "<span>\(.c)</span>");
def month: ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"][.];
($repos | split("\n")) as $listed
| ((.total_count | tonumber) <= (.items | length)) as $complete
| if .incomplete_results != false then "partial search results: the list could not be confirmed\n" | halt_error(1) else . end
| ([.items[].updated_at | fromdateiso8601] | min) as $floor
| [ .items[]
    | select(.pull_request.merged_at != null and .user.login == "yungSNAT")
    | (.repository_url | ltrimstr("https://api.github.com/repos/yungSNAT/")) as $repo
    | select($repo | IN($listed[]))
    | { merged: (.pull_request.merged_at | fromdateiso8601), repo: $repo, n: .number, title: (.title | clean | short | escape) } ]
| sort_by([.merged, .repo, .n]) | reverse | .[:8]
| if length == 8 and ($complete or .[7].merged > $floor) or ($complete and length > 0 and $since == "") then
    .[] | (.merged | gmtime) as $t
    | "- \($t[2]) \($t[1] | month) \($t[0]): [\(.repo | escape) #\(.n)](https://github.com/yungSNAT/\(.repo)/pull/\(.n)): \(.title)"
  elif $since != "" then "fewer than 8 listed merges since \($since)\n" | halt_error(1)
  elif length == 0 then "no merged pull request of a listed repository\n" | halt_error(1)
  else "the newest merges could not be confirmed: recently updated pull requests fill the results\n" | halt_error(1)
  end'

query='is:pr is:merged is:public user:yungSNAT author:yungSNAT'
# jq -e fails on an empty answer. Only the last search's errors are kept.
search() {
  : >"$work/err"
  gh api -X GET search/issues -f q="$query${1:+ merged:>=$1}" -f sort=updated -f order=desc -f per_page=100 2>>"$work/err" |
    jq -er --arg repos "$repos" --arg since "$1" "$jq_list" 2>>"$work/err"
}
# Merges since yesterday first, so older pull requests updated since cannot
# crowd them out; all merges when fewer than 8 are that recent.
if ! { since=$(jq -nr 'now - 86400 | strftime("%Y-%m-%d")') && { search "$since" || search ''; }; } >"$work/list"; then
  cat "$work/err" >&2
  if grep -Eq 'HTTP (5[0-9][0-9]|429)|rate limit|error connecting|timeout|could not be confirmed' "$work/err"; then
    echo "::notice::Could not list recent merged pull requests; the section is unchanged." >&2
    exit 0
  fi
  echo "::warning::Could not list recent merged pull requests; the section is unchanged." >&2
  exit 1
fi

awk -f "$script_dir/read-release-list.awk" -v s="$start" -v e="$end" "$readme" >"$work/old"
if cmp -s "$work/old" "$work/list"; then
  exit 0
fi

awk -f "$script_dir/write-release-list.awk" \
  -v s="$start" -v e="$end" -v list="$work/list" \
  "$readme" >"$work/readme"
cat "$work/readme" >"$readme"
