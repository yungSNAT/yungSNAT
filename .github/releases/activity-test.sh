#!/usr/bin/env bash
# Runs activity.sh against a stub gh. Exits non-zero on any failure.
set -euo pipefail

activity="$(cd "$(dirname "$0")" && pwd)/activity.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

# The stub answers 'gh api -X GET search/issues -f ...' with the contents of
# $FIXTURE, or fails when that file holds only 'FAIL'. It logs its arguments.
mkdir -p "$work/bin"
cat >"$work/bin/gh" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >>"$GH_LOG"
if [ "$(cat "$FIXTURE")" = FAIL ]; then
  echo 'gh: Server Error (HTTP 500)' >&2
  exit 1
fi
cat "$FIXTURE"
EOF
chmod +x "$work/bin/gh"
export PATH="$work/bin:$PATH" FIXTURE="$work/fixture.json" GH_LOG="$work/gh.log"

# item REPO NUMBER LOGIN MERGED TITLE: one search result; MERGED may be null.
# Like the real API's, each result also carries counts the section must ignore.
item() {
  jq -cn --arg r "$1" --argjson n "$2" --arg u "$3" --arg m "$4" --arg t "$5" '{
    number: $n, title: $t, comments: 7, reactions: {total_count: 3}, user: {login: $u},
    repository_url: ("https://api.github.com/repos/yungSNAT/" + $r),
    pull_request: {merged_at: (if $m == "null" then null else $m end)}}'
}
# results ITEM...: writes the fixture.
results() {
  local IFS=,
  printf '{"items":[%s]}\n' "$*" >"$FIXTURE"
}

