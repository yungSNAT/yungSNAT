#!/usr/bin/env bash
# Rewrites the list between the release markers in a README: the latest
# published release of each active repository the README lists as
# '- [Name](https://github.com/yungSNAT/Name)', newest first, dated, with the
# release's downloads: the sum of its assets' download counts, leaving out
# checksums, signatures, certificates, SBOMs, provenance, update metadata and
# the package-manager manifests and install scripts that fetch an archive
# (which is counted itself).
# The counts change daily, so the README is rewritten only when the list
# itself changed (a release or tag) or its 'counts as of' date is 7 or more
# days old (UTC), so a failed run heals the next day and a manual run works;
# a rewrite also sets the README's one 'counts as of <d Mon yyyy>' date.
# PROFILE_TODAY (YYYY-MM-DD) sets 'today' for tests; it defaults to the UTC
# date.
# Rows marked '(archived)' are skipped without querying the API; a repository
# that also has an unmarked row is still listed.
# A listed repository with no published release is named on stderr and left
# out; any other API failure stops the script before the README is written.
# Shell, not Rust: the profile's only other code is shell, and the workflow
# runs this with no build step. Needs an authenticated gh and GNU date.
set -euo pipefail
export LC_ALL=C

readme=${1:?usage: update.sh README.md}
today=${PROFILE_TODAY:-$(date -u +%F)}
stamp=$(date -u -d "$today" '+%-d %b %Y')
dated='counts as of [0-9][0-9]* [A-Z][a-z][a-z] [0-9][0-9][0-9][0-9]'
script_dir=$(cd "$(dirname "$0")" && pwd)
bullet_repos="$script_dir/../lib/bullet-repos.awk"
if [ ! -f "$bullet_repos" ]; then
  echo "::error::Missing $bullet_repos." >&2
  exit 2
fi
start='<!-- releases:start -->'
end='<!-- releases:end -->'

# Exactly one start marker, then exactly one end marker.
if ! awk -v s="$start" -v e="$end" '
  { sub(/\r$/, "") }
  $0 == s { ns++; if (ne) bad = 1 }
  $0 == e { ne++ }
  END { exit !(ns == 1 && ne == 1 && !bad) }' "$readme"; then
  echo "::error::$readme needs one '$start' line followed by one '$end' line." >&2
  exit 2
fi
if [ "$(grep -o "$dated" "$readme" | wc -l)" -ne 1 ]; then
  echo "::error::$readme needs one line with 'counts as of <d Mon yyyy>'." >&2
  exit 2
fi

repos=$(awk -f "$bullet_repos" -v only_active=1 "$readme")
if [ -z "$repos" ]; then
  echo "::error::$readme lists no yungSNAT repository." >&2
  exit 2
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The row update.sh reads: date, tag, URL and the downloads of the files a
# person installs.
jq_row='[.published_at, .tag_name, .html_url,
  ([.assets[] | select(.name | test("\\.(sha256|sha512|sha1|md5|sig|asc|pem|crt|bundle|minisig|sbom|zsync|json|jsonl|yaml|yml|rb|sh|ps1|txt|cert|sigstore|spdx)$|(^|[-_.])(checksums|SHA256SUMS|SHA512SUMS|SHASUMS256)$"; "i") | not) | .download_count] | add // 0)
] | @tsv'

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
  while IFS=$'\t' read -r published tag url downloads name; do
    # read merges adjacent tabs, so an empty field leaves the last one empty.
    if [ -z "$published" ] || [ -z "$tag" ] || [ -z "$url" ] || [ -z "$downloads" ] || [ -z "$name" ]; then
      echo "::error::A latest release lacks a date, tag, URL or download count: $published $tag $url $downloads $name" >&2
      exit 1
    fi
    if [[ ! $downloads =~ ^[0-9]+$ ]]; then
      echo "::error::$name's download count is not a whole number: $downloads" >&2
      exit 1
    fi
    # A backslash here is @tsv's escape for a tab or newline in the URL.
    if [[ $url != "https://github.com/yungSNAT/$name/releases/"* || $url =~ [[:space:]\<\>\\] ]]; then
      echo "::error::$name's release URL is not a plain link: $url" >&2
      exit 1
    fi
    # An assignment, so a date that does not parse stops the script.
    day=$(date -u -d "$published" '+%-d %b %Y')
    # Backslash-escape Markdown and entities in the link text; percent-encode
    # parentheses and ampersands in the URL.
    label=$(printf '%s %s' "$name" "$tag" | sed 's/[][\\`*_~<>&]/\\&/g')
    url=${url//&/%26}
    url=${url//(/%28}
    # Thousands separators by hand: LC_ALL=C gives printf none.
    count=$(printf '%s' "$downloads" | sed -e ':a' -e 's/\([0-9]\)\([0-9]\{3\}\)\($\|,\)/\1,\2\3/' -e 'ta')
    noun=downloads
    [ "$downloads" = 1 ] && noun=download
    printf -- '- %s: [%s](%s), %s %s\n' "$day" "$label" "${url//)/%29}" "$count" "$noun"
  done
}
sort -r "$work/rows" | write_release_list >"$work/list"

# Keep the README unless the list without its counts changed or its counts are 7 days old.
uncounted() { sed -e 's/\r$//' -e 's/, [0-9,]* downloads\{0,1\}$//'; }
old=$(awk -v s="$start" -v e="$end" '{ sub(/\r$/, "") } $0 == e { exit } inside; $0 == s { inside = 1 }' "$readme" | uncounted)
asof=$(grep -o "$dated" "$readme" | cut -c14-)
if ! asof_s=$(date -u -d "$asof" +%s); then
  echo "::error::$readme has a '$asof' date that does not parse." >&2
  exit 2
fi
age=$((($(date -u -d "$today" +%s) - asof_s) / 86400))
if [ "$age" -ge 0 ] && [ "$age" -lt 7 ] && [ "$old" = "$(uncounted <"$work/list")" ]; then
  echo 'The release list is unchanged; its counts are rewritten weekly.' >&2
  exit 0
fi

awk -v s="$start" -v e="$end" -v list="$work/list" -v stamp="counts as of $stamp" -v dated="$dated" '
  { marker = $0; sub(/\r$/, "", marker); sub(dated, stamp) }
  marker == s {
    print
    cr = substr($0, length(s) + 1)
    while ((getline line < list) > 0) print line cr
    skip = 1
    next
  }
  marker == e { skip = 0 }
  !skip' "$readme" >"$work/readme"
cat "$work/readme" >"$readme"
