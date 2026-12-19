//! Checks README.md, llms.txt and (when present) FORKS.md in a profile checkout:
//! 1. The release markers in README.md enclose dated release links.
//! 2. Every relative link, self-repo blob/main link, image/srcset path and
//!    internal #fragment anchor target exists.
//! 3. README.md and llms.txt stay in parity in both directions.
//! 4. Every release llms.txt links appears in README.md's release list.

use std::io::Write;
use std::path::Path;

pub use crate::anchors::has_anchor;
use crate::links::check_links;
pub use crate::links::link_targets;
use crate::{bullet_repos, lines, markers_ok, releases, section, strip_cr};

const REPO_URL: &[u8] = b"https://github.com/yungSNAT/";

pub(crate) struct Report<'a> {
    pub(crate) err: &'a mut dyn Write,
    pub(crate) failures: usize,
}

impl Report<'_> {
    pub(crate) fn fail(&mut self, message: &str) {
        writeln!(self.err, "::error::{message}").ok();
        self.failures += 1;
    }
}

pub(crate) fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

pub fn run(root: &Path, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let mut files = Vec::new();
    for name in ["README.md", "llms.txt"] {
        match std::fs::read(root.join(name)) {
            Ok(b) => files.push(b),
            Err(_) => {
                writeln!(err, "::error::Missing {}/{name}.", root.display()).ok();
                return 2;
            }
        }
    }
    let (readme, llms) = (&files[0], &files[1]);
    let canon_root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let mut report = Report { err, failures: 0 };

    // 1. Exactly one start marker, then one end marker, and no stray release markers.
    if !markers_ok(readme, releases::START, releases::END, true) {
        report.fail(&format!(
            "README.md needs one '{}' line followed by one '{}' line, with no stray release markers.",
            releases::START,
            releases::END
        ));
    }
    // 1b. Every line between the markers is a dated release link.
    for (lineno, line) in invalid_release_lines(readme) {
        report.fail(&format!(
            "README.md:{lineno}: expected a dated release link: {}",
            text(line)
        ));
    }
    // 2. Every relative link, self-repo blob/main link, image/srcset path and #fragment target exists.
    check_links(root, &canon_root, "README.md", readme, &mut report);
    check_links(root, &canon_root, "llms.txt", llms, &mut report);
    if let Ok(forks) = std::fs::read(root.join("FORKS.md")) {
        check_links(root, &canon_root, "FORKS.md", &forks, &mut report);
    }
    // 3. README.md and llms.txt list matching repositories in both directions.
    parity(readme, llms, &mut report);
    // 4. Every release llms.txt links is the one the README's release list shows.
    let listed: Vec<_> = section(readme, releases::START, releases::END)
        .iter()
        .flat_map(|line| release_urls(line))
        .collect();
    for (lineno, line) in unfenced(llms) {
        for url in release_urls(&strip_code(line)) {
            if !listed.contains(&url) {
                report.fail(&format!(
                    "llms.txt:{lineno}: {} is not in README.md's release list.",
                    text(&url)
                ));
            }
        }
    }

    if report.failures > 0 {
        return 1;
    }
    writeln!(out, "Profile checks passed.").ok();
    0
}

pub(crate) fn is_blank(b: u8) -> bool {
    b == b' ' || b == b'\t'
}

pub(crate) fn trim(s: &[u8]) -> &[u8] {
    let start = s.iter().position(|&b| !is_blank(b)).unwrap_or(s.len());
    let end = s
        .iter()
        .rposition(|&b| !is_blank(b))
        .map_or(start, |e| e + 1);
    &s[start..end]
}

pub(crate) fn ltrim(s: &[u8]) -> &[u8] {
    &s[s.iter().position(|&b| !is_blank(b)).unwrap_or(s.len())..]
}

/// Up to the first space or tab.
pub(crate) fn first_word(s: &[u8]) -> &[u8] {
    &s[..s.iter().position(|&b| is_blank(b)).unwrap_or(s.len())]
}

pub(crate) fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

pub(crate) fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

/// A line that opens or closes a fenced block for the link and anchor scans.
pub(crate) fn is_fence(line: &[u8]) -> bool {
    let s = ltrim(line);
    s.starts_with(b"```") || s.starts_with(b"~~~")
}

/// The line without `code spans`.
pub(crate) fn strip_code(line: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(line.len());
    let mut rest = line;
    while let Some(i) = rest.iter().position(|&b| b == b'`') {
        let Some(j) = rest[i + 1..].iter().position(|&b| b == b'`') else {
            break;
        };
        out.extend_from_slice(&rest[..i]);
        rest = &rest[i + j + 2..];
    }
    out.extend_from_slice(rest);
    out
}

/// The lines outside fenced blocks, numbered from 1, carriage returns removed.
pub(crate) fn unfenced(file: &[u8]) -> Vec<(usize, &[u8])> {
    let mut in_fence = false;
    let mut kept = Vec::new();
    for (i, line) in lines(file).into_iter().map(strip_cr).enumerate() {
        if is_fence(line) {
            in_fence = !in_fence;
        } else if !in_fence {
            kept.push((i + 1, line));
        }
    }
    kept
}

