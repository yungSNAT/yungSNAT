#!/usr/bin/env bash
# Runs activity.sh against a stub gh. Exits non-zero on any failure.
set -euo pipefail

activity="$(cd "$(dirname "$0")" && pwd)/activity.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

# The stub answers 'gh api -X GET search/issues -f ...' with the contents of
# $FIXTURE, or of $FIXTURE.window for a 'merged:>=' search when that exists.
# A fixture 'FAIL <message>' prints the message and fails. It logs its arguments.
mkdir -p "$work/bin"
cat >"$work/bin/gh" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >>"$GH_LOG"
f=$FIXTURE
if [[ $* == *'merged:>='* && -f $FIXTURE.window ]]; then
  f=$FIXTURE.window
fi
read -r first rest <"$f" || true
if [ "$first" = FAIL ]; then
  echo "$rest" >&2
  exit 1
fi
cat "$f"
EOF
chmod +x "$work/bin/gh"
export PATH="$work/bin:$PATH" FIXTURE="$work/fixture.json" GH_LOG="$work/gh.log"

# item REPO NUMBER LOGIN MERGED TITLE [UPDATED]: one search result; MERGED may
# be null, UPDATED defaults to MERGED. Like the real API's, each result also
# carries counts the section must ignore.
item() {
  jq -cn --arg r "$1" --argjson n "$2" --arg u "$3" --arg m "$4" --arg t "$5" --arg up "${6:-$4}" '{
    number: $n, title: $t, comments: 7, reactions: {total_count: 3}, user: {login: $u},
    updated_at: (if $up == "null" then "2026-12-06T00:00:00Z" else $up end),
    repository_url: ("https://api.github.com/repos/yungSNAT/" + $r),
    pull_request: {merged_at: (if $m == "null" then null else $m end)}}'
}
# page TOTAL ITEM...: writes a fixture whose search found TOTAL results.
page() {
  local total=$1 IFS=,
  shift
  printf '{"total_count":%s,"incomplete_results":false,"items":[%s]}\n' "$total" "$*" >"$FIXTURE"
}
# results ITEM...: writes a fixture holding every result the search found.
results() {
  page "$#" "$@"
}

# The README lists Beta_Two, whose name holds a character Markdown escapes;
# llms.txt matches it, so check.sh can run on the result.
printf '%s\n' '# Profile' '- [Alpha](https://github.com/yungSNAT/Alpha): a tool.' \
  '- [Beta_Two](https://github.com/yungSNAT/Beta_Two): another tool.' >"$work/llms.txt"
