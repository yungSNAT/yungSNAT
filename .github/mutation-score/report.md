# Mutation score (profile anchors)

Measured locally on 2026-12-13 UTC at [88210a7db8555dea4ba8939ddc90918bc20a68eb](https://github.com/yungSNAT/yungSNAT/commit/88210a7db8555dea4ba8939ddc90918bc20a68eb) · [.github/tools/profile/src/anchors.rs](https://github.com/yungSNAT/yungSNAT/blob/88210a7db8555dea4ba8939ddc90918bc20a68eb/.github/tools/profile/src/anchors.rs).

**67.7%** from 101 caught, 44 missed and 4 timed out. Excluded for compilation errors in the mutated source · 28.

Selected tests passed in both the clean run and the baseline · 4.

| Mutation | Outcome |
| --- | --- |
| `src/anchors.rs:9:5: replace utf8_lower -> Vec<u8> with vec![]` | CaughtMutant |
| `src/anchors.rs:9:5: replace utf8_lower -> Vec<u8> with vec![0]` | CaughtMutant |
| `src/anchors.rs:9:5: replace utf8_lower -> Vec<u8> with vec![1]` | CaughtMutant |
| `src/anchors.rs:25:5: replace is_stripped -> bool with true` | CaughtMutant |
| `src/anchors.rs:25:5: replace is_stripped -> bool with false` | CaughtMutant |
| `src/anchors.rs:26:9: delete match arm 128..= 191 in is_stripped` | MissedMutant |
| `src/anchors.rs:27:9: delete match arm 215 \| 247 in is_stripped` | MissedMutant |
| `src/anchors.rs:28:9: delete match arm 8192..= 8303 in is_stripped` | CaughtMutant |
| `src/anchors.rs:29:9: delete match arm 8304..= 8334 in is_stripped` | CaughtMutant |
| `src/anchors.rs:30:9: delete match arm 8352..= 8399 in is_stripped` | MissedMutant |
| `src/anchors.rs:31:9: delete match arm 8448..= 8449 \| 8451..= 8454 \| 8456 \| 8457 \| 8468 \| 8470..= 8472 \| 8478..= 8483 \| 8485 \| 8487 \| 8489 \| 8494 \| 8506 \| 8507 \| 8512..= 8516 \| 8522..= 8525 \| 8527 in is_stripped` | CaughtMutant |
| `src/anchors.rs:47:9: delete match arm 8592..= 11263 in is_stripped` | CaughtMutant |
| `src/anchors.rs:48:9: delete match arm 11776..= 11903 in is_stripped` | MissedMutant |
| `src/anchors.rs:49:9: delete match arm 12288..= 12292 \| 12296..= 12320 \| 12336 \| 12342 \| 12343 \| 12349..= 12351 in is_stripped` | MissedMutant |
| `src/anchors.rs:50:9: delete match arm 12800..= 13311 in is_stripped` | MissedMutant |
| `src/anchors.rs:51:9: delete match arm 65040..= 65055 in is_stripped` | MissedMutant |
| `src/anchors.rs:52:9: delete match arm 65072..= 65135 in is_stripped` | MissedMutant |
| `src/anchors.rs:53:9: delete match arm 65281..= 65295 \| 65306..= 65312 \| 65339..= 65342 \| 65344 \| 65371..= 65381 \| 65504..= 65519 in is_stripped` | MissedMutant |
| `src/anchors.rs:56:9: delete match arm 126976..= 130047 in is_stripped` | CaughtMutant |
| `src/anchors.rs:57:9: delete match arm 917536..= 917631 in is_stripped` | CaughtMutant |
| `src/anchors.rs:26:22: delete ! in is_stripped` | MissedMutant |
| `src/anchors.rs:28:24: delete ! in is_stripped` | CaughtMutant |
| `src/anchors.rs:29:24: delete ! in is_stripped` | CaughtMutant |
| `src/anchors.rs:48:29: replace != with == in is_stripped` | CaughtMutant |
| `src/anchors.rs:52:26: delete ! in is_stripped` | MissedMutant |
| `src/anchors.rs:56:28: delete ! in is_stripped` | CaughtMutant |
| `src/anchors.rs:65:5: replace strip_inline -> Vec<u8> with vec![]` | CaughtMutant |
| `src/anchors.rs:65:5: replace strip_inline -> Vec<u8> with vec![0]` | CaughtMutant |
| `src/anchors.rs:65:5: replace strip_inline -> Vec<u8> with vec![1]` | CaughtMutant |
| `src/anchors.rs:67:13: replace < with == in strip_inline` | CaughtMutant |
| `src/anchors.rs:67:13: replace < with > in strip_inline` | CaughtMutant |
| `src/anchors.rs:67:13: replace < with <= in strip_inline` | MissedMutant |
| `src/anchors.rs:70:30: replace == with != in strip_inline` | CaughtMutant |
| `src/anchors.rs:71:39: replace && with \|\| in strip_inline` | CaughtMutant |
| `src/anchors.rs:71:31: replace == with != in strip_inline` | CaughtMutant |
| `src/anchors.rs:71:44: replace > with == in strip_inline` | CaughtMutant |
| `src/anchors.rs:71:44: replace > with < in strip_inline` | CaughtMutant |
| `src/anchors.rs:71:44: replace > with >= in strip_inline` | MissedMutant |
| `src/anchors.rs:73:43: replace + with - in strip_inline` | CaughtMutant |
| `src/anchors.rs:73:43: replace + with * in strip_inline` | CaughtMutant |
| `src/anchors.rs:74:23: replace += with -= in strip_inline` | CaughtMutant |
| `src/anchors.rs:74:23: replace += with *= in strip_inline` | Timeout |
| `src/anchors.rs:81:18: delete ! in strip_inline` | CaughtMutant |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with None` | CaughtMutant |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((0, Range::new(), 0))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((0, Range::new(), 1))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((0, Range::from_iter([0]), 0))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((0, Range::from_iter([0]), 1))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((0, Range::new(0), 0))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((0, Range::new(0), 1))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((0, Range::from(0), 0))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((0, Range::from(0), 1))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((0, Range::from_iter([1]), 0))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((0, Range::from_iter([1]), 1))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((0, Range::new(1), 0))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((0, Range::new(1), 1))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((0, Range::from(1), 0))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((0, Range::from(1), 1))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((1, Range::new(), 0))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((1, Range::new(), 1))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((1, Range::from_iter([0]), 0))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((1, Range::from_iter([0]), 1))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((1, Range::new(0), 0))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((1, Range::new(0), 1))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((1, Range::from(0), 0))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((1, Range::from(0), 1))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((1, Range::from_iter([1]), 0))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((1, Range::from_iter([1]), 1))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((1, Range::new(1), 0))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((1, Range::new(1), 1))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((1, Range::from(1), 0))` | Unviable |
| `src/anchors.rs:88:5: replace md_link -> Option<(usize, std::ops::Range<usize>, usize)> with Some((1, Range::from(1), 1))` | Unviable |
| `src/anchors.rs:88:13: replace != with == in md_link` | CaughtMutant |
| `src/anchors.rs:91:23: replace + with - in md_link` | MissedMutant |
| `src/anchors.rs:91:23: replace + with * in md_link` | CaughtMutant |
| `src/anchors.rs:91:19: replace + with - in md_link` | CaughtMutant |
| `src/anchors.rs:91:19: replace + with * in md_link` | CaughtMutant |
| `src/anchors.rs:91:29: replace + with - in md_link` | CaughtMutant |
| `src/anchors.rs:91:29: replace + with * in md_link` | MissedMutant |
| `src/anchors.rs:91:67: replace \|\| with && in md_link` | CaughtMutant |
| `src/anchors.rs:91:59: replace == with != in md_link` | MissedMutant |
| `src/anchors.rs:91:72: replace == with != in md_link` | CaughtMutant |
| `src/anchors.rs:92:25: replace \|\| with && in md_link` | CaughtMutant |
| `src/anchors.rs:92:17: replace != with == in md_link` | CaughtMutant |
| `src/anchors.rs:92:45: replace != with == in md_link` | CaughtMutant |
| `src/anchors.rs:92:40: replace + with - in md_link` | CaughtMutant |
| `src/anchors.rs:92:40: replace + with * in md_link` | CaughtMutant |
| `src/anchors.rs:95:27: replace + with - in md_link` | CaughtMutant |
| `src/anchors.rs:95:27: replace + with * in md_link` | CaughtMutant |
| `src/anchors.rs:95:23: replace + with - in md_link` | CaughtMutant |
| `src/anchors.rs:95:23: replace + with * in md_link` | CaughtMutant |
| `src/anchors.rs:95:37: replace + with - in md_link` | CaughtMutant |
| `src/anchors.rs:95:37: replace + with * in md_link` | CaughtMutant |
| `src/anchors.rs:95:67: replace == with != in md_link` | CaughtMutant |
| `src/anchors.rs:96:26: replace && with \|\| in md_link` | CaughtMutant |
| `src/anchors.rs:96:22: replace > with == in md_link` | MissedMutant |
| `src/anchors.rs:96:22: replace > with < in md_link` | MissedMutant |
| `src/anchors.rs:96:22: replace > with >= in md_link` | MissedMutant |
| `src/anchors.rs:96:38: replace == with != in md_link` | CaughtMutant |
| `src/anchors.rs:96:33: replace - with + in md_link` | MissedMutant |
| `src/anchors.rs:96:33: replace - with / in md_link` | MissedMutant |
| `src/anchors.rs:96:50: replace - with + in md_link` | MissedMutant |
| `src/anchors.rs:96:50: replace - with / in md_link` | MissedMutant |
| `src/anchors.rs:97:20: replace + with - in md_link` | CaughtMutant |
| `src/anchors.rs:97:20: replace + with * in md_link` | MissedMutant |
| `src/anchors.rs:97:38: replace + with - in md_link` | CaughtMutant |
| `src/anchors.rs:97:38: replace + with * in md_link` | MissedMutant |
| `src/anchors.rs:101:5: replace slug -> Option<Vec<u8>> with None` | CaughtMutant |
| `src/anchors.rs:101:5: replace slug -> Option<Vec<u8>> with Some(vec![])` | CaughtMutant |
| `src/anchors.rs:101:5: replace slug -> Option<Vec<u8>> with Some(vec![0])` | CaughtMutant |
| `src/anchors.rs:101:5: replace slug -> Option<Vec<u8>> with Some(vec![1])` | CaughtMutant |
| `src/anchors.rs:106:17: delete match arm ' ' in slug` | CaughtMutant |
| `src/anchors.rs:107:17: delete match arm 'a'..= 'z' \| '0'..= '9' \| '-' \| '_' in slug` | CaughtMutant |
| `src/anchors.rs:108:22: replace match guard c.is_ascii() \|\| is_stripped(c as u32) with true in slug` | CaughtMutant |
| `src/anchors.rs:108:22: replace match guard c.is_ascii() \|\| is_stripped(c as u32) with false in slug` | CaughtMutant |
| `src/anchors.rs:108:35: replace \|\| with && in slug` | CaughtMutant |
| `src/anchors.rs:120:11: replace += with -= in slug` | CaughtMutant |
| `src/anchors.rs:120:11: replace += with *= in slug` | CaughtMutant |
| `src/anchors.rs:129:5: replace heading -> Option<&[u8]> with None` | CaughtMutant |
| `src/anchors.rs:129:5: replace heading -> Option<&[u8]> with Some(Vec::leak(Vec::new()))` | CaughtMutant |
| `src/anchors.rs:129:5: replace heading -> Option<&[u8]> with Some(Vec::leak(vec![0]))` | CaughtMutant |
| `src/anchors.rs:129:5: replace heading -> Option<&[u8]> with Some(Vec::leak(vec![1]))` | CaughtMutant |
| `src/anchors.rs:129:57: replace == with != in heading` | CaughtMutant |
| `src/anchors.rs:131:46: replace == with != in heading` | CaughtMutant |
| `src/anchors.rs:133:35: replace \|\| with && in heading` | CaughtMutant |
| `src/anchors.rs:133:8: delete ! in heading` | CaughtMutant |
| `src/anchors.rs:133:38: delete ! in heading` | CaughtMutant |
| `src/anchors.rs:137:42: delete ! in heading` | MissedMutant |
| `src/anchors.rs:137:72: replace + with - in heading` | MissedMutant |
| `src/anchors.rs:137:72: replace + with * in heading` | MissedMutant |
| `src/anchors.rs:138:52: replace != with == in heading` | MissedMutant |
| `src/anchors.rs:138:77: replace + with - in heading` | MissedMutant |
| `src/anchors.rs:138:77: replace + with * in heading` | MissedMutant |
| `src/anchors.rs:139:34: replace && with \|\| in heading` | MissedMutant |
| `src/anchors.rs:139:24: replace < with == in heading` | MissedMutant |
| `src/anchors.rs:139:24: replace < with > in heading` | MissedMutant |
| `src/anchors.rs:139:24: replace < with <= in heading` | MissedMutant |
| `src/anchors.rs:143:33: delete ! in heading` | MissedMutant |
| `src/anchors.rs:144:34: replace + with - in heading` | MissedMutant |
| `src/anchors.rs:144:34: replace + with * in heading` | MissedMutant |
| `src/anchors.rs:151:5: replace pct_decode -> Vec<u8> with vec![]` | CaughtMutant |
| `src/anchors.rs:151:5: replace pct_decode -> Vec<u8> with vec![0]` | CaughtMutant |
| `src/anchors.rs:151:5: replace pct_decode -> Vec<u8> with vec![1]` | CaughtMutant |
| `src/anchors.rs:153:13: replace < with == in pct_decode` | CaughtMutant |
| `src/anchors.rs:153:13: replace < with > in pct_decode` | CaughtMutant |
| `src/anchors.rs:153:13: replace < with <= in pct_decode` | CaughtMutant |
| `src/anchors.rs:159:24: replace match guard s[i] == b'%' && v > 0 with true in pct_decode` | CaughtMutant |
| `src/anchors.rs:159:24: replace match guard s[i] == b'%' && v > 0 with false in pct_decode` | CaughtMutant |
| `src/anchors.rs:155:23: replace + with - in pct_decode` | CaughtMutant |
| `src/anchors.rs:155:23: replace + with * in pct_decode` | CaughtMutant |
| `src/anchors.rs:156:26: replace + with - in pct_decode` | CaughtMutant |
| `src/anchors.rs:156:26: replace + with * in pct_decode` | CaughtMutant |
| `src/anchors.rs:157:35: replace + with - in pct_decode` | CaughtMutant |
| `src/anchors.rs:157:35: replace + with * in pct_decode` | CaughtMutant |
| `src/anchors.rs:157:30: replace * with + in pct_decode` | CaughtMutant |
| `src/anchors.rs:157:30: replace * with / in pct_decode` | CaughtMutant |
| `src/anchors.rs:159:37: replace && with \|\| in pct_decode` | CaughtMutant |
| `src/anchors.rs:159:29: replace == with != in pct_decode` | CaughtMutant |
| `src/anchors.rs:159:42: replace > with == in pct_decode` | CaughtMutant |
| `src/anchors.rs:159:42: replace > with < in pct_decode` | CaughtMutant |
| `src/anchors.rs:159:42: replace > with >= in pct_decode` | MissedMutant |
| `src/anchors.rs:161:19: replace += with -= in pct_decode` | Timeout |
| `src/anchors.rs:161:19: replace += with *= in pct_decode` | Timeout |
| `src/anchors.rs:165:19: replace += with -= in pct_decode` | CaughtMutant |
| `src/anchors.rs:165:19: replace += with *= in pct_decode` | Timeout |
| `src/anchors.rs:175:5: replace has_anchor -> bool with true` | CaughtMutant |
| `src/anchors.rs:175:5: replace has_anchor -> bool with false` | CaughtMutant |
| `src/anchors.rs:184:60: replace && with \|\| in has_anchor` | MissedMutant |
| `src/anchors.rs:184:35: replace && with \|\| in has_anchor` | MissedMutant |
| `src/anchors.rs:184:27: replace == with != in has_anchor` | CaughtMutant |
| `src/anchors.rs:184:52: replace == with != in has_anchor` | MissedMutant |
| `src/anchors.rs:184:44: replace \| with & in has_anchor` | CaughtMutant |
| `src/anchors.rs:184:44: replace \| with ^ in has_anchor` | CaughtMutant |
| `src/anchors.rs:188:50: delete ! in has_anchor` | CaughtMutant |
| `src/anchors.rs:194:9: replace \|\| with && in has_anchor` | CaughtMutant |
| `src/anchors.rs:193:9: replace \|\| with && in has_anchor` | MissedMutant |
| `src/anchors.rs:192:9: replace \|\| with && in has_anchor` | MissedMutant |

Rust mutation score v1 uses 100 × caught / (caught + missed + timed out), rounded down to one decimal place. No viable mutants gives N/A. Only the named production file is in scope. No extra exclusions.

## Reproduce the measurement

Use a disposable checkout of the measured commit on Linux x86-64 with Rust 1.100.1 and cargo-mutants 27.1.0. The run used default features and offline dependencies. The command temporarily changes the selected source file.

~~~sh
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_TERM_COLOR=never RUST_TEST_THREADS=1
cd .github/tools/profile
cargo test --locked -p profile --test=check_scanners
cargo mutants --no-config --no-shuffle --package profile --file src/anchors.rs --cargo-arg=--locked --cargo-arg=--test=check_scanners --in-place --timeout 90
~~~

## Updates

This is the last verified result for the scope above. To refresh it, run the manual mutation workflow on the default branch, check the evidence and submit the report and badge together for review. A failed run leaves the last verified result in place.
