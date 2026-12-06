# Porting notes

This crate replaces the profile's shell and AWK scripts. Each subcommand keeps the old script's output, messages and exit statuses.

| Subcommand | Replaces |
| --- | --- |
| `releases README.md` | `.github/releases/update.sh` with `read-release-list.awk`, `write-release-list.awk` and the shared `bullet-repos.awk` and `release-markers.awk` |
| `activity README.md` | `.github/releases/activity.sh` and its jq filter |
| `check [ROOT]` | `.github/check/check.sh` with `anchors.awk`, `link-targets.awk`, `release-lines.awk` and `repository-parity.awk` |
| `changelog-line` | `.github/actions/changelog-line/check.sh` |

The tests in `tests/` repeat every case of the old shell suites, and the Ruby coverage runner gives way to `cargo llvm-cov`.

## Intended differences

- No dependencies, so the scheduled workflows build the crate in seconds. JSON is read by `src/json.rs`, and the patterns `changelog-line` takes are still matched by `grep -E`, as before.
- Release and merge dates must be GitHub's `YYYY-MM-DDTHH:MM:SSZ` form; the old release script also took any date GNU `date` reads.
- Heading slugs lower-case with Rust's Unicode tables, which the old AWK table copied.
- The tools the scripts needed (jq, GNU date, awk) are no longer needed, so a missing jq no longer stops the recent work list.
- A search result whose `number` is not a whole number, or whose `items` is an object, is refused rather than listed.
