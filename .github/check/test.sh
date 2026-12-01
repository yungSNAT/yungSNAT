#!/usr/bin/env bash
# Runs check.sh against fixture checkouts. Exits non-zero on any failure.
set -euo pipefail

check="$(cd "$(dirname "$0")" && pwd)/check.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0
export PROFILE_TODAY=2026-11-20

make_site() {
  site="$work/$1"
  mkdir -p "$site/.github/assets/cards" "$site/docs"
  printf '<svg/>\n' >"$site/.github/assets/banner.svg"
  printf '<svg/>\n' >"$site/.github/assets/banner-light.svg"
  printf '<svg/>\n' >"$site/.github/assets/cards/antifragile.svg"
  printf '# Notes\n' >"$site/docs/notes.md"

  cat >"$site/README.md" <<'EOF'
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/banner-light.svg 1x, .github/assets/banner.svg 2x">
    <img src=".github/assets/banner.svg" alt="Banner">
  </picture>
</p>

[Tools](#tools) · [Notes](docs/notes.md#notes)

## Tools

<p>
<a href="https://github.com/yungSNAT/Antifragile"><img src=".github/assets/cards/antifragile.svg" alt="Antifragile"></a>
</p>

- [Antifragile](https://github.com/yungSNAT/Antifragile): a tool that gains from disorder.

## Forks

- [OldFork](https://github.com/yungSNAT/OldFork): kept for history (archived).

## Latest releases

Releases (counts as of 14 Nov 2026).

<!-- releases:start -->
- 14 Nov 2026: [Antifragile v1.0.0](https://github.com/yungSNAT/Antifragile/releases/tag/v1.0.0), 1,234 downloads
<!-- releases:end -->
EOF

  cat >"$site/llms.txt" <<'EOF'
# yungSNAT

## Tools

- [Antifragile](https://github.com/yungSNAT/Antifragile): a tool that gains from disorder.
EOF
}

expect() {
  local want=$1 name=$2 got=0
  out=$(bash "$check" "$site" 2>&1) || got=$?
  if [ "$got" -ne "$want" ]; then
    echo "FAIL $name: exit $got, want $want"
    printf '%s\n' "$out" | sed 's/^/     /'
    failures=$((failures + 1))
  else
    echo "ok   $name"
  fi
}

make_site valid
expect 0 'valid profile with archived fork omitted from llms.txt passes'

make_site no-links-in-forks
printf '# Forks\n' >"$site/FORKS.md"
expect 0 'a Markdown file can have no link targets'

expect_parser_failure() {
  local parser=$1 status=$2 title=$3 source_check=$check source_dir fixture
  source_dir=$(dirname "$source_check")
  fixture="$work/parser-$parser"
  mkdir -p "$fixture/check" "$fixture/lib"
  cp "$source_dir/"*.awk "$fixture/check/"
  cp "$source_dir/../lib/"*.awk "$fixture/lib/"
  cat >"$fixture/check/check.sh" <<'EOF'
source "$PROFILE_CHECK_ENTRY"
EOF
  printf '%s\n' 'BEGIN { exit 9 }' >"$fixture/check/$parser"
  PROFILE_CHECK_ENTRY="$source_check" check="$fixture/check/check.sh" expect "$status" "$title"
}

make_site parser-errors
expect_parser_failure release-lines.awk 2 'a release-line parser failure fails validation'
expect_parser_failure link-targets.awk 1 'a link-target parser failure fails validation'
expect_parser_failure repository-parity.awk 1 'a repository parser failure fails validation'

make_site missing-srcset
rm "$site/.github/assets/banner-light.svg"
expect 1 'missing srcset asset fails'

make_site missing-img
rm "$site/.github/assets/cards/antifragile.svg"
expect 1 'missing img src asset fails'

make_site missing-rel-link
rm "$site/docs/notes.md"
expect 1 'missing relative markdown link fails'

make_site titled-rel-link
printf '\n[Notes](docs/notes.md "Read notes")\n' >>"$site/README.md"
expect 0 'relative markdown link with title passes'

make_site missing-href-link
printf '\n<a href="docs/missing.md">Missing</a>\n' >>"$site/README.md"
expect 1 'missing relative HTML href fails'

make_site missing-md-img
printf '\n![Broken](.github/assets/none.svg)\n' >>"$site/README.md"
expect 1 'missing markdown image fails'

make_site dir-as-md-img
printf '\n![Dir](.github/assets)\n' >>"$site/README.md"
expect 1 'directory used as markdown image fails'

make_site dir-as-img
sed 's|\.github/assets/banner\.svg|.github/assets|g' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
expect 1 'directory used as image src fails'

make_site traversal-link
printf '\n[Escape](../outside.md)\n' >>"$site/README.md"
expect 1 'relative link escaping repository root fails'

make_site symlink-outside-file
printf 'outside\n' >"$work/outside.md"
MSYS=winsymlinks:nativestrict ln -s "$work/outside.md" "$site/docs/outside.md"
printf '\n[Outside](docs/outside.md)\n' >>"$site/README.md"
expect 1 'symlink to file outside repository root fails'

make_site symlink-outside-dir
mkdir -p "$work/outside-dir"
printf 'outside\n' >"$work/outside-dir/secret.md"
MSYS=winsymlinks:nativestrict ln -s "$work/outside-dir" "$site/docs/ext"
printf '\n[Secret](docs/ext/secret.md)\n' >>"$site/README.md"
expect 1 'path through symlink directory outside repository root fails'

make_site symlink-inside
MSYS=winsymlinks:nativestrict ln -s notes.md "$site/docs/alias.md"
printf '\n[Alias](docs/alias.md)\n' >>"$site/README.md"
expect 0 'internal symlink inside repository root passes'

make_site ref-link-valid
printf '\n[notes-ref]: docs/notes.md "Notes"\n[ext-ref]: https://example.com\n' >>"$site/README.md"
expect 0 'valid markdown reference link definitions pass'

make_site ref-link-missing
printf '\n[missing-ref]: docs/missing.md "Missing"\n' >>"$site/README.md"
expect 1 'missing markdown reference link definition fails'

make_site ref-link-angle-missing
printf '\n[missing-angle]: <docs/missing.md> "Missing"\n' >>"$site/README.md"
expect 1 'missing angle-bracketed markdown reference link fails'

make_site srcset-data-uri
printf '\n<picture><source srcset="data:image/svg+xml;base64,PHN2Zy8+ 1x, .github/assets/banner.svg 2x"><img src=".github/assets/banner.svg" alt="x"></picture>\n' >>"$site/README.md"
expect 0 'data URI with comma in srcset passes'

make_site srcset-data-uri-missing
printf '\n<picture><source srcset="data:image/svg+xml;base64,PHN2Zy8+, .github/assets/missing.svg"><img src=".github/assets/banner.svg" alt="x"></picture>\n' >>"$site/README.md"
expect 1 'data URI followed by missing relative path in srcset fails'

make_site srcset-data-uri-multi-comma-ok
printf '\n<picture><source srcset="data:text/plain,hello,world 1x, .github/assets/banner.svg 2x"><img src=".github/assets/banner.svg" alt="x"></picture>\n' >>"$site/README.md"
expect 0 'multi-comma data URI with descriptor in srcset passes'

make_site srcset-data-uri-multi-comma-missing
printf '\n<picture><source srcset="data:text/plain,hello,world 1x, .github/assets/missing.svg 2x"><img src=".github/assets/banner.svg" alt="x"></picture>\n' >>"$site/README.md"
expect 1 'multi-comma data URI followed by missing path in srcset fails'
if [[ $out != *"missing image file '.github/assets/missing.svg'"* || $out == *"missing image file 'world'"* ]]; then
  echo 'FAIL multi-comma data URI error did not isolate .github/assets/missing.svg'
  printf '%s\n' "$out" | sed 's/^/     /'
  failures=$((failures + 1))
fi

make_site empty-link
printf '\n[Empty]()\n' >>"$site/README.md"
expect 1 'empty markdown link fails'

make_site empty-fragment
printf '\n[Empty](#)\n' >>"$site/README.md"
expect 1 'empty in-page fragment fails'

make_site empty-path
printf '\n[Empty](?view=summary)\n' >>"$site/README.md"
expect 1 'query without a relative path fails'

make_site empty-file-fragment
printf '\n[Empty](docs/notes.md#)\n' >>"$site/README.md"
expect 1 'empty fragment on another Markdown file fails'

make_site uppercase-attributes
printf '\n<span title="İ" ID="after-title"></span>\n<A NAME="legacy"></A>\n\n[ID](#after-title) [Legacy](#legacy)\n' >>"$site/README.md"
expect 0 'uppercase anchor attributes survive a preceding Unicode character'

make_site heading-markup-and-symbols
cat >>"$site/README.md" <<'EOF'

## Portable ¡×€。㈱︐︰！
## [Linked heading](docs/notes.md) ![Banner](.github/assets/banner.svg)

<span id="unfinished>

[Symbols](#portable-) [Markup](#linked-heading-banner)
EOF
printf '\n## Invalid \377 UTF-8\n\n[Tools](#tools)\n' >>"$site/README.md"
expect 0 'heading markup, Unicode symbols and malformed input preserve valid anchors'

make_site no-active-repositories
sed -e '/^- \[Antifragile\]/d' -e '/^<a href=/d' "$site/README.md" >"$site/README.tmp"
mv "$site/README.tmp" "$site/README.md"
expect 1 'README without an active repository fails'

make_site code-span-ignored
cat >>"$site/README.md" <<'EOF'

Try `[not-a-link](missing.md)`.

```
<img src="missing.svg">
```
EOF
expect 0 'links inside inline code and fenced blocks are ignored'

make_site missing-llms-repo
printf '\n- [SecondTool](https://github.com/yungSNAT/SecondTool): missing from llms.\n' >>"$site/README.md"
expect 1 'active repository missing from llms.txt fails'

make_site card-only-missing-llms
printf '\n<a href="https://github.com/yungSNAT/CardOnly">Card</a>\n' >>"$site/README.md"
expect 1 'card-only repository missing from llms.txt fails'

make_site extra-llms-repo
printf '\n- [GhostRepo](https://github.com/yungSNAT/GhostRepo): stale entry.\n' >>"$site/llms.txt"
expect 1 'extra repository bullet in llms.txt missing from README.md fails'

make_site extra-llms-inline-link
printf '\nSee [GhostRepo](https://github.com/yungSNAT/GhostRepo#install).\n' >>"$site/llms.txt"
expect 1 'extra inline yungSNAT repo link in llms.txt missing from README.md fails'

make_site archived-also-in-llms
printf '\n- [OldFork](https://github.com/yungSNAT/OldFork): archived.\n' >>"$site/llms.txt"
expect 0 'archived repository present in both README.md and llms.txt passes'

make_site mixed-archived-active-missing-llms
printf '\n- [Hybrid](https://github.com/yungSNAT/Hybrid): older copy (archived).\n- [Hybrid](https://github.com/yungSNAT/Hybrid): active tool.\n' >>"$site/README.md"
expect 1 'mixed archived and active repository missing from llms.txt fails'
if [[ $out != *"Active repository 'Hybrid' in README.md is missing from llms.txt."* ]]; then
  echo 'FAIL mixed archived/active error did not name Hybrid as missing'
  printf '%s\n' "$out" | sed 's/^/     /'
  failures=$((failures + 1))
fi

make_site mixed-archived-active-present-llms
printf '\n- [Hybrid](https://github.com/yungSNAT/Hybrid): older copy (archived).\n- [Hybrid](https://github.com/yungSNAT/Hybrid): active tool.\n' >>"$site/README.md"
printf '\n- [Hybrid](https://github.com/yungSNAT/Hybrid): active tool.\n' >>"$site/llms.txt"
expect 0 'mixed archived and active repository present in llms.txt passes'

make_site llms-git-suffix-valid
printf '\nClone https://github.com/yungSNAT/Antifragile.git, https://github.com/yungSNAT/OldFork.git or [self](https://github.com/yungSNAT/yungSNAT.git).\n' >>"$site/llms.txt"
expect 0 '.git suffixed repository URLs in llms.txt pass'

make_site llms-git-suffix-sentence-dot
printf '\nClone https://github.com/yungSNAT/Antifragile.git. Mirror https://github.com/yungSNAT/yungSNAT.git.\n' >>"$site/llms.txt"
expect 0 'bare sentence-ending .git. repository URLs in llms.txt pass'

make_site llms-git-suffix-bullet
sed 's|https://github\.com/yungSNAT/Antifragile)|https://github.com/yungSNAT/Antifragile.git)|' "$site/llms.txt" >"$site/llms.tmp" && mv "$site/llms.tmp" "$site/llms.txt"
expect 0 '.git suffixed repository bullet in llms.txt passes'

make_site llms-git-suffix-extra
printf '\nClone [GhostRepo](https://github.com/yungSNAT/GhostRepo.git).\n' >>"$site/llms.txt"
expect 1 'extra .git suffixed repository URL in llms.txt fails'
if [[ $out != *"Repository 'GhostRepo' in llms.txt is missing from README.md."* ]]; then
  echo 'FAIL extra .git URL did not strip .git suffix in error'
  printf '%s\n' "$out" | sed 's/^/     /'
  failures=$((failures + 1))
fi

make_site llms-git-suffix-sentence-dot-extra
printf '\nClone https://github.com/yungSNAT/GhostRepo.git.\n' >>"$site/llms.txt"
expect 1 'extra bare sentence-ending .git. URL in llms.txt fails'
if [[ $out != *"Repository 'GhostRepo' in llms.txt is missing from README.md."* ]]; then
  echo 'FAIL extra bare .git. URL did not strip trailing dot and .git suffix in error'
  printf '%s\n' "$out" | sed 's/^/     /'
  failures=$((failures + 1))
fi

make_site card-git-suffix-valid
sed 's|href="https://github\.com/yungSNAT/Antifragile"|href="https://github.com/yungSNAT/Antifragile.git"|' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
printf '\n<a href="https://github.com/yungSNAT/yungSNAT.git">Profile</a>\n' >>"$site/README.md"
expect 0 '.git suffixed README.md card hrefs pass'

make_site card-git-suffix-missing-llms
printf '\n<a href="https://github.com/yungSNAT/CardOnly.git">Card</a>\n' >>"$site/README.md"
expect 1 '.git suffixed card-only repository missing from llms.txt fails'
if [[ $out != *"Active repository 'CardOnly' in README.md is missing from llms.txt."* ]]; then
  echo 'FAIL .git card href did not strip .git suffix in error'
  printf '%s\n' "$out" | sed 's/^/     /'
  failures=$((failures + 1))
fi

make_site unicode-dash-and-emoji-anchors-valid
printf '\n## Tools \342\200\224 notes\n## Tools\342\200\224tight\n## Tools \342\200\223 en-dash\n## \360\237\232\200 Quick start\n## Quick \360\237\232\200 start\n## Quick start \360\237\232\200\n## Check \342\234\205 done\n## Warn \342\232\240\357\270\217 note\n## Family \360\237\221\250\342\200\215\360\237\221\251\342\200\215\360\237\221\247 test\n## \303\211cole Caf\303\251\n## Quotes \342\200\234smart\342\200\235 \342\200\230single\342\200\231\n## Hello \342\200\224 World\n## Hello \342\200\223 World\n## Math \342\237\202 perp \342\237\266 arrow \342\240\201 braille\n## Sup \342\201\260 \342\201\261 \342\201\264 \342\201\272 \342\201\277 \342\202\200 \342\202\212 \342\202\220\n## England \360\237\217\264\363\240\201\247\363\240\201\242\363\240\201\245\363\240\201\256\363\240\201\247\363\240\201\277 flag\n## Care \342\204\205 \342\204\236 \342\204\256\n## Tilde \342\270\257 vert\n## Seg \360\237\257\260\360\237\257\271 digits\n\n[Em](#tools--notes) [Tight](#toolstight) [En](#tools--en-dash) [Lead](#-quick-start) [Mid](#quick--start) [Trail](#quick-start-) [Check](#check--done) [Warn](#warn-\357\270\217-note) [WarnPct](#warn-%%ef%%b8%%8f-note) [Family](#family-\342\200\215\342\200\215-test) [Cafe](#\303\251cole-caf\303\251) [CafeUp](#\303\211cole-Caf\303\251) [CafePct](#%%c3%%a9cole-caf%%c3%%a9) [Quotes](#quotes-smart-single) [H1](#hello--world) [H2](#hello--world-1) [Math](#math--perp--arrow--braille) [Sup](#sup--\342\201\261---\342\201\277---\342\202\220) [England](#england--flag) [Care](#care---) [Tilde](#tilde-\342\270\257-vert) [Seg](#seg-\360\237\257\260\360\237\257\271-digits)\n' >>"$site/README.md"
expect 0 'GitHub heading slugs for Unicode dashes, symbols, emoji, tags and letters pass'

make_site em-dash-raw-anchor-fails
printf '\n## Tools \342\200\224 notes\n\n[Bad](#tools-\342\200\224-notes)\n' >>"$site/README.md"
expect 1 'fragment retaining em dash fails'

make_site leading-emoji-missing-hyphen-fails
printf '\n## \360\237\232\200 Quick start\n\n[Bad](#quick-start)\n' >>"$site/README.md"
expect 1 'fragment dropping leading hyphen after leading emoji fails'

make_site emoji-only-heading-has-no-anchor
printf '\n## \360\237\232\200\n\n[Bad](#\360\237\232\200)\n' >>"$site/README.md"
expect 1 'emoji-only heading produces no anchor'

make_site warn-emoji-dropped-fe0f-fails
printf '\n## Warn \342\232\240\357\270\217 note\n\n[Bad](#warn--note)\n' >>"$site/README.md"
expect 1 'fragment dropping U+FE0F variation selector fails'

make_site pct-nul-fragment-fails
printf '\n[Bad](#tools%%00)\n' >>"$site/README.md"
expect 1 'percent-encoded NUL in fragment fails'

make_site unicode-case-folding-anchors
printf '\n## \316\224\316\237\316\232\316\231\316\234\316\227\n## \316\237\316\224\316\237\316\243 \316\243\316\231\316\223\316\234\316\221\n## \316\206\316\210\316\211\316\212\316\214\316\216\316\217\n## \320\237\320\240\320\230\320\222\320\225\320\242 \320\201\320\226\n## \304\214\305\230\305\240\305\275 \305\201\304\260\305\270 \341\272\236\n## \324\261\324\262\324\263\n## \357\274\241\357\274\242\357\274\272\n## \360\220\220\200\360\220\220\201\n\n[Gr](#\316\264\316\277\316\272\316\271\316\274\316\267) [GrUp](#\316\224\316\237\316\232\316\231\316\234\316\227) [GrPct](#%%ce%%b4%%ce%%bf%%ce%%ba%%ce%%b9%%ce%%bc%%ce%%b7) [Sig](#\316\277\316\264\316\277\317\203-\317\203\316\271\316\263\316\274\316\261) [GrAcc](#\316\254\316\255\316\256\316\257\317\214\317\215\317\216) [Cyr](#\320\277\321\200\320\270\320\262\320\265\321\202-\321\221\320\266) [Lat](#\304\215\305\231\305\241\305\276-\305\202i\314\207\303\277-\303\237) [Arm](#\325\241\325\242\325\243) [Fw](#\357\275\201\357\275\202\357\275\232) [Des](#\360\220\220\250\360\220\220\251)\n' >>"$site/README.md"
expect 0 'GitHub Unicode lowercase heading slugs (Greek, Cyrillic, Latin-Extended, Armenian, fullwidth, Deseret) pass'

make_site greek-html-id-case-mismatch
printf '\n<a id="\316\224\316\237\316\232\316\231\316\234\316\227"></a>\n\n[Bad](#\316\264\316\277\316\272\316\271\316\274\316\267)\n' >>"$site/README.md"
expect 1 'lowercase Greek fragment differing in case from HTML id fails'

bullet_awk="$(cd "$(dirname "$0")" && pwd)/../lib/bullet-repos.awk"
printf '```\n- [Inside](https://github.com/yungSNAT/Inside)\n' >"$work/fence1.md"
printf -- '- [AfterFence](https://github.com/yungSNAT/AfterFence)\n' >"$work/fence2.md"
multi_out=$(awk -f "$bullet_awk" "$work/fence1.md" "$work/fence2.md")
if [ "$multi_out" != $'active\tAfterFence' ]; then
  echo 'FAIL bullet-repos.awk did not reset fence state on a second file'
  printf '%s\n' "$multi_out" | sed 's/^/     /'
  failures=$((failures + 1))
else
  echo 'ok   bullet-repos.awk resets fence state across input files'
fi

cat >"$work/nested-fence.md" <<'EOF'
````markdown
```
- [FakeInner](https://github.com/yungSNAT/FakeInner)
```
- [StillFenced](https://github.com/yungSNAT/StillFenced)
~~~~
- [AlsoFenced](https://github.com/yungSNAT/AlsoFenced)
````
~~~
```
- [InsideTilde](https://github.com/yungSNAT/InsideTilde)
~~~
- [AfterNested](https://github.com/yungSNAT/AfterNested)
EOF
nested_out=$(awk -f "$bullet_awk" "$work/nested-fence.md")
if [ "$nested_out" != $'active\tAfterNested' ]; then
  echo 'FAIL bullet-repos.awk closed a fence on a shorter or mismatched delimiter'
  printf '%s\n' "$nested_out" | sed 's/^/     /'
  failures=$((failures + 1))
else
  echo 'ok   bullet-repos.awk tracks opening fence delimiter and length'
fi

cat >"$work/invalid-fence-openers.md" <<'EOF'
    ```
- [AfterFourSpaceOpener](https://github.com/yungSNAT/AfterFourSpaceOpener)
```info`with-backtick
- [AfterBacktickInfo](https://github.com/yungSNAT/AfterBacktickInfo)
EOF
opener_out=$(awk -f "$bullet_awk" "$work/invalid-fence-openers.md")
if [ "$opener_out" != $'active\tAfterFourSpaceOpener\nactive\tAfterBacktickInfo' ]; then
  echo 'FAIL bullet-repos.awk treated an invalid delimiter as a fence opener'
  printf '%s\n' "$opener_out" | sed 's/^/     /'
  failures=$((failures + 1))
else
  echo 'ok   bullet-repos.awk ignores 4-space indentation and backticks in backtick fence info'
fi

cat >"$work/indent-close-4sp.md" <<'EOF'
   ```
    ```
- [StillInsideFourSpace](https://github.com/yungSNAT/StillInsideFourSpace)
   ```
- [AfterThreeSpaceClose](https://github.com/yungSNAT/AfterThreeSpaceClose)
EOF
indent_close_out=$(awk -f "$bullet_awk" "$work/indent-close-4sp.md")
if [ "$indent_close_out" != $'active\tAfterThreeSpaceClose' ]; then
  echo 'FAIL bullet-repos.awk closed a fence on a 4-space-indented delimiter'
  printf '%s\n' "$indent_close_out" | sed 's/^/     /'
  failures=$((failures + 1))
else
  echo 'ok   bullet-repos.awk ignores 4-space-indented fence closers and honours 3-space fences'
fi

printf '\t\140\140\140\n- [AfterTabOpener](https://github.com/yungSNAT/AfterTabOpener)\n~~~\n\t~~~\n- [StillInsideTab](https://github.com/yungSNAT/StillInsideTab)\n~~~\n- [AfterTabClose](https://github.com/yungSNAT/AfterTabClose)\n' >"$work/indent-tab.md"
indent_tab_out=$(awk -f "$bullet_awk" "$work/indent-tab.md")
if [ "$indent_tab_out" != $'active\tAfterTabOpener\nactive\tAfterTabClose' ]; then
  echo 'FAIL bullet-repos.awk treated a tab-indented delimiter as a fence'
  printf '%s\n' "$indent_tab_out" | sed 's/^/     /'
  failures=$((failures + 1))
else
  echo 'ok   bullet-repos.awk ignores tab-indented fence openers and closers'
fi

make_site missing-same-file-anchor
printf '\n[Missing](#does-not-exist)\n' >>"$site/README.md"
expect 1 'missing same-file #fragment anchor fails'

make_site missing-cross-file-anchor
printf '\n[Missing](docs/notes.md#does-not-exist)\n' >>"$site/README.md"
expect 1 'missing cross-file #fragment anchor fails'

make_site duplicate-and-html-anchors
printf '\n<a id="custom-id"></a>\n\n## Tools\n\n[Second Tools](#tools-1) · [Custom](#custom-id)\n' >>"$site/README.md"
expect 0 'duplicate heading suffix and HTML id anchors pass'

make_site html-id-case-mismatch
printf '\n<a id="Install"></a>\n\n[Install](#install)\n' >>"$site/README.md"
expect 1 'fragment differing in case from an HTML id fails'

make_site heading-fragment-upper-case
printf '\n[Tools](#Tools)\n' >>"$site/README.md"
expect 0 'upper-case fragment for a heading slug passes'

make_site self-repo-blob-anchor-valid
printf '\n## Reusing this code\n' >"$site/AGENTS.md"
printf '\n[Reuse](https://github.com/yungSNAT/yungSNAT/blob/main/AGENTS.md#reusing-this-code)\n' >>"$site/llms.txt"
expect 0 'valid self-repo blob/main link and anchor in llms.txt passes'

make_site self-repo-blob-anchor-missing
printf '\n## Reusing this code\n' >"$site/AGENTS.md"
printf '\n[Reuse](https://github.com/yungSNAT/yungSNAT/blob/main/AGENTS.md#wrong-anchor)\n' >>"$site/llms.txt"
expect 1 'missing anchor on self-repo blob/main link in llms.txt fails'

make_site forks-broken-anchor
printf '# Forks\n\n[Broken](#nope)\n' >"$site/FORKS.md"
expect 1 'broken #fragment anchor in FORKS.md fails'

make_site missing-end-marker
sed '/releases:end/d' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
expect 1 'missing releases:end marker fails'

make_site reversed-markers
awk '
  /releases:start/ { print "<!-- releases:end -->"; next }
  /releases:end/ { print "<!-- releases:start -->"; next }
  { print }
' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
expect 1 'reversed release markers fail'

make_site duplicate-start-marker
printf '\n<!-- releases:start -->\n' >>"$site/README.md"
expect 1 'duplicate releases:start marker fails'

make_site stray-inline-marker
printf '\n<!-- releases:start --> stray\n' >>"$site/README.md"
expect 1 'stray inline release marker fails'

make_site release-without-count
sed 's|, 1,234 downloads$||' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
expect 1 'release line without a download count fails'

make_site release-bad-count
sed 's|, 1,234 downloads$|, 1234 downloads|' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
expect 1 'release line with an unseparated count fails'

make_site release-one-download
sed 's|, 1,234 downloads$|, 1 download|' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
expect 0 'release line with 1 download passes'

make_site release-zero-downloads
sed 's|, 1,234 downloads$|, 0 downloads|' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
expect 0 'release line with 0 downloads passes'

make_site release-one-downloads
sed 's|, 1,234 downloads$|, 1 downloads|' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
expect 1 "release line with '1 downloads' fails"

make_site release-two-download
sed 's|, 1,234 downloads$|, 2 download|' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
expect 1 "release line with '2 download' fails"

make_site release-million
sed 's|, 1,234 downloads$|, 1,000,000 downloads|' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
expect 0 'release line with 1,000,000 downloads passes'

make_site release-crlf
sed 's/$/\r/' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
expect 0 'CRLF README passes'

make_site release-other-line
awk '/releases:start/ { print; print "Some notes."; next } { print }' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
expect 1 'a line between the release markers that is not a release fails'

make_site counts-14-days-old
PROFILE_TODAY=2026-11-28 expect 0 'counts 14 days old pass'

make_site counts-15-days-old
PROFILE_TODAY=2026-11-29 expect 1 'counts 15 days old fail'

make_site counts-future
PROFILE_TODAY=2026-11-13 expect 1 'counts dated after today fail'

make_site counts-across-year
sed 's|counts as of 14 Nov 2026|counts as of 25 Dec 2026|' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
PROFILE_TODAY=2027-01-08 expect 0 'counts 14 days old across a new year pass'
PROFILE_TODAY=2027-01-09 expect 1 'counts 15 days old across a new year fail'

make_site counts-undated
sed 's|counts as of 14 Nov 2026|counts as of today|' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
expect 1 'counts without a date fail'

make_site counts-bad-month
sed 's|counts as of 14 Nov 2026|counts as of 14 Nox 2026|' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
expect 1 'counts with an unknown month fail'

make_site counts-dated-twice
printf '\nOld counts as of 13 Nov 2026.\n' >>"$site/README.md"
expect 1 'two counts-as-of dates fail'

make_site counts-two-dates-on-one-line
sed 's|counts as of 14 Nov 2026|counts as of 14 Nov 2026, counts as of 13 Nov 2026|' "$site/README.md" >"$site/README.tmp" && mv "$site/README.tmp" "$site/README.md"
expect 1 'two counts-as-of dates on one line fail'

make_site missing-llms-file
rm "$site/llms.txt"
expect 2 'missing llms.txt exits 2'

make_site missing-readme
rm -- "$site/README.md"
expect 2 'missing README.md exits 2'

cat >"$work/link-targets.md" <<'EOF'
<img srcset="">
<img srcset="data:image/png;base64,">
<img srcset="data:image/png;base64,AAAA 2x">
<img srcset="data:image/png;base64,AAAA 2x, ">
<img srcset="banner.svg 1x, ">
<a href="incomplete
[blank]:
[angle](<docs/notes.md>)
[unclosed](<unfinished
[nested](images/icon(foo).svg)
EOF
printf '%s\n' \
  $'image\t1\t' \
  $'image\t2\tdata:image/png;base64' \
  $'image\t2\t' \
  $'image\t3\tdata:image/png;base64,AAAA' \
  $'image\t4\tdata:image/png;base64,AAAA' \
  $'image\t4\t' \
  $'image\t5\tbanner.svg' \
  $'image\t5\t' \
  $'link\t7\t' \
  $'link\t8\tdocs/notes.md' \
  $'link\t10\timages/icon(foo).svg' >"$work/link-targets.expected"
awk -f "$(dirname "$check")/link-targets.awk" "$work/link-targets.md" >"$work/link-targets.actual"
if diff -u "$work/link-targets.expected" "$work/link-targets.actual"; then
  echo 'ok   scanner handles empty source sets and quoted and nested targets'
else
  echo 'FAIL link-target scanner returned unexpected targets'
  failures=$((failures + 1))
fi

[ "$failures" -eq 0 ] || { echo "$failures failed"; exit 1; }
echo 'all passed'
