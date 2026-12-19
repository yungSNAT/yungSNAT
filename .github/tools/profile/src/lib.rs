//! Keeps the profile README's generated lists current and checks the profile.
//!
//! `releases README.md` rewrites the latest release list, `activity README.md`
//! the recent work list, `check [ROOT]` validates README.md, llms.txt and
//! FORKS.md, and `changelog-line` backs the changelog-line action.

use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;

pub mod activity;
mod anchors;
pub mod changelog;
pub mod check;
pub mod json;
mod links;
pub mod releases;

/// What a `gh` call printed and whether it succeeded.
pub struct GhOutput {
    pub ok: bool,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// Runs the `gh` on PATH. A missing `gh` is a failed call.
pub fn system_gh(args: &[String]) -> GhOutput {
    match Command::new("gh").args(args).output() {
        Ok(o) => GhOutput {
            ok: o.status.success(),
            stdout: o.stdout,
            stderr: o.stderr,
        },
        Err(e) => GhOutput {
            ok: false,
            stdout: Vec::new(),
            stderr: format!("gh: {e}\n").into_bytes(),
        },
    }
}

const USAGE: &str =
    "usage: profile releases README.md | activity README.md | check [ROOT] | changelog-line";

/// Runs one subcommand and returns its exit status.
pub fn run(
    args: &[String],
    env: &dyn Fn(&str) -> Option<String>,
    now: i64,
    gh: &mut dyn FnMut(&[String]) -> GhOutput,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let arg = args.get(1).map(String::as_str);
    match (args.first().map(String::as_str), arg) {
        (Some("releases"), Some(readme)) => releases::run(Path::new(readme), gh, err),
        (Some("activity"), Some(readme)) => activity::run(Path::new(readme), gh, now, err),
        (Some("check"), root) => check::run(Path::new(root.unwrap_or(".")), out, err),
        (Some("changelog-line"), _) => changelog::run(Path::new("."), env, out, err),
        _ => {
            writeln!(err, "{USAGE}").ok();
            1
        }
    }
}

/// The lines of a file as awk reads them: split on newlines, with no empty
/// record after a final newline.
pub fn lines(text: &[u8]) -> Vec<&[u8]> {
    let mut v: Vec<&[u8]> = text.split(|&b| b == b'\n').collect();
    if text.is_empty() || text.ends_with(b"\n") {
        v.pop();
    }
    v
}

/// A line without one trailing carriage return.
pub fn strip_cr(line: &[u8]) -> &[u8] {
    line.strip_suffix(b"\r").unwrap_or(line)
}

/// Exactly one start marker line, then exactly one end marker line. With
/// `strict`, no other line may mention a release marker.
pub fn markers_ok(text: &[u8], start: &str, end: &str, strict: bool) -> bool {
    let (mut ns, mut ne, mut bad) = (0, 0, false);
    for line in lines(text).into_iter().map(strip_cr) {
        if line == start.as_bytes() {
            ns += 1;
            bad |= ne > 0;
        } else if line == end.as_bytes() {
            ne += 1;
        } else if strict && (contains(line, b"releases:start") || contains(line, b"releases:end")) {
            bad = true;
        }
    }
    ns == 1 && ne == 1 && !bad
}

pub fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// The lines between the markers, carriage returns removed.
pub(crate) fn section(text: &[u8], start: &str, end: &str) -> Vec<Vec<u8>> {
    let mut inside = false;
    let mut got = Vec::new();
    for line in lines(text).into_iter().map(strip_cr) {
        if line == end.as_bytes() {
            break;
        }
        if inside {
            got.push(line.to_vec());
        }
        inside |= line == start.as_bytes();
    }
    got
}

/// The README with `list` between the markers, each line ending as the start
/// marker's does, or `None` when the section already holds `list`.
pub fn replace_section(text: &[u8], start: &str, end: &str, list: &[String]) -> Option<Vec<u8>> {
    let old = section(text, start, end);
    if old
        .iter()
        .map(Vec::as_slice)
        .eq(list.iter().map(String::as_bytes))
    {
        return None;
    }
    let mut new = Vec::with_capacity(text.len());
    let mut skip = false;
    for line in lines(text) {
        let marker = strip_cr(line);
        if marker == start.as_bytes() {
            let cr = &line[start.len()..];
            new.extend_from_slice(line);
            new.push(b'\n');
            for row in list {
                new.extend_from_slice(row.as_bytes());
                new.extend_from_slice(cr);
                new.push(b'\n');
            }
            skip = true;
            continue;
        }
        if marker == end.as_bytes() {
            skip = false;
        }
        if !skip {
            new.extend_from_slice(line);
            new.push(b'\n');
        }
    }
    Some(new)
}

/// Builds a section's rows from the listed repositories, or gives the exit status.
pub type BuildList<'a> = dyn FnMut(&[String], &mut dyn Write) -> Result<Vec<String>, u8> + 'a;

/// Checks the markers, lists the README's active repositories and rewrites the
/// section with the rows `build` returns. Shared by `releases` and `activity`.
pub fn update_section(
    readme: &Path,
    start: &str,
    end: &str,
    err: &mut dyn Write,
    build: &mut BuildList,
) -> u8 {
    let shown = readme.display();
    let Ok(text) = fs::read(readme) else {
        writeln!(err, "::error::Could not read {shown}.").ok();
        return 2;
    };
    if !markers_ok(&text, start, end, false) {
        writeln!(
            err,
            "::error::{shown} needs one '{start}' line followed by one '{end}' line."
        )
        .ok();
        return 2;
    }
    let (repos, _) = bullet_repos(&text);
    if repos.is_empty() {
        writeln!(err, "::error::{shown} lists no yungSNAT repository.").ok();
        return 2;
    }
    let list = match build(&repos, err) {
        Ok(list) => list,
        Err(code) => return code,
    };
    if let Some(new) = replace_section(&text, start, end, &list)
        && let Err(e) = replace_readme(readme, &text, &new)
    {
        writeln!(err, "::error::Could not write {shown}: {e}").ok();
        return 1;
    }
    0
}

fn replace_readme(path: &Path, original: &[u8], new: &[u8]) -> io::Result<()> {
    let metadata = path.symlink_metadata()?;
    if !metadata.is_file() || metadata.permissions().readonly() {
        return Err(io::Error::other("expected a writable regular file"));
    }
    // One sibling per destination serialises the content check and replacement.
    let mut pending = path.as_os_str().to_owned();
    pending.push(".profile.tmp");
    let mut file = fs::File::create_new(&pending)?;
    let result = (|| {
        file.set_permissions(metadata.permissions())?;
        file.write_all(new)?;
        file.sync_all()?;
        drop(file);
        if fs::read(path)? != original {
            return Err(io::Error::other("file changed during refresh"));
        }
        fs::rename(&pending, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(pending);
    }
    result
}

fn is_name_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-')
}

/// The name in a line that starts '- [Name](https://github.com/yungSNAT/Name)',
/// with an optional '.git' on the URL; never the profile itself.
fn bullet_repo(line: &[u8]) -> Option<String> {
    let rest = line.strip_prefix(b"- [")?;
    let label_len = rest.iter().take_while(|&&b| is_name_byte(b)).count();
    let url = rest[label_len..].strip_prefix(b"](https://github.com/yungSNAT/")?;
    let url_len = url.iter().take_while(|&&b| is_name_byte(b)).count();
    if label_len == 0 || url_len == 0 || url.get(url_len) != Some(&b')') {
        return None;
    }
    let label = &rest[..label_len];
    let url = &url[..url_len];
    let url = url.strip_suffix(b".git").unwrap_or(url);
    (label == url && label != b"yungSNAT").then(|| String::from_utf8_lossy(label).into_owned())
}

/// Removes up to 3 leading spaces.
fn unindent(line: &[u8]) -> &[u8] {
    let n = line.iter().take(3).take_while(|&&b| b == b' ').count();
    &line[n..]
}

fn run_of(s: &[u8], ch: u8) -> usize {
    s.iter().take_while(|&&b| b == ch).count()
}

/// The repositories a Markdown file lists as bullets, outside fenced code:
/// (active, archived only). A row mentioning '(archived)' marks a repository
/// archived unless another row lists it without that mark.
pub fn bullet_repos(text: &[u8]) -> (Vec<String>, Vec<String>) {
    let (mut active, mut archived) = (Vec::<String>::new(), Vec::<String>::new());
    let mut fence: Option<(u8, usize)> = None;
    for line in lines(text).into_iter().map(strip_cr) {
        let s = unindent(line);
        if let Some((ch, len)) = fence {
            let n = run_of(s, ch);
            if n >= 3 && n >= len && s[n..].iter().all(|&b| b == b' ' || b == b'\t') {
                fence = None;
            }
            continue;
        }
        let ticks = run_of(s, b'`');
        let tildes = run_of(s, b'~');
        if ticks >= 3 && !s[ticks..].contains(&b'`') {
            fence = Some((b'`', ticks));
            continue;
        }
        if tildes >= 3 {
            fence = Some((b'~', tildes));
            continue;
        }
        let Some(repo) = bullet_repo(line) else {
            continue;
        };
        let list = if contains(&line.to_ascii_lowercase(), b"(archived)") {
            &mut archived
        } else {
            &mut active
        };
        if !list.contains(&repo) {
            list.push(repo);
        }
    }
    archived.retain(|r| !active.contains(r));
    (active, archived)
}

/// Seconds since 1970 for 'YYYY-MM-DDTHH:MM:SSZ', the only form GitHub sends.
pub fn parse_timestamp(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    let shape = b.len() == 20
        && b[4] == b'-'
        && b[7] == b'-'
        && b[10] == b'T'
        && b[13] == b':'
        && b[16] == b':'
        && b[19] == b'Z';
    let num = |r: std::ops::Range<usize>| {
        s.get(r)
            .filter(|t| t.bytes().all(|c| c.is_ascii_digit()))
            .and_then(|t| t.parse::<i64>().ok())
    };
    let (y, m, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (hh, mm, ss) = (num(11..13)?, num(14..16)?, num(17..19)?);
    let valid =
        shape && (1..=12).contains(&m) && (1..=31).contains(&d) && hh < 24 && mm < 60 && ss <= 60;
    valid.then(|| days_from_civil(y, m, d) * 86400 + hh * 3600 + mm * 60 + ss)
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// (year, month, day) in UTC.
pub fn civil(secs: i64) -> (i64, i64, i64) {
    let z = secs.div_euclid(86400) + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// 'd Mon yyyy' in UTC, as '5 Dec 2026'.
pub fn day_month_year(secs: i64) -> String {
    let (y, m, d) = civil(secs);
    format!("{d} {} {y}", MONTHS[(m - 1) as usize])
}
