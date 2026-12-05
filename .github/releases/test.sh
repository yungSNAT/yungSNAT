#!/usr/bin/env bash
# Runs update.sh against a stub gh. Exits non-zero on any failure.
set -euo pipefail

update="$(cd "$(dirname "$0")" && pwd)/update.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

# The stub answers 'gh api repos/yungSNAT/<name>[/releases/latest] --jq <expr>'
# from $work/fixtures/<name>: release JSON, which it runs through the real jq
# with update.sh's expression, or 404 (no release), 500 (a failure) or
# missing (no such repository).
mkdir -p "$work/bin" "$work/fixtures"
cat >"$work/bin/gh" <<'EOF'
#!/usr/bin/env bash
path=${2#repos/yungSNAT/}
name=${path%/releases/latest}
answer=$(cat "$FIXTURES/$name" 2>/dev/null || echo missing)
if [ "$path" = "$name" ]; then
  [ "$answer" != missing ] && { echo 1; exit 0; }
  answer=404
elif [ "$answer" = missing ]; then
  answer=404
fi
case $answer in
  404) echo 'gh: Not Found (HTTP 404)' >&2; exit 1 ;;
  500) echo 'gh: Server Error (HTTP 500)' >&2; exit 1 ;;
  *) printf '%s\n' "$answer" | jq -r "$4" ;;
esac
EOF
chmod +x "$work/bin/gh"
export PATH="$work/bin:$PATH" FIXTURES="$work/fixtures"

fixture() { printf '%s\n' "$2" >"$FIXTURES/$1"; }
# release NAME DATE TAG URL ASSETS: ASSETS is a JSON array.
release() {
  printf '{"published_at":"%s","tag_name":"%s","html_url":"%s","assets":%s}\n' "$2" "$3" "$4" "$5" >"$FIXTURES/$1"
}
new_url=https://github.com/yungSNAT/New/releases/tag/v1.2.0-1
new() { release New 2026-11-14T02:43:49Z v1.2.0-1 "$new_url" "${1:-[]}"; }
release Old 2026-11-12T11:56:41Z v0.1.0 https://github.com/yungSNAT/Old/releases/tag/v0.1.0 '[]'
new
fixture Unreleased 404
fixture Archived 500

