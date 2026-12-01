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
# The README fixture's counts are 29 days old, so every run writes its counts
# unless a case sets another day.
export PATH="$work/bin:$PATH" FIXTURES="$work/fixtures" PROFILE_TODAY=2026-11-30

fixture() { printf '%s\n' "$2" >"$FIXTURES/$1"; }
# release NAME DATE TAG URL ASSETS: ASSETS is a JSON array.
release() {
  printf '{"published_at":"%s","tag_name":"%s","html_url":"%s","assets":%s}\n' "$2" "$3" "$4" "$5" >"$FIXTURES/$1"
}
# assets NAME COUNT ...: a JSON array of assets.
assets() {
  local out='' sep=''
  while [ $# -gt 0 ]; do
    out+="$sep{\"name\":\"$1\",\"download_count\":$2}"
    sep=,
    shift 2
  done
  printf '[%s]' "$out"
}
new_url=https://github.com/yungSNAT/New/releases/tag/v1.2.0-1
# New's 1,242 downloads leave out its checksums, signatures, certificates,
# SBOMs and manifests, and count every archive and package kept by name.
new() { release New 2026-11-14T02:43:49Z v1.2.0-1 "$new_url" "${1:-$(assets new.tar.gz 1000 new.zip 234 new.deb 1 new.msi 1 new.AppImage 1 new.exe 1 new.mcpb 1 new-linux 1 sbom-tool.zip 1 checksums.zip 1 SHA256SUMS 500 checksums.txt 9 proj_1.0_checksums.txt 5 new.zip.sha256 7 new.zip.sha1 2 new.zip.md5 2 new.zip.sig 3 new.zip.pem 3 new.crt 3 x.cosign.bundle 4 new.spdx.json 2 new.cdx.json 2 new.intoto.jsonl 2 new.sigstore.json 2 new.rb 4 new.yaml 1 install.sh 6 new.AppImage.zsync 1 install.ps1 6 sha256sums.txt 3 SHASUMS256.txt 3 pdfcraft-0.18.2.checksums.txt 3 pdfcraft.checksums 3 x.sigstore 2 x.cert 2 x.spdx 2 NEW.ZIP.SHA256 2 Install.SH 2 new.sha512 2 new.asc 2 new.minisig 2 new.sbom 2 new.yml 2 SHA512SUMS 2 checksums 2 SHASUMS256 2 proj-checksums 2 proj_checksums 2)}"; }
release Old 2026-11-12T11:56:41Z v0.1.0 https://github.com/yungSNAT/Old/releases/tag/v0.1.0 "$(assets old.zip 1)"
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

Releases (counts as of 1 Nov 2026).
<!-- releases:start -->
- stale line
$1
EOF
}