readme() {
  cat >"$work/README.md" <<EOF
# Profile

- [Alpha](https://github.com/yungSNAT/Alpha): a tool.
- [Beta_Two](https://github.com/yungSNAT/Beta_Two): another tool.
- [Old_One](https://github.com/yungSNAT/Old_One): kept for history (archived).

<!-- releases:start -->
<!-- releases:end -->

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

# 17 results: 8 can be listed. The rest are a repository the README does not
# list (which is how a private one is kept out), another unlisted one, an
# archived one, a bot, another author, a pull request that was closed unmerged
# and the 9th and 10th eligible ones.
results \
  "$(item Alpha 1 yungSNAT 2026-11-30T23:59:59Z 'Newest by timestamp')" \
  "$(item Alpha 2 yungSNAT 2026-11-20T01:00:00Z 'Second')" \
  "$(item Alpha 3 yungSNAT 2026-11-19T01:00:00Z 'Third')" \
  "$(item Beta_Two 4 yungSNAT 2026-11-18T01:00:00Z 'Fourth')" \
  "$(item Hidden 5 yungSNAT 2026-12-05T01:00:00Z 'An unlisted repository')" \
  "$(item Beta_Two 6 'dependabot[bot]' 2026-12-05T02:00:00Z 'Bump a package')" \
  "$(item Beta_Two 7 someone-else 2026-12-05T03:00:00Z 'Another author')" \
  "$(item Beta_Two 8 yungSNAT null 'Closed unmerged')" \
  "$(item Gamma 9 yungSNAT 2026-12-05T05:00:00Z 'Not listed in the README')" \
  "$(item Old_One 10 yungSNAT 2026-12-05T06:00:00Z 'Archived')" \
  "$(item Beta_Two 11 yungSNAT 2026-11-17T01:00:00Z 'Tie, later repository first')" \
  "$(item Alpha 12 yungSNAT 2026-11-17T01:00:00Z 'Tie, lower number second')" \
  "$(item Alpha 13 yungSNAT 2026-11-17T01:00:00Z 'Tie, higher number first')" \
  "$(item Alpha 14 yungSNAT 2026-11-16T01:00:00Z 'Seventh')" \
  "$(item Alpha 15 yungSNAT 2026-11-15T01:00:00Z 'Eighth')" \
  "$(item Alpha 16 yungSNAT 2026-11-14T01:00:00Z 'Ninth is cut off')" \
  "$(item Alpha 17 yungSNAT 2026-01-02T03:04:05Z 'Tenth is cut off')"
want='- 30 Nov 2026: [Alpha #1](https://github.com/yungSNAT/Alpha/pull/1): Newest by timestamp
- 20 Nov 2026: [Alpha #2](https://github.com/yungSNAT/Alpha/pull/2): Second
- 19 Nov 2026: [Alpha #3](https://github.com/yungSNAT/Alpha/pull/3): Third
- 18 Nov 2026: [Beta\_Two #4](https://github.com/yungSNAT/Beta_Two/pull/4): Fourth
- 17 Nov 2026: [Beta\_Two #11](https://github.com/yungSNAT/Beta_Two/pull/11): Tie, later repository first
- 17 Nov 2026: [Alpha #13](https://github.com/yungSNAT/Alpha/pull/13): Tie, higher number first
- 17 Nov 2026: [Alpha #12](https://github.com/yungSNAT/Alpha/pull/12): Tie, lower number second
- 16 Nov 2026: [Alpha #14](https://github.com/yungSNAT/Alpha/pull/14): Seventh'
: >"$GH_LOG"
readme $'<!-- activity:end -->\nAfter.'
expect 0 'the 8 newest merged pull requests of listed repositories, with no unlisted, bot, other-author, unmerged or archived rows' "$(list "$want")"
yesterday=$(jq -nr 'now - 86400 | strftime("%Y-%m-%d")')
# Privacy rests on 3 limits a test can check: the query asks for public
# repositories only, rows outside the README's list are dropped (above), and
# the workflow passes the job's own token, which reaches no other repository.
for term in 'is:pr' 'is:merged' 'is:public' 'user:yungSNAT' 'author:yungSNAT' 'per_page=100' "merged:>=$yesterday"; do
  grep -qF -- "$term" "$GH_LOG" || { echo "FAIL the query lacks $term"; failures=$((failures + 1)); }
done
[ "$(wc -l <"$GH_LOG")" -eq 1 ] || { echo 'FAIL a complete list since yesterday needs one call'; failures=$((failures + 1)); }
workflow="$(dirname "$activity")/../workflows/releases.yml"
if grep -q 'secrets[.]' "$workflow" || [ "$(grep -c 'GH_TOKEN:' "$workflow")" -ne "$(grep -c "GH_TOKEN: \${{ github.token }}" "$workflow")" ]; then
  echo 'FAIL the workflow passes a token other than the job token'
  failures=$((failures + 1))
fi
expect 0 'a second run changes nothing' "$(list "$want")"
unchanged 'a second run leaves the README byte for byte as it was'
if grep -qiE 'download|[0-9],[0-9]{3}| 7 | 3 ' "$work/README.md"; then
  echo 'FAIL the README shows a count'
  failures=$((failures + 1))
fi

# Tied timestamps order by repository then number, newest first.
results \
  "$(item Alpha 1 yungSNAT 2026-11-17T01:00:00Z 'First')" \
  "$(item Beta_Two 2 yungSNAT 2026-11-17T01:00:00Z 'Second')" \
  "$(item Alpha 3 yungSNAT 2026-11-17T01:00:00Z 'Third')"
readme $'<!-- activity:end -->\nAfter.'
expect 0 'tied timestamps order by repository then number' "$(list '- 17 Nov 2026: [Beta\_Two #2](https://github.com/yungSNAT/Beta_Two/pull/2): Second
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
expect 0 'titles are escaped and cut at a sensible length' "$(list '- 17 Nov 2026: [Alpha #1](https://github.com/yungSNAT/Alpha/pull/1): Use \`a\_b\` \[c\]\(d\) \*e\* \~f\~ \<g\> \&amp; h\\i \| j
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

# Hostile titles cannot form a link, image, tag, attribute, maths, autolink or
# mention, and the real profile check passes on the result. A README rendered
# by GitHub still reads '\$a\$' as maths and links 'https\://', 'www\.' and
# 'a\@b.com'; a span around the '$', ':', '.' or '@' stops both. Format and bidirectional
# characters (U+202E, U+2028, U+200B) become spaces.
check="$(dirname "$activity")/../check/check.sh"
results \
  "$(item Alpha 1 yungSNAT 2026-11-17T08:00:00Z 'Fix the [guide](docs/guide.md) link')" \
  "$(item Alpha 2 yungSNAT 2026-11-17T07:00:00Z '<img src="logo.png"> and ![i](pic.png)')" \
  "$(item Alpha 3 yungSNAT 2026-11-17T06:00:00Z "<a href='docs/x.md'>x</a>")" \
  "$(item Alpha 4 yungSNAT 2026-11-17T05:00:00Z '[x]() [y](#nope) [z]: q.md')" \
  "$(item Alpha 5 yungSNAT 2026-11-17T04:00:00Z "Cost is \$a\$ then \$b\$")" \
  "$(item Alpha 6 yungSNAT 2026-11-17T03:00:00Z 'See https://example.com/x, WWW.example.org, a@b.com, @someone')" \
  "$(item Alpha 7 yungSNAT 2026-11-17T02:00:00Z "Pipe | and \`code\` and \"quotes\"")" \
  "$(item Alpha 8 yungSNAT 2026-11-17T01:00:00Z $'a\xe2\x80\xaeb\xe2\x80\xa8c\xe2\x80\x8bd')"
readme $'<!-- activity:end -->\nAfter.'
hostile=$(cat <<'EOF'
- 17 Nov 2026: [Alpha #1](https://github.com/yungSNAT/Alpha/pull/1): Fix the \[guide\]\(docs/guide.md\) link
- 17 Nov 2026: [Alpha #2](https://github.com/yungSNAT/Alpha/pull/2): \<img src=\"logo.png\"\> and !\[i\]\(pic.png\)
- 17 Nov 2026: [Alpha #3](https://github.com/yungSNAT/Alpha/pull/3): \<a href=\'docs/x.md\'\>x\</a\>
- 17 Nov 2026: [Alpha #4](https://github.com/yungSNAT/Alpha/pull/4): \[x\]\(\) \[y\]\(#nope\) \[z\]\: q.md
- 17 Nov 2026: [Alpha #5](https://github.com/yungSNAT/Alpha/pull/5): Cost is <span>$</span>a<span>$</span> then <span>$</span>b<span>$</span>
- 17 Nov 2026: [Alpha #6](https://github.com/yungSNAT/Alpha/pull/6): See https<span>:</span>//example.com/x, WWW<span>.</span>example.org, a<span>@</span>b.com, <span>@</span>someone
- 17 Nov 2026: [Alpha #7](https://github.com/yungSNAT/Alpha/pull/7): Pipe \| and \`code\` and \"quotes\"
- 17 Nov 2026: [Alpha #8](https://github.com/yungSNAT/Alpha/pull/8): a b c d
EOF
)
expect 0 'hostile titles are written inert' "$(list "$hostile")"
if ! out=$(bash "$check" "$work" 2>&1); then
  echo 'FAIL the profile check fails on hostile titles'
  printf '%s\n' "$out" | sed 's/^/     /'
  failures=$((failures + 1))
fi

# The search sorts by update time, not merge time, so recently updated older
# pull requests can fill its 100 results. Merges since yesterday are searched
# first; all merges only when fewer than 8 are that recent, and then a row is
# trusted only if it merged after the least recently updated result.
recent=("$(item Alpha 21 yungSNAT 2026-12-05T14:00:00Z 'Recent 1')" "$(item Alpha 22 yungSNAT 2026-12-05T13:00:00Z 'Recent 2')" \
  "$(item Alpha 23 yungSNAT 2026-12-05T12:00:00Z 'Recent 3')" "$(item Alpha 24 yungSNAT 2026-12-05T11:00:00Z 'Recent 4')" \
  "$(item Alpha 25 yungSNAT 2026-12-05T10:00:00Z 'Recent 5')")
crowded=("$(item Alpha 31 yungSNAT 2026-01-03T00:00:00Z 'Old 1' 2026-12-05T09:00:00Z)" \
  "$(item Alpha 32 yungSNAT 2026-01-02T00:00:00Z 'Old 2' 2026-12-05T09:00:00Z)" \
  "$(item Alpha 33 yungSNAT 2026-01-01T00:00:00Z 'Old 3' 2026-12-05T09:00:00Z)")
rows5='- 5 Dec 2026: [Alpha #21](https://github.com/yungSNAT/Alpha/pull/21): Recent 1
- 5 Dec 2026: [Alpha #22](https://github.com/yungSNAT/Alpha/pull/22): Recent 2
- 5 Dec 2026: [Alpha #23](https://github.com/yungSNAT/Alpha/pull/23): Recent 3
- 5 Dec 2026: [Alpha #24](https://github.com/yungSNAT/Alpha/pull/24): Recent 4
- 5 Dec 2026: [Alpha #25](https://github.com/yungSNAT/Alpha/pull/25): Recent 5'
results "${recent[@]}" "$(item Alpha 26 yungSNAT 2026-12-05T09:30:00Z 'Recent 6')" \
  "$(item Alpha 27 yungSNAT 2026-12-05T09:20:00Z 'Recent 7')" "$(item Alpha 28 yungSNAT 2026-12-05T09:10:00Z 'Recent 8')"
mv "$FIXTURE" "$FIXTURE.window"
page 2775 "${recent[@]}" "${crowded[@]}"
: >"$GH_LOG"
readme $'<!-- activity:end -->\nAfter.'
expect 0 'old pull requests updated recently cannot crowd out merges since yesterday' "$(list "$rows5
- 5 Dec 2026: [Alpha #26](https://github.com/yungSNAT/Alpha/pull/26): Recent 6
- 5 Dec 2026: [Alpha #27](https://github.com/yungSNAT/Alpha/pull/27): Recent 7
- 5 Dec 2026: [Alpha #28](https://github.com/yungSNAT/Alpha/pull/28): Recent 8")"
[ "$(wc -l <"$GH_LOG")" -eq 1 ] || { echo 'FAIL merges since yesterday needed a second call'; failures=$((failures + 1)); }
results "${recent[@]}"
mv "$FIXTURE" "$FIXTURE.window"
page 2775 "${recent[@]}" "${crowded[@]}"
readme $'<!-- activity:end -->\nAfter.'
unchanged 'with fewer than 8 recent merges, a crowded search leaves the README unchanged'
[[ $out == *'::notice::'* && $out == *'could not be confirmed'* ]] || { echo 'FAIL a crowded search is not logged'; failures=$((failures + 1)); }
page 2775 "${recent[@]}" "$(item Alpha 41 yungSNAT 2026-12-03T00:00:00Z 'Older 1')" \
  "$(item Alpha 42 yungSNAT 2026-12-02T00:00:00Z 'Older 2')" "$(item Alpha 43 yungSNAT 2026-12-01T00:00:00Z 'Older 3')" \
  "$(item Gamma 44 yungSNAT 2026-11-01T00:00:00Z 'Least recently updated')"
: >"$GH_LOG"
expect 0 'with fewer than 8 recent merges, all merges fill the list when the search proves it' "$(list "$rows5
- 3 Dec 2026: [Alpha #41](https://github.com/yungSNAT/Alpha/pull/41): Older 1
- 2 Dec 2026: [Alpha #42](https://github.com/yungSNAT/Alpha/pull/42): Older 2
- 1 Dec 2026: [Alpha #43](https://github.com/yungSNAT/Alpha/pull/43): Older 3")"
[ "$(wc -l <"$GH_LOG")" -eq 2 ] || { echo 'FAIL fewer than 8 recent merges did not search all merges'; failures=$((failures + 1)); }
rm "$FIXTURE.window"

# A transient failure leaves the README alone and exits 0 with a notice; a
# permanent one exits 1 with a warning.
readme $'<!-- activity:end -->\nAfter.'
for error in 'gh: Server Error (HTTP 500)' 'gh: API rate limit exceeded for installation ID 1. (HTTP 403)' \
  'gh: Too Many Requests (HTTP 429)' 'error connecting to api.github.com' 'net/http: TLS handshake timeout'; do
  printf 'FAIL %s\n' "$error" >"$FIXTURE"
  unchanged "transient: $error"
  [[ $out == *'::notice::Could not list recent merged pull requests'* ]] || { echo "FAIL $error is not logged"; failures=$((failures + 1)); }
done
# expect_warning NAME: the run exits 1, leaves the README and warns.
expect_warning() {
  expect 1 "$1"
  [[ $out == *'::warning::Could not list recent merged pull requests'* ]] || { echo "FAIL $1: no warning"; failures=$((failures + 1)); }
}
for error in 'gh: Bad credentials (HTTP 401)' 'gh: Resource not accessible by integration (HTTP 403)' 'gh: Validation Failed (HTTP 422)'; do
  printf 'FAIL %s\n' "$error" >"$FIXTURE"
  expect_warning "permanent: $error"
done
printf 'not json\n' >"$FIXTURE"
expect_warning 'a response that is not JSON'
printf '{"items":[]}\n' >"$FIXTURE"
expect_warning 'a response without a total count'
page 1 "$(item Alpha 1 yungSNAT not-a-date 'x' 2026-12-05T00:00:00Z)"
expect_warning 'a merge date that does not parse'
results "$(item Hidden 1 yungSNAT 2026-12-05T01:00:00Z 'Unlisted only')"
expect_warning 'no pull request of a listed repository'
results
expect_warning 'no results'
: >"$FIXTURE"
expect_warning 'an empty answer'
# The last search decides: a server error on the first and a refusal on the
# second is a permanent failure.
printf 'FAIL gh: Server Error (HTTP 500)\n' >"$FIXTURE.window"
printf 'FAIL gh: Bad credentials (HTTP 401)\n' >"$FIXTURE"
expect_warning 'a server error then a refusal'
rm "$FIXTURE.window"

# Any answer that is not a complete, well-formed list that proves its rows
# leaves the README byte for byte as it was, on every branch of the write rule.
# A partial answer (incomplete_results true, as after a search timeout) proves
# nothing, so it is refused even when its rows would pass.
bad="$work/bad"
mkdir -p "$bad"
partial() {
  sed 's/"incomplete_results":false/"incomplete_results":true/' "$FIXTURE" >"$bad/$1"
}
eight=()
for i in 1 2 3 4 5 6 7 8; do
  eight+=("$(item Alpha "$((50 + i))" yungSNAT "2026-12-05T0$((9 - i)):00:00Z" "Row $i")")
done
results "${eight[@]}"
partial 'partial, every match returned'
page 2775 "${eight[@]}" "$(item Gamma 60 yungSNAT 2026-11-01T00:00:00Z 'Least recently updated')"
partial 'partial, the 8th row after the least recently updated'
results "${eight[@]:0:3}"
partial 'partial, fewer than 8 with every match returned'
sed 's/"incomplete_results":false,//' "$bad/partial, every match returned" >"$bad/no incomplete_results"
page 2775 "${recent[@]}" "${crowded[@]}"
cp "$FIXTURE" "$bad/unproven"
results "$(item Hidden 1 yungSNAT 2026-12-05T01:00:00Z 'Unlisted only')"
cp "$FIXTURE" "$bad/only unlisted"
results
cp "$FIXTURE" "$bad/no results"
printf '{"total_count":"many","incomplete_results":false,"items":[]}\n' >"$bad/a count that is not a number"
for answer in '' 'null' '{}' '[]' 'not json' '{"items":[]}' 'FAIL gh: Bad credentials (HTTP 401)' 'FAIL gh: Server Error (HTTP 500)'; do
  printf '%s' "$answer" >"$bad/answer '$answer'"
done
for f in "$bad"/*; do
  cp "$f" "$FIXTURE"
  readme $'<!-- activity:end -->\nAfter.'
  cp "$work/README.md" "$work/before"
  got=0
  out=$(bash "$activity" "$work/README.md" 2>&1) || got=$?
  name=${f##*/}
  if ! cmp -s "$work/README.md" "$work/before"; then
    echo "FAIL $name: the README changed"
    failures=$((failures + 1))
  elif ! { [ "$got" -eq 0 ] && [[ $out == *'::notice::'* ]]; } && ! { [ "$got" -eq 1 ] && [[ $out == *'::warning::'* ]]; }; then
    echo "FAIL $name: exit $got without its notice or warning"
    failures=$((failures + 1))
  else
    echo "ok   $name leaves the README unchanged"
  fi
done

results "$(item Alpha 1 yungSNAT 2026-11-17T01:00:00Z 'Only one')"
# A missing tool: a PATH of links to every command on PATH but that one. ln
# keeps the first link of each name, as PATH lookup would.
IFS=: read -ra path_dirs <<<"$PATH"
for tool in gh jq; do
  mkdir -p "$work/no-$tool"
  for dir in "${path_dirs[@]}"; do
    ln -s "$dir"/* "$work/no-$tool/" 2>/dev/null || true
  done
  rm "$work/no-$tool/$tool"
  PATH="$work/no-$tool" expect_warning "missing $tool"
done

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