readme() {
  cat >"$work/README.md" <<EOF
# Profile

- [Old](https://github.com/yungSNAT/Old): an old tool.
- [Unreleased](https://github.com/yungSNAT/Unreleased): no release.
- [New](https://github.com/yungSNAT/New): a newer fork.
- [Archived](https://github.com/yungSNAT/Archived): kept for history (archived).
- [Old](https://github.com/yungSNAT/Old) again.
- [Other](https://github.com/someone/Other): not ours.

## Latest releases

Latest releases.
<!-- releases:start -->
- stale line
$1
EOF
}

listed() {
  printf 'Latest releases.\n<!-- releases:start -->\n- 14 Nov 2026: [New %s](%s)\n- 12 Nov 2026: [Old v0.1.0](https://github.com/yungSNAT/Old/releases/tag/v0.1.0)\n<!-- releases:end -->\nAfter.' "${2:-v1.2.0-1}" "${1:-$new_url}"
}
want_list=$(listed)

# expect: runs update.sh on README.md and compares its exit status; a
# failure must leave the README unchanged. With a third argument, also
# compares the README from the intro line on. Leaves the script's output
# in $out.
expect() {
  local want=$1 name=$2 got=0
  cp "$work/README.md" "$work/before"
  out=$(bash "$update" "$work/README.md" 2>&1) || got=$?
  if [ "$got" -ne "$want" ]; then
    echo "FAIL $name: exit $got, want $want"
    printf '%s\n' "$out" | sed 's/^/     /'
    failures=$((failures + 1))
  elif [ "$want" -ne 0 ] && ! cmp -s "$work/README.md" "$work/before"; then
    echo "FAIL $name: the README changed"
    failures=$((failures + 1))
  elif [ $# -ge 3 ] && [ "$(sed -n '/^Latest releases[.]/,$p' "$work/README.md")" != "$3" ]; then
    echo "FAIL $name: README differs"
    sed 's/^/     /' "$work/README.md"
    failures=$((failures + 1))
  else
    echo "ok   $name"
  fi
}

readme $'<!-- releases:end -->\nAfter.'
expect 0 'newest first, unreleased and duplicate and foreign links left out' "$want_list"
[[ $out == *'Unreleased: no published release'* ]] || { echo 'FAIL the unreleased repository is not named'; failures=$((failures + 1)); }
expect 0 'a second run changes nothing' "$want_list"

new '[{"name":"new.zip","download_count":2000}]'
expect 0 'a change in asset downloads leaves the release list unchanged' "$want_list"
sed '/^- [0-9]/s/$/, 2,000 downloads/' "$work/README.md" >"$work/README.tmp" && mv "$work/README.tmp" "$work/README.md"
expect 0 'refresh removes existing counts from release rows' "$want_list"
release New 2026-11-14T02:43:49Z v1.2.0-1 "${new_url}-updated" '[]'
expect 0 'a changed release link is refreshed' "$(listed "${new_url}-updated")"
new

readme $'<!-- releases:end -->\nAfter.'
sed 's/$/\r/' "$work/README.md" >"$work/input-crlf"
mv "$work/input-crlf" "$work/README.md"
expect 0 'CRLF markers are accepted'
sed 's/$/\r/' <<<"$want_list" >"$work/want-crlf"
if ! sed -n '/^Latest releases[.]/,$p' "$work/README.md" | cmp -s "$work/want-crlf" -; then
  echo 'FAIL the CRLF release list was not updated with its original line endings'
  failures=$((failures + 1))
fi

fixture Unreleased 500
readme $'<!-- releases:end -->\nAfter.'
expect 1 'an API failure fails'
fixture Unreleased 404

rm "$FIXTURES/Unreleased"
readme $'<!-- releases:end -->\nAfter.'
expect 1 'a listed repository that does not exist fails'
fixture Unreleased 404

readme $'<!-- releases:end -->\nAfter.'
awk '/^## Latest releases$/ { print "- [New](https://github.com/yungSNAT/New): an older copy (archived)." } { print }' "$work/README.md" >"$work/README.tmp" && mv "$work/README.tmp" "$work/README.md"
expect 0 'an archived row does not hide the same repository listed as live' "$want_list"

readme $'<!-- releases:end -->\nAfter.'
awk '/^- \[New\]/ { print "- [New](https://github.com/yungSNAT/New): an older copy (archived)." } { print }' "$work/README.md" >"$work/README.tmp" && mv "$work/README.tmp" "$work/README.md"
expect 0 'an archived row before a live row does not hide the repository' "$want_list"

readme $'<!-- releases:end -->\nAfter.'
sed 's|https://github\.com/yungSNAT/New)|https://github.com/yungSNAT/New.git)|' "$work/README.md" >"$work/README.tmp" && mv "$work/README.tmp" "$work/README.md"
expect 0 'a .git suffixed repository bullet is still updated' "$want_list"

fixture yungSNAT 500
readme $'<!-- releases:end -->\nAfter.'
awk '/^## Latest releases$/ { print "- [yungSNAT](https://github.com/yungSNAT/yungSNAT): this profile." } { print }' "$work/README.md" >"$work/README.tmp" && mv "$work/README.tmp" "$work/README.md"
expect 0 'a self-referencing yungSNAT bullet is skipped without an API call' "$want_list"
rm -f "$FIXTURES/yungSNAT"

release New 2026-11-14T02:43:49Z '' https://github.com/yungSNAT/New/releases/tag/x '[]'
readme $'<!-- releases:end -->\nAfter.'
expect 1 'a release with no tag fails'

release New 2026-11-14T02:43:49Z 'v1]*_&amp;x' 'https://github.com/yungSNAT/New/releases/tag/v1(a)&amp;' '[]'
readme $'<!-- releases:end -->\nAfter.'
expect 0 'Markdown and entities in a tag stay literal and a URL keeps its destination' 'Latest releases.
<!-- releases:start -->
- 14 Nov 2026: [New v1\]\*\_\&amp;x](https://github.com/yungSNAT/New/releases/tag/v1%28a%29%26amp;)
- 12 Nov 2026: [Old v0.1.0](https://github.com/yungSNAT/Old/releases/tag/v0.1.0)
<!-- releases:end -->
After.'

release New 2026-11-14T02:43:49Z v1 'https://github.com/yungSNAT/New/releases/tag/v1 x' '[]'
readme $'<!-- releases:end -->\nAfter.'
expect 1 'a URL with a space fails'

release New 2026-11-14T02:43:49Z v1 https://github.com/yungSNAT/New/releases/latest '[]'
readme $'<!-- releases:end -->\nAfter.'
expect 1 'a moving latest-release URL fails'

for target in 'tag/#v1' 'tag/../latest' 'tag/.%2e/latest'; do
  release New 2026-11-14T02:43:49Z v1 "https://github.com/yungSNAT/New/releases/$target" '[]'
  readme $'<!-- releases:end -->\nAfter.'
  expect 1 "a latest release rejects the invalid tag path $target"
done

release New 2026-11-14T02:43:49Z v1.2.0-1 "$new_url?a=1&b=2#x&y" '[]'
readme $'<!-- releases:end -->\nAfter.'
expect 0 'a tag link keeps its query parameters and fragment' "$(listed "$new_url?a=1&amp;b=2#x&amp;y")"

for tag_path in channel/v1 channel%2Fv1; do
  tag_url="https://github.com/yungSNAT/New/releases/tag/$tag_path"
  release New 2026-11-14T02:43:49Z channel/v1 "$tag_url" '[]'
  readme $'<!-- releases:end -->\nAfter.'
  expect 0 "a tag link preserves the path $tag_path" "$(listed "$tag_url" channel/v1)"
done

release New 2026-11-14T02:43:49Z v1 https://example.com/yungSNAT/New/releases/tag/v1 '[]'
readme $'<!-- releases:end -->\nAfter.'
expect 1 "a URL outside the repository's releases fails"

# jq's @tsv writes a newline inside a field as \n.
release New 2026-11-14T02:43:49Z v1 'https://github.com/yungSNAT/New/releases/tag/v1\nx' '[]'
readme $'<!-- releases:end -->\nAfter.'
expect 1 'a URL with an escaped newline fails'

release New not-a-date v1.2.0-1 "$new_url" '[]'
readme $'<!-- releases:end -->\nAfter.'
expect 1 'a release date that does not parse fails'
new

readme 'After.'
expect 2 'no end marker fails'

readme $'<!-- releases:end -->\n<!-- releases:end -->'
expect 2 'two end markers fail'

printf '%s\n' '<!-- releases:end -->' '- [Old](https://github.com/yungSNAT/Old)' '<!-- releases:start -->' >"$work/README.md"
expect 2 'markers out of order fail'

printf '%s\n' '<!-- releases:start -->' '<!-- releases:end -->' >"$work/README.md"
expect 2 'no listed repository fails'

mkdir -p "$work/no-library/releases"
# Resolve the library from an isolated entry point whilst running the original source.
cat >"$work/no-library/releases/update.sh" <<'EOF'
source "$PROFILE_RELEASES_ENTRY"
EOF
readme $'<!-- releases:end -->\nAfter.'
source_update=$update
PROFILE_RELEASES_ENTRY="$source_update" update="$work/no-library/releases/update.sh" expect 2 'missing repository parser fails'

[ "$failures" -eq 0 ] || { echo "$failures failed"; exit 1; }
echo 'all passed'
