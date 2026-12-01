#!/usr/bin/env bash
# Checks README.md, llms.txt and (when present) FORKS.md in a yungSNAT profile checkout:
# 1. releases:start and releases:end markers in README.md are balanced and intact,
#    each line between them is a release ending with its download count, and
#    the counts' one 'counts as of' date is at most 14 days old.
# 2. Every relative link, self-repo blob/main link, image/srcset path and internal
#    #fragment anchor target exists.
# 3. README.md and llms.txt stay in parity in both directions.
# Shell, not Rust: the profile's only other code is shell, and the workflow
# runs this with no build step. Requires bash, POSIX awk and realpath
# (available on ubuntu-latest, macOS and Git Bash).
set -euo pipefail
export LC_ALL=C

root=${1:-.}
script_dir=$(cd "$(dirname "$0")" && pwd)
bullet_repos="$script_dir/../lib/bullet-repos.awk"
readme="$root/README.md"
llms="$root/llms.txt"

for required in "$bullet_repos" "$readme" "$llms"; do
  if [ ! -f "$required" ]; then
    echo "::error::Missing $required." >&2
    exit 2
  fi
done

canon_root=$(realpath "$root")
canon_root=${canon_root%/}

failures=0
fail() {
  echo "::error::$1" >&2
  failures=$((failures + 1))
}

has_anchor() {
  local file=$1 want=$2
  ANCHOR_WANT="$want" awk -f "$script_dir/anchors.awk" "$file"
}

# 1. Exactly one start marker, then one end marker, and no stray release markers.
start='<!-- releases:start -->'
end='<!-- releases:end -->'
if ! awk -v s="$start" -v e="$end" '
  { sub(/\r$/, "") }
  $0 == s { ns++; if (ne) bad = 1; next }
  $0 == e { ne++; next }
  index($0, "releases:start") || index($0, "releases:end") { bad = 1 }
  END { exit !(ns == 1 && ne == 1 && !bad) }
' "$readme"; then
  fail "README.md needs one '$start' line followed by one '$end' line, with no stray release markers."
fi

# 1b. Every line between the markers is a release ending with its download count.
while IFS=$'\t' read -r lineno line; do
  fail "README.md:$lineno: not a release line ending with its download count: $line"
done < <(awk -v s="$start" -v e="$end" '
  { sub(/\r$/, "") }
  $0 == s { inside = 1; next }
  $0 == e { inside = 0; next }
  inside && $0 !~ /^- .*\), (1 download|(0|[2-9]|[1-9][0-9][0-9]?|[1-9][0-9]?[0-9]?(,[0-9][0-9][0-9])+) downloads)$/ { print FNR "\t" $0 }
' "$readme")

# 1c. One 'counts as of <d Mon yyyy>' date, at most 14 days before today (UTC,
# or PROFILE_TODAY as YYYY-MM-DD), so a stopped releases workflow shows here.
today=${PROFILE_TODAY:-$(date -u +%Y-%m-%d)}
if ! age=$(awk -f "$script_dir/release-age.awk" -v today="$today" "$readme"); then
  fail "README.md needs one 'counts as of <d Mon yyyy>' date (and PROFILE_TODAY, if set, needs YYYY-MM-DD)."
elif [ "$age" -lt 0 ] || [ "$age" -gt 14 ]; then
  fail "README.md's download counts are dated $age days from $today; the releases workflow writes them weekly, so more than 14 days (or a future date) means it has stopped."
fi

# 2. Every relative link, self-repo blob/main link, image/srcset path and #fragment target exists.
check_links() {
  local rel_file=$1
  local full_file="$root/$rel_file"
  local kind lineno target has_frag frag rel resolved
  while IFS=$'\t' read -r kind lineno target; do
    if [ -z "$target" ]; then
      fail "$rel_file:$lineno: empty $kind target."
      continue
    fi
    if [[ $target == https://github.com/yungSNAT/yungSNAT/blob/main/* ]]; then
      target=${target#https://github.com/yungSNAT/yungSNAT/blob/main/}
    fi
    if [[ $target == \#* ]]; then
      if [ "$kind" != image ]; then
        frag=${target#\#}
        if [ -z "$frag" ]; then
          fail "$rel_file:$lineno: empty fragment target '$target'."
        elif ! has_anchor "$full_file" "$frag"; then
          fail "$rel_file:$lineno: missing anchor '#$frag' in '$rel_file'."
        fi
      fi
      continue
    fi
    if [[ $target == //* || $target =~ ^[A-Za-z][A-Za-z0-9+.-]*: ]]; then
      continue
    fi
    has_frag=0
    frag=""
    if [[ $target == *\#* ]]; then
      has_frag=1
      frag=${target#*\#}
    fi
    rel=${target%%[\#?]*}
    rel=${rel#/}
    if [ -z "$rel" ]; then
      fail "$rel_file:$lineno: $kind target resolves to an empty path: $target"
      continue
    fi
    if [[ "/$rel/" == *"/../"* ]]; then
      fail "$rel_file:$lineno: $kind path escapes repository root: $target"
      continue
    fi
    if [ "$kind" = image ]; then
      if [ ! -f "$root/$rel" ]; then
        fail "$rel_file:$lineno: missing image file '$rel'."
        continue
      fi
    elif [ ! -e "$root/$rel" ]; then
      fail "$rel_file:$lineno: missing relative link '$rel'."
      continue
    fi
    resolved=$(realpath "$root/$rel" 2>/dev/null || true)
    if [ -z "$resolved" ] || { [ "$resolved" != "$canon_root" ] && [[ "$resolved" != "$canon_root/"* ]]; }; then
      fail "$rel_file:$lineno: $kind path resolves outside repository root: '$rel'."
      continue
    fi
    if [ "$kind" != image ] && [ "$has_frag" -eq 1 ]; then
      if [ -z "$frag" ]; then
        fail "$rel_file:$lineno: empty fragment in '$target'."
      else
        case "$rel" in
          *.[Mm][Dd]|*.[Mm][Aa][Rr][Kk][Dd][Oo][Ww][Nn])
            if [ -f "$root/$rel" ] && ! has_anchor "$root/$rel" "$frag"; then
              fail "$rel_file:$lineno: missing anchor '#$frag' in '$rel'."
            fi
            ;;
        esac
      fi
    fi
  done < <(awk -f "$script_dir/link-targets.awk" "$full_file")
}

check_links README.md
check_links llms.txt
if [ -f "$root/FORKS.md" ]; then
  check_links FORKS.md
fi

# 3. README.md and llms.txt list matching yungSNAT repositories in both directions.
repository_statuses() {
  {
    awk -f "$bullet_repos" -v prefix=LLMS "$llms"
    awk -f "$bullet_repos" -v prefix=README "$readme"
  } | awk -f "$script_dir/repository-parity.awk" - "$llms" "$readme"
}

while IFS=$'\t' read -r status repo; do
  if [ "$status" = EMPTY ]; then
    fail "README.md lists no active yungSNAT repositories."
  elif [ "$status" = MISSING ]; then
    fail "Active repository '$repo' in README.md is missing from llms.txt."
  elif [ "$status" = EXTRA ]; then
    fail "Repository '$repo' in llms.txt is missing from README.md."
  fi
done < <(repository_statuses)

if [ "$failures" -gt 0 ]; then
  exit 1
fi
echo "Profile checks passed."