readme() {
  cat >"$work/README.md" <<EOF
# Profile

- [Alpha](https://github.com/yungSNAT/Alpha): a tool.
- [Beta](https://github.com/yungSNAT/Beta): another tool.
- [Old_One](https://github.com/yungSNAT/Old_One): kept for history (archived).

## Recent work

Recent work.
<!-- activity:start -->
- stale line
$1
EOF
}

# expect: runs activity.sh on README.md and compares its exit status; a
# failure must leave the README unchanged. With a third argument, also
# compares the README from the intro line on. Leaves the script's output
# in $out.
expect() {
  local want=$1 name=$2 got=0
  cp "$work/README.md" "$work/before"
  out=$(bash "$activity" "$work/README.md" 2>&1) || got=$?
  if [ "$got" -ne "$want" ]; then
    echo "FAIL $name: exit $got, want $want"
    printf '%s\n' "$out" | sed 's/^/     /'
    failures=$((failures + 1))
  elif [ "$want" -ne 0 ] && ! cmp -s "$work/README.md" "$work/before"; then
    echo "FAIL $name: the README changed"
    failures=$((failures + 1))
  elif [ $# -ge 3 ] && [ "$(sed -n '/^Recent work[.]/,$p' "$work/README.md")" != "$3" ]; then
    echo "FAIL $name: README differs"
    sed 's/^/     /' "$work/README.md"
    failures=$((failures + 1))
  else
    echo "ok   $name"
  fi
}

# unchanged: the run must leave the README byte for byte as it was.
unchanged() {
  expect 0 "$1"
  if ! cmp -s "$work/README.md" "$work/before"; then
    echo "FAIL $1: the README changed"
    failures=$((failures + 1))
  fi
}

list() {
  printf 'Recent work.\n<!-- activity:start -->\n%s\n<!-- activity:end -->\nAfter.' "$1"
}

# 11 results: 8 can be listed. The rest are a private repository, a repository
# the README does not list, an archived one, a bot, another author, a pull
# request that was closed unmerged and the 9th and 10th eligible ones.
results \
  "$(item Alpha 1 yungSNAT 2026-11-30T23:59:59Z 'Newest by timestamp')" \
  "$(item Alpha 2 yungSNAT 2026-11-20T01:00:00Z 'Second')" \
  "$(item Alpha 3 yungSNAT 2026-11-19T01:00:00Z 'Third')" \
  "$(item Beta 4 yungSNAT 2026-11-18T01:00:00Z 'Fourth')" \
  "$(item Hidden 5 yungSNAT 2026-12-05T01:00:00Z 'A private repository')" \
  "$(item Beta 6 'dependabot[bot]' 2026-12-05T02:00:00Z 'Bump a package')" \
  "$(item Beta 7 someone-else 2026-12-05T03:00:00Z 'Another author')" \
  "$(item Beta 8 yungSNAT null 2026-12-05T04:00:00Z 'Closed unmerged')" \
  "$(item Gamma 9 yungSNAT 2026-12-05T05:00:00Z 'Not listed in the README')" \
  "$(item Old_One 10 yungSNAT 2026-12-05T06:00:00Z 'Archived')" \
  "$(item Beta 11 yungSNAT 2026-11-17T01:00:00Z 'Tie, later repository first')" \
  "$(item Alpha 12 yungSNAT 2026-11-17T01:00:00Z 'Tie, lower number second')" \
  "$(item Alpha 13 yungSNAT 2026-11-17T01:00:00Z 'Tie, higher number first')" \
  "$(item Alpha 14 yungSNAT 2026-11-16T01:00:00Z 'Seventh')" \
  "$(item Alpha 15 yungSNAT 2026-11-15T01:00:00Z 'Eighth')" \
  "$(item Alpha 16 yungSNAT 2026-11-14T01:00:00Z 'Ninth is cut off')" \
  "$(item Alpha 17 yungSNAT 2026-01-02T03:04:05Z 'Tenth is cut off')"
want='- 30 Nov 2026: [Alpha #1](https://github.com/yungSNAT/Alpha/pull/1): Newest by timestamp
- 20 Nov 2026: [Alpha #2](https://github.com/yungSNAT/Alpha/pull/2): Second
- 19 Nov 2026: [Alpha #3](https://github.com/yungSNAT/Alpha/pull/3): Third
- 18 Nov 2026: [Beta #4](https://github.com/yungSNAT/Beta/pull/4): Fourth
- 17 Nov 2026: [Beta #11](https://github.com/yungSNAT/Beta/pull/11): Tie, later repository first
- 17 Nov 2026: [Alpha #13](https://github.com/yungSNAT/Alpha/pull/13): Tie, higher number first
- 17 Nov 2026: [Alpha #12](https://github.com/yungSNAT/Alpha/pull/12): Tie, lower number second
- 16 Nov 2026: [Alpha #14](https://github.com/yungSNAT/Alpha/pull/14): Seventh'
: >"$GH_LOG"
readme $'<!-- activity:end -->\nAfter.'
expect 0 'the 8 newest merged pull requests of listed public repositories, with no private, bot, other-author, unmerged, unlisted or archived rows' "$(list "$want")"
expect 0 'a second run changes nothing' "$(list "$want")"
unchanged 'a second run leaves the README byte for byte as it was'
for term in 'is:pr' 'is:merged' 'is:public' 'user:yungSNAT' 'author:yungSNAT' 'per_page=100'; do
  grep -qF -- "$term" "$GH_LOG" || { echo "FAIL the query lacks $term"; failures=$((failures + 1)); }
done
if grep -qiE 'download|[0-9],[0-9]{3}| 7 | 3 ' "$work/README.md"; then
  echo 'FAIL the README shows a count'
  failures=$((failures + 1))
fi

# Tied timestamps order by repository then number, newest first.
results \
  "$(item Alpha 1 yungSNAT 2026-11-17T01:00:00Z 'First')" \
  "$(item Beta 2 yungSNAT 2026-11-17T01:00:00Z 'Second')" \
  "$(item Alpha 3 yungSNAT 2026-11-17T01:00:00Z 'Third')"
readme $'<!-- activity:end -->\nAfter.'
expect 0 'tied timestamps order by repository then number' "$(list '- 17 Nov 2026: [Beta #2](https://github.com/yungSNAT/Beta/pull/2): Second
- 17 Nov 2026: [Alpha #3](https://github.com/yungSNAT/Alpha/pull/3): Third
- 17 Nov 2026: [Alpha #1](https://github.com/yungSNAT/Alpha/pull/1): First')"

# Titles: Markdown and entities stay literal; control characters and runs of
# spaces collapse; a long title is cut at a word, and a long single word at 73.
long72='Seventy two characters, counted with the final word reaching exactly 72.'
[ "${#long72}" -eq 72 ] || { echo "FAIL the 72 character fixture is ${#long72}"; failures=$((failures + 1)); }
results \
  "$(item Alpha 1 yungSNAT 2026-11-17T01:00:00Z $'Use `a_b` [c](d) *e* ~f~ <g> &amp; h\\i\t|  j\n')" \
  "$(item Alpha 2 yungSNAT 2026-11-16T01:00:00Z "$long72")" \
  "$(item Alpha 3 yungSNAT 2026-11-15T01:00:00Z "$long72 x")" \
  "$(item Alpha 4 yungSNAT 2026-11-14T01:00:00Z "$(printf 'aaaa %.0s' {1..20})")" \
  "$(item Alpha 5 yungSNAT 2026-11-13T01:00:00Z "$(printf 'W%.0s' {1..80})")" \
  "$(item Alpha 6 yungSNAT 2026-11-12T01:00:00Z 'Héllo wörld, “quoted” – dash')"
readme $'<!-- activity:end -->\nAfter.'
expect 0 'titles are escaped and cut at a sensible length' "$(list '- 17 Nov 2026: [Alpha #1](https://github.com/yungSNAT/Alpha/pull/1): Use \`a\_b\` \[c\](d) \*e\* \~f\~ \<g\> \&amp; h\\i | j
- 16 Nov 2026: [Alpha #2](https://github.com/yungSNAT/Alpha/pull/2): Seventy two characters, counted with the final word reaching exactly 72.
- 15 Nov 2026: [Alpha #3](https://github.com/yungSNAT/Alpha/pull/3): Seventy two characters, counted with the final word reaching exactly 72.…
- 14 Nov 2026: [Alpha #4](https://github.com/yungSNAT/Alpha/pull/4): aaaa aaaa aaaa aaaa aaaa aaaa aaaa aaaa aaaa aaaa aaaa aaaa aaaa aaaa…
- 13 Nov 2026: [Alpha #5](https://github.com/yungSNAT/Alpha/pull/5): WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW…
- 12 Nov 2026: [Alpha #6](https://github.com/yungSNAT/Alpha/pull/6): Héllo wörld, “quoted” – dash')"

# A stale section is refreshed when the data changes, and a CRLF README keeps
# its line endings.
results "$(item Alpha 1 yungSNAT 2026-11-17T01:00:00Z 'Only one')"
readme $'<!-- activity:end -->\nAfter.'
sed 's/$/\r/' "$work/README.md" >"$work/input-crlf"
mv "$work/input-crlf" "$work/README.md"
expect 0 'CRLF markers are accepted'
sed 's/$/\r/' <<<"$(list '- 17 Nov 2026: [Alpha #1](https://github.com/yungSNAT/Alpha/pull/1): Only one')" >"$work/want-crlf"
if ! sed -n '/^Recent work[.]/,$p' "$work/README.md" | cmp -s "$work/want-crlf" -; then
  echo 'FAIL the CRLF list was not updated with its original line endings'
  failures=$((failures + 1))
fi

# A failed call, bad JSON or nothing to list leaves the README alone and exits 0
# with a notice.
printf 'FAIL\n' >"$FIXTURE"
readme $'<!-- activity:end -->\nAfter.'
unchanged 'an API failure leaves the README unchanged'
[[ $out == *'::notice::Could not list recent merged pull requests'* ]] || { echo 'FAIL an API failure is not logged'; failures=$((failures + 1)); }
printf 'not json\n' >"$FIXTURE"
unchanged 'a response that is not JSON leaves the README unchanged'
[[ $out == *'::notice::'* ]] || { echo 'FAIL a bad response is not logged'; failures=$((failures + 1)); }
printf '{"items":[{"number":1,"title":"x","user":{"login":"yungSNAT"},"repository_url":"https://api.github.com/repos/yungSNAT/Alpha","pull_request":{"merged_at":"not-a-date"}}]}\n' >"$FIXTURE"
unchanged 'a merge date that does not parse leaves the README unchanged'
results "$(item Hidden 1 yungSNAT 2026-12-05T01:00:00Z 'Private only')"
unchanged 'only private pull requests leave the README unchanged'
[[ $out == *'::notice::'* ]] || { echo 'FAIL an empty list is not logged'; failures=$((failures + 1)); }
results
unchanged 'no results leave the README unchanged'

# The README must be able to take the section.
results "$(item Alpha 1 yungSNAT 2026-11-17T01:00:00Z 'Only one')"
readme 'After.'
expect 2 'no end marker fails'

readme $'<!-- activity:end -->\n<!-- activity:end -->'
expect 2 'two end markers fail'

printf '%s\n' '<!-- activity:end -->' '- [Alpha](https://github.com/yungSNAT/Alpha)' '<!-- activity:start -->' >"$work/README.md"
expect 2 'markers out of order fail'

printf '%s\n' '<!-- activity:start -->' '<!-- activity:end -->' >"$work/README.md"
expect 2 'no listed repository fails'

mkdir -p "$work/no-library/releases"
# Resolve the library from an isolated entry point whilst running the original source.
cat >"$work/no-library/releases/activity.sh" <<'EOF'
source "$PROFILE_ACTIVITY_ENTRY"
EOF
readme $'<!-- activity:end -->\nAfter.'
source_activity=$activity
PROFILE_ACTIVITY_ENTRY="$source_activity" activity="$work/no-library/releases/activity.sh" expect 2 'missing repository parser fails'

[ "$failures" -eq 0 ] || { echo "$failures failed"; exit 1; }
echo 'all passed'