/// Where the value of the first `attr="` or `attr='` (any case, not inside a
/// longer name) starts, with its quote.
pub(crate) fn attr_start(s: &[u8], attr: &[u8]) -> Option<(usize, u8)> {
    let lower = s.to_ascii_lowercase();
    (0..s.len()).find_map(|k| {
        if !lower[k..].starts_with(attr) || (k > 0 && is_word(lower[k - 1])) {
            return None;
        }
        let after = ltrim(&s[k + attr.len()..]).strip_prefix(b"=")?;
        let after = ltrim(after);
        let q = *after.first().filter(|&&q| q == b'"' || q == b'\'')?;
        Some((s.len() - after.len() + 1, q))
    })
}

/// Every quoted value of `attr` in the line.
pub(crate) fn attr_values(line: &[u8], attr: &[u8]) -> Vec<Vec<u8>> {
    let mut values = Vec::new();
    let mut rest = line;
    while let Some((at, q)) = attr_start(rest, attr) {
        rest = &rest[at..];
        let Some(i) = rest.iter().position(|&b| b == q) else {
            break;
        };
        values.push(rest[..i].to_vec());
        rest = &rest[i + 1..];
    }
    values
}

/// The label of a dated release row: '\'-escapes allowed, no bare brackets.
pub(crate) fn label_len(s: &[u8]) -> Option<usize> {
    let mut i = 0;
    while let Some(&b) = s.get(i) {
        match b {
            b'\\' if i + 1 < s.len() => i += 2,
            b'\\' | b'[' => return None,
            b']' => return (i > 0).then_some(i),
            _ => i += 1,
        }
    }
    None
}

/// The tag path of a dated release row '- d Mon yyyy: [label](https://github.com/yungSNAT/<repo>/releases/tag/<tag>)',
/// with character references refused and %2e and %2f decoded.
pub(crate) fn release_tag(line: &[u8]) -> Option<Vec<u8>> {
    let b = line;
    let day = b.iter().skip(2).take_while(|c| c.is_ascii_digit()).count();
    let date_ok = b.starts_with(b"- ")
        && (1..=2).contains(&day)
        && b.get(2 + day) == Some(&b' ')
        && b.get(3 + day).is_some_and(u8::is_ascii_uppercase)
        && b.get(4 + day..6 + day)
            .is_some_and(|m| m.iter().all(u8::is_ascii_lowercase))
        && b.get(6 + day) == Some(&b' ')
        && b.get(7 + day..11 + day)
            .is_some_and(|y| y.iter().all(u8::is_ascii_digit))
        && b.get(11 + day..14 + day) == Some(b": [");
    let rest = b.get(14 + day..).filter(|_| date_ok)?;
    let label = label_len(rest)?;
    let tag = rest[label..].strip_prefix(b"](https://github.com/yungSNAT/")?;
    if tag.starts_with(b"./") || tag.starts_with(b"../") {
        return None;
    }
    let repo = tag
        .iter()
        .take_while(|&&c| c.is_ascii_alphanumeric() || b"_.-".contains(&c))
        .count();
    let tag = tag[repo..]
        .strip_prefix(b"/releases/tag/")
        .filter(|_| repo > 0)?;
    let (body, last) = tag.split_at(tag.len().checked_sub(1)?);
    let mut i = 0;
    while i < body.len() {
        match body[i] {
            b'\\' if body.get(i + 1).is_some_and(u8::is_ascii_punctuation) => i += 2,
            b'(' | b')' | b'\\' | b' ' | b'\t' | b'\x0b' | b'\x0c' | b'\r' => return None,
            _ => i += 1,
        }
    }
    if body.is_empty() || last != b")" || has_char_ref(body) {
        return None;
    }
    let cut = match body.iter().position(|&c| c == b'?' || c == b'#') {
        Some(q) if q > 0 && body[q - 1] == b'\\' => q - 1,
        Some(q) => q,
        None => body.len(),
    };
    let path = text(&body[..cut])
        .replace("%2e", ".")
        .replace("%2E", ".")
        .replace("%2f", "/")
        .replace("%2F", "/");
    Some(path.into_bytes())
}

/// '&name;', '&#digits;' or '&#xhex;' before any '?' or '#'.
pub(crate) fn has_char_ref(s: &[u8]) -> bool {
    let end = s
        .iter()
        .position(|&c| c == b'?' || c == b'#')
        .unwrap_or(s.len());
    (0..end).any(|i| {
        let Some(r) = s[i..].strip_prefix(b"&") else {
            return false;
        };
        let n = if r.first().is_some_and(u8::is_ascii_alphabetic) {
            r.iter().take_while(|c| c.is_ascii_alphanumeric()).count()
        } else if let Some(h) = r
            .strip_prefix(b"#x")
            .or_else(|| r.strip_prefix(b"#X"))
            .filter(|h| h.first().is_some_and(u8::is_ascii_hexdigit))
        {
            2 + h.iter().take_while(|c| c.is_ascii_hexdigit()).count()
        } else if r.get(1).is_some_and(u8::is_ascii_digit) && r[0] == b'#' {
            1 + r[1..].iter().take_while(|c| c.is_ascii_digit()).count()
        } else {
            return false;
        };
        r.get(n) == Some(&b';')
    })
}