# listed DATE NEW-LINE: the README from the intro on, as update.sh writes it.
listed() {
  printf 'Releases (counts as of %s).\n<!-- releases:start -->\n- 14 Nov 2026: [New v1.2.0-1](%s), %s\n- 12 Nov 2026: [Old v0.1.0](https://github.com/yungSNAT/Old/releases/tag/v0.1.0), 1 download\n<!-- releases:end -->\nAfter.' "$1" "${3:-$new_url}" "$2"
}
want_list=$(listed '30 Nov 2026' '1,242 downloads')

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
  elif [ $# -ge 3 ] && [ "$(sed -n '/counts as of/,$p' "$work/README.md")" != "$3" ]; then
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

# The counts stay until the list changes or they are 7 days old.
new "$(assets new.tar.gz 2000)"
PROFILE_TODAY=2026-12-05 expect 0 'counts 5 days old are kept when only a count changed' "$want_list"
[[ $out == *'rewritten weekly'* ]] || { echo 'FAIL the kept count is not explained'; failures=$((failures + 1)); }
PROFILE_TODAY=2026-12-06 expect 0 'counts 6 days old are kept when only a count changed' "$want_list"
# A date after today is not 'fresh': the counts are rewritten with today's.
cp "$work/README.md" "$work/kept"
sed 's/counts as of [0-9]* [A-Z][a-z]* 2026/counts as of 30 Dec 2026/' "$work/README.md" >"$work/README.tmp" && mv "$work/README.tmp" "$work/README.md"
PROFILE_TODAY=2026-12-05 expect 0 'a counts-as-of date after today is rewritten' "$(listed '5 Dec 2026' '2,000 downloads')"
cp "$work/kept" "$work/README.md"
PROFILE_TODAY=2026-12-07 expect 0 'counts 7 days old are rewritten with a new date' "$(listed '7 Dec 2026' '2,000 downloads')"
# A run that fails on the day the counts turn 7 days old leaves them, and the next day's run writes.
fixture New 500
PROFILE_TODAY=2026-12-14 expect 1 'a failed run on the seventh day leaves the README'
new "$(assets new.tar.gz 2000)"
PROFILE_TODAY=2026-12-15 expect 0 'the next day after a failed run writes the counts' "$(listed '15 Dec 2026' '2,000 downloads')"
release New 2026-11-14T02:43:49Z v1.2.0-1 https://github.com/yungSNAT/New/releases/tag/v1.2.0-2 "$(assets new.tar.gz 2001)"
PROFILE_TODAY=2026-12-17 expect 0 'two days on, a changed release writes every count and the date' "$(listed '17 Dec 2026' '2,001 downloads' https://github.com/yungSNAT/New/releases/tag/v1.2.0-2)"
new

readme $'<!-- releases:end -->\nAfter.'
sed 's/$/\r/' "$work/README.md" >"$work/input-crlf"
mv "$work/input-crlf" "$work/README.md"
expect 0 'CRLF markers are accepted'
sed 's/$/\r/' <<<"$want_list" >"$work/want-crlf"
if ! sed -n '/counts as of/,$p' "$work/README.md" | cmp -s "$work/want-crlf" -; then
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

new null
readme $'<!-- releases:end -->\nAfter.'
expect 1 'a release whose assets jq cannot read fails'

new '[{"name":"new.zip","download_count":"12x"}]'
readme $'<!-- releases:end -->\nAfter.'
expect 1 'a download count that is not a whole number fails'

# count CASE ASSETS WANT: New's line shows WANT for these assets.
count() {
  new "$2"
  readme $'<!-- releases:end -->\nAfter.'
  expect 0 "$1" "$(listed '30 Nov 2026' "$3")"
}
count 'a release with no assets shows 0 downloads' '[]' '0 downloads'
count 'a release with only checksums, signatures and an SBOM shows 0 downloads' "$(assets SHA256SUMS 40 new.zip.sha256 9 new.zip.sig 3 new.spdx.json 2)" '0 downloads'
count '999 has no separator' "$(assets new.zip 999)" '999 downloads'
count '1000 has one separator' "$(assets new.zip 1000)" '1,000 downloads'
count '1000000 has two separators' "$(assets new.zip 999999 new.tar.gz 1)" '1,000,000 downloads'
new

release New 2026-11-14T02:43:49Z 'v1]*_&amp;x' 'https://github.com/yungSNAT/New/releases/tag/v1(a)&amp;' "$(assets new.zip 1234)"
readme $'<!-- releases:end -->\nAfter.'
expect 0 'Markdown and entities in a tag stay literal and a URL keeps its destination' 'Releases (counts as of 30 Nov 2026).
<!-- releases:start -->
- 14 Nov 2026: [New v1\]\*\_\&amp;x](https://github.com/yungSNAT/New/releases/tag/v1%28a%29%26amp;), 1,234 downloads
- 12 Nov 2026: [Old v0.1.0](https://github.com/yungSNAT/Old/releases/tag/v0.1.0), 1 download
<!-- releases:end -->
After.'

release New 2026-11-14T02:43:49Z v1 'https://github.com/yungSNAT/New/releases/tag/v1 x' '[]'
readme $'<!-- releases:end -->\nAfter.'
expect 1 'a URL with a space fails'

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

readme $'<!-- releases:end -->\nAfter.'
sed '/counts as of/d' "$work/README.md" >"$work/README.tmp" && mv "$work/README.tmp" "$work/README.md"
expect 2 'no counts-as-of date fails'

readme $'<!-- releases:end -->\nAfter (counts as of 2 Nov 2026).'
expect 2 'two counts-as-of dates fail'

readme $'<!-- releases:end -->
After (counts as of 2 Nov 2026).'
sed -i 's/Releases (counts as of 1 Nov 2026)\./Releases (counts as of 1 Nov 2026, counts as of 2 Oct 2026)./;/After (counts/d' "$work/README.md"
expect 2 'two dates on one line fail'

readme $'<!-- releases:end -->\nAfter.'
sed -i 's/counts as of 1 Nov 2026/counts as of 31 Feb 2026/' "$work/README.md"
expect 2 'a counts-as-of date that does not parse fails'

readme 'After.'
expect 2 'no end marker fails'

readme $'<!-- releases:end -->\n<!-- releases:end -->'
expect 2 'two end markers fail'

printf '%s\n' 'counts as of 1 Nov 2026' '<!-- releases:end -->' '- [Old](https://github.com/yungSNAT/Old)' '<!-- releases:start -->' >"$work/README.md"
expect 2 'markers out of order fail'

printf '%s\n' 'counts as of 1 Nov 2026' '<!-- releases:start -->' '<!-- releases:end -->' >"$work/README.md"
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
