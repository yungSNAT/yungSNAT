#!/usr/bin/env bash
# Rewrites the list between the activity markers in a README: the 8 most
# recently merged pull requests that the account opened in the active
# repositories the README lists as '- [Name](https://github.com/yungSNAT/Name)',
# newest first, each as 'date: [Repo #n](link): title'.
# One search call, public repositories only; a title is cut at 72 characters and
# its Markdown escaped. If the call fails or finds nothing to list, a notice is
# logged and the README is left as it is: a stale list beats a broken profile.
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

# The query already limits results to public repositories and to the account's
# own merged pull requests. The filter below repeats those limits and keeps
# only the repositories the README lists, so a private or unlisted repository
# or a bot's pull request cannot appear even if the query's meaning changes.
# The date is built from the timestamp's fields: no locale, no GNU date.
jq_list='
def clean: gsub("[\\p{Cc}]"; " ") | gsub(" +"; " ") | sub("^ "; "") | sub(" $"; "");
def short: if length > 72 then (.[:73] | sub("\\s+\\S*$"; "")) + "…" else . end;
def escape: gsub("(?<c>[\\[\\]\\\\`*_~<>&])"; "\\" + .c);
def month: ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"][.];
($repos | split("\n")) as $listed
| [ .items[]
    | select(.pull_request.merged_at != null and .user.login == "yungSNAT")
    | (.repository_url | ltrimstr("https://api.github.com/repos/yungSNAT/")) as $repo
    | select($repo | IN($listed[]))
    | { merged: .pull_request.merged_at, repo: $repo, n: .number, title: (.title | clean | short | escape) } ]
| sort_by([.merged, .repo, .n]) | reverse | .[:8][]
| (.merged | fromdateiso8601 | gmtime) as $t
| "- \($t[2]) \($t[1] | month) \($t[0]): [\(.repo | escape) #\(.n)](https://github.com/yungSNAT/\(.repo)/pull/\(.n)): \(.title)"'

query='is:pr is:merged is:public user:yungSNAT author:yungSNAT'
if ! { gh api -X GET search/issues -f q="$query" -f sort=updated -f order=desc -f per_page=100 | jq -r --arg repos "$repos" "$jq_list" >"$work/list"; } 2>"$work/err" || [ ! -s "$work/list" ]; then
  cat "$work/err" >&2
  echo "::notice::Could not list recent merged pull requests; the section is unchanged." >&2
  exit 0
fi

awk -f "$script_dir/read-release-list.awk" -v s="$start" -v e="$end" "$readme" >"$work/old"
if cmp -s "$work/old" "$work/list"; then
  exit 0
fi

awk -f "$script_dir/write-release-list.awk" \
  -v s="$start" -v e="$end" -v list="$work/list" \
  "$readme" >"$work/readme"
cat "$work/readme" >"$readme"