/// The lines between the release markers that are not dated release links.
pub(crate) fn invalid_release_lines(readme: &[u8]) -> Vec<(usize, &[u8])> {
    let mut inside = false;
    let mut bad = Vec::new();
    for (i, line) in lines(readme).into_iter().map(strip_cr).enumerate() {
        if line == releases::START.as_bytes() || line == releases::END.as_bytes() {
            inside = line == releases::START.as_bytes();
            continue;
        }
        let valid = |t: &[u8]| {
            let t = text(t);
            !t.is_empty()
                && !t.contains('\\')
                && !t.starts_with('/')
                && !t.ends_with('/')
                && !t.contains("//")
                && !t.split('/').any(|s| s == "." || s == "..")
        };
        if inside && !release_tag(line).is_some_and(|t| valid(&t)) {
            bad.push((i + 1, line));
        }
    }
    bad
}

/// The repository names after each 'https://github.com/yungSNAT/' in `s`.
pub(crate) fn repo_urls(s: &[u8]) -> Vec<&[u8]> {
    let mut names = Vec::new();
    let mut at = 0;
    while let Some(i) = find(&s[at..], REPO_URL) {
        let start = at + i + REPO_URL.len();
        let n = s[start..]
            .iter()
            .take_while(|&&b| is_word(b) || b == b'.')
            .count();
        names.push(&s[start..start + n]);
        at = start + n;
    }
    names
}

/// Each 'https://github.com/yungSNAT/<repo>/releases/tag/<tag>' URL in `s`,
/// without its query, fragment or sentence-ending '.' or ','.
fn release_urls(s: &[u8]) -> Vec<Vec<u8>> {
    let mut urls = Vec::new();
    let mut at = 0;
    while let Some(i) = find(&s[at..], REPO_URL) {
        let start = at + i;
        let n = s[start..]
            .iter()
            .take_while(|&&b| !b.is_ascii_whitespace() && !b"()<>[]\"'?#".contains(&b))
            .count();
        let url = &s[start..start + n];
        let end = url
            .iter()
            .rposition(|&b| b != b'.' && b != b',')
            .map_or(0, |e| e + 1);
        let repo = url[REPO_URL.len()..]
            .iter()
            .take_while(|&&b| is_word(b) || b == b'.')
            .count();
        let rest = url[..end].get(REPO_URL.len() + repo..);
        if repo > 0 && rest.is_some_and(|r| r.starts_with(b"/releases/tag/")) {
            urls.push(url[..end].to_vec());
        }
        at = start + n;
    }
    urls
}

pub(crate) fn add_name(list: &mut Vec<String>, raw: &[u8]) {
    let raw = raw.strip_suffix(b".git").unwrap_or(raw);
    let name = text(raw);
    if !raw.is_empty() && name != "yungSNAT" && !list.contains(&name) {
        list.push(name);
    }
}

/// README.md and llms.txt list the same repositories: every active
/// repository the README lists or links from a card is in llms.txt, and
/// every repository llms.txt names is in the README.
pub(crate) fn parity(readme: &[u8], llms: &[u8], report: &mut Report) {
    let (llms_active, llms_archived) = bullet_repos(llms);
    let (mut active, archived) = bullet_repos(readme);
    let mut refs = Vec::new();
    for (_, line) in unfenced(llms) {
        for name in repo_urls(&strip_code(line)) {
            let end = name.iter().rposition(|&b| b != b'.').map_or(0, |e| e + 1);
            add_name(&mut refs, &name[..end]);
        }
    }
    let mut cards = Vec::new();
    for (_, line) in unfenced(readme) {
        let mut rest = line;
        while let Some((at, _)) = attr_start(rest, b"href") {
            rest = &rest[at..];
            let Some(url) = rest.strip_prefix(REPO_URL) else {
                continue;
            };
            let n = url.iter().take_while(|&&b| is_word(b) || b == b'.').count();
            if n > 0 && matches!(url.get(n), Some(b'"' | b'\'')) {
                add_name(&mut cards, &url[..n]);
                rest = &url[n + 1..];
            }
        }
    }
    for card in cards {
        if !archived.contains(&card) && !active.contains(&card) {
            active.push(card);
        }
    }
    if active.is_empty() {
        report.fail("README.md lists no active yungSNAT repositories.");
        return;
    }
    for repo in &active {
        if !llms_active.contains(repo) && !llms_archived.contains(repo) {
            report.fail(&format!(
                "Active repository '{repo}' in README.md is missing from llms.txt."
            ));
        }
    }
    for repo in refs {
        if !active.contains(&repo) && !archived.contains(&repo) {
            report.fail(&format!(
                "Repository '{repo}' in llms.txt is missing from README.md."
            ));
        }
    }
}
