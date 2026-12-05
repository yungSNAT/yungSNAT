#!/usr/bin/env bash
# Rewrites the list between the release markers in a README: the latest
# published release of each active repository the README lists as
# '- [Name](https://github.com/yungSNAT/Name)', newest first.
# Rows marked '(archived)' are skipped without querying the API; a repository
# that also has an unmarked row is still listed.
# A listed repository with no published release is named on stderr and left
# out; any other API failure stops the script before the README is written.
# Shell, not Rust: the profile's only other code is shell, and the workflow
# runs this with no build step. Needs an authenticated gh and GNU date.
set -euo pipefail
export LC_ALL=C

readme=${1:?usage: update.sh README.md}
script_dir=$(cd "$(dirname "$0")" && pwd)
bullet_repos="$script_dir/../lib/bullet-repos.awk"
if [ ! -f "$bullet_repos" ]; then
  echo "::error::Missing $bullet_repos." >&2
  exit 2
fi
start='<!-- releases:start -->'
end='<!-- releases:end -->'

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

jq_row='[.published_at, .tag_name, .html_url] | @tsv'

fetch_releases() {
  while read -r name; do
    if out=$(gh api "repos/yungSNAT/$name/releases/latest" --jq "$jq_row" 2>"$work/err"); then
      printf '%s\t%s\n' "$out" "$name" >>"$work/rows"
    elif grep -qF '(HTTP 404)' "$work/err" && gh api "repos/yungSNAT/$name" --jq .id >/dev/null; then
      echo "$name: no published release" >&2
    else
      cat "$work/err" >&2
      echo "::error::Could not read $name's latest release." >&2
      exit 1
    fi
  done
}
fetch_releases <<<"$repos"

touch "$work/rows"
write_release_list() {
  local invalid_tag_path='^/|/$|//|(^|/)\.\.?(/|$)'
  while IFS=$'\t' read -r published tag url name; do
    # read merges adjacent tabs, so an empty field leaves the last one empty.
    if [ -z "$published" ] || [ -z "$tag" ] || [ -z "$url" ] || [ -z "$name" ]; then
      echo "::error::A latest release lacks a date, tag or URL: $published $tag $url $name" >&2
      exit 1
    fi
    prefix="https://github.com/yungSNAT/$name/releases/tag/"
    path=${url%%[?#]*}
    tag_path=${path#"$prefix"}
    tag_path=${tag_path//%2[eE]/.}
    tag_path=${tag_path//%2[fF]/\/}
    # A backslash here is @tsv's escape for a tab or newline in the URL.
    if [[ $path != "$prefix"* || -z $tag_path || $url =~ [[:space:]\<\>\\] || $tag_path =~ $invalid_tag_path ]]; then
      echo "::error::$name's release URL is not a plain link: $url" >&2
      exit 1
    fi
    # An assignment, so a date that does not parse stops the script.
    day=$(date -u -d "$published" '+%-d %b %Y')
    # Escape the label and path. Entity-escape suffix ampersands so query separators survive.
    label=$(printf '%s %s' "$name" "$tag" | sed 's/[][\\`*_~<>&]/\\&/g')
    suffix=${url#"$path"}
    url=${path//&/%26}${suffix//&/\&amp;}
    url=${url//(/%28}
    printf -- '- %s: [%s](%s)\n' "$day" "$label" "${url//)/%29}"
  done
}
sort -r "$work/rows" | write_release_list >"$work/list"

awk -f "$script_dir/read-release-list.awk" -v s="$start" -v e="$end" "$readme" >"$work/old"
if cmp -s "$work/old" "$work/list"; then
  exit 0
fi

awk -f "$script_dir/write-release-list.awk" \
  -v s="$start" -v e="$end" -v list="$work/list" \
  "$readme" >"$work/readme"
cat "$work/readme" >"$readme"
