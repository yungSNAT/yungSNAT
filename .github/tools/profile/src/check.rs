//! Checks README.md, llms.txt and (when present) FORKS.md in a profile checkout:
//! 1. The release markers in README.md enclose dated release links.
//! 2. Every relative link, self-repo blob/main link, image/srcset path and
//!    internal #fragment anchor target exists.
//! 3. README.md and llms.txt stay in parity in both directions.

use std::collections::HashSet;
use std::io::Write;
use std::path::Path;

use crate::{bullet_repos, lines, markers_ok, releases, strip_cr};

const REPO_URL: &[u8] = b"https://github.com/yungSNAT/";

struct Report<'a> {
    err: &'a mut dyn Write,
    failures: usize,
}

impl Report<'_> {
    fn fail(&mut self, message: &str) {
        writeln!(self.err, "::error::{message}").ok();
        self.failures += 1;
    }
}

fn text(b: &[u8]) -> String {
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

    if report.failures > 0 {
        return 1;
    }
    writeln!(out, "Profile checks passed.").ok();
    0
}

fn is_blank(b: u8) -> bool {
    b == b' ' || b == b'\t'
}

fn trim(s: &[u8]) -> &[u8] {
    let start = s.iter().position(|&b| !is_blank(b)).unwrap_or(s.len());
    let end = s
        .iter()
        .rposition(|&b| !is_blank(b))
        .map_or(start, |e| e + 1);
    &s[start..end]
}

fn ltrim(s: &[u8]) -> &[u8] {
    &s[s.iter().position(|&b| !is_blank(b)).unwrap_or(s.len())..]
}

/// Up to the first space or tab.
fn first_word(s: &[u8]) -> &[u8] {
    &s[..s.iter().position(|&b| is_blank(b)).unwrap_or(s.len())]
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

/// A line that opens or closes a fenced block for the link and anchor scans.
fn is_fence(line: &[u8]) -> bool {
    let s = ltrim(line);
    s.starts_with(b"```") || s.starts_with(b"~~~")
}

/// The line without `code spans`.
fn strip_code(line: &[u8]) -> Vec<u8> {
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
fn unfenced(file: &[u8]) -> Vec<(usize, &[u8])> {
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
fn attr_start(s: &[u8], attr: &[u8]) -> Option<(usize, u8)> {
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
fn attr_values(line: &[u8], attr: &[u8]) -> Vec<Vec<u8>> {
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

type Target = (&'static str, usize, Vec<u8>);

fn emit(found: &mut Vec<Target>, kind: &'static str, lineno: usize, raw: &[u8]) {
    found.push((kind, lineno, trim(raw).to_vec()));
}

/// The candidates of a srcset, each up to its descriptor; a trailing comma
/// or an empty set adds an empty candidate. A data URI keeps its commas.
fn scan_srcset(val: &[u8], lineno: usize, found: &mut Vec<Target>) {
    let mut s = trim(val);
    if s.is_empty() {
        emit(found, "image", lineno, b"");
        return;
    }
    while !s.is_empty() {
        s = ltrim(s);
        if s.to_ascii_lowercase().starts_with(b"data:") {
            let item = first_word(s);
            s = &s[item.len()..];
            if item.ends_with(b",") {
                let end = item.iter().rposition(|&b| b != b',').map_or(0, |e| e + 1);
                emit(found, "image", lineno, &item[..end]);
                if trim(s).is_empty() {
                    emit(found, "image", lineno, b"");
                    return;
                }
                continue;
            }
            emit(found, "image", lineno, item);
            let Some(c) = s.iter().position(|&b| b == b',') else {
                return;
            };
            s = &s[c + 1..];
            if trim(s).is_empty() {
                emit(found, "image", lineno, b"");
                return;
            }
            continue;
        }
        let item = match s.iter().position(|&b| b == b',') {
            None => std::mem::take(&mut s),
            Some(c) => {
                let item = &s[..c];
                s = &s[c + 1..];
                if trim(s).is_empty() {
                    emit(found, "image", lineno, first_word(item));
                    emit(found, "image", lineno, b"");
                    return;
                }
                item
            }
        };
        emit(found, "image", lineno, first_word(item));
    }
}

/// A reference definition '[label]: target'; true when the line is one.
fn scan_ref_def(line: &[u8], lineno: usize, found: &mut Vec<Target>) -> bool {
    let indent = line.iter().take(3).take_while(|&&b| b == b' ').count();
    let Some(s) = line[indent..].strip_prefix(b"[") else {
        return false;
    };
    let label = s.iter().take_while(|&&b| b != b'[' && b != b']').count();
    let Some(rest) = s[label..].strip_prefix(b"]:").filter(|_| label > 0) else {
        return false;
    };
    let rest = ltrim(rest);
    let target = match rest.strip_prefix(b"<") {
        Some(inner) => inner
            .iter()
            .position(|&b| b == b'>')
            .map_or(&b""[..], |i| &inner[..i]),
        None => first_word(rest),
    };
    emit(found, "link", lineno, target);
    true
}

/// Markdown '](target)' links and '![alt](target)' images.
fn scan_md(line: &[u8], lineno: usize, found: &mut Vec<Target>) {
    let mut rest = line;
    while let Some(p) = find(rest, b"](") {
        let prev = &rest[..p];
        let last_bracket = prev.iter().rposition(|&b| b == b'[' || b == b']');
        let image = last_bracket.is_some_and(|j| prev[j] == b'[' && j > 0 && prev[j - 1] == b'!');
        let kind = if image { "image" } else { "link" };
        rest = ltrim(&rest[p + 2..]);
        if let Some(inner) = rest.strip_prefix(b"<") {
            let Some(i) = inner.iter().position(|&b| b == b'>') else {
                break;
            };
            emit(found, kind, lineno, &inner[..i]);
            rest = &inner[i + 1..];
            continue;
        }
        let mut depth = 0usize;
        let mut end = rest.len();
        for (i, &ch) in rest.iter().enumerate() {
            let stop = match ch {
                b'(' => {
                    depth += 1;
                    false
                }
                b')' if depth == 0 => true,
                b')' => {
                    depth -= 1;
                    false
                }
                b' ' | b'\t' => depth == 0,
                _ => false,
            };
            if stop {
                end = i;
                break;
            }
        }
        emit(found, kind, lineno, &rest[..end]);
        rest = rest.get(end + 1..).unwrap_or_default();
    }
}

/// Every link and image target in a Markdown or text file, outside fenced
/// blocks and code spans: (kind, line number, target).
pub fn link_targets(file: &[u8]) -> Vec<Target> {
    let mut found = Vec::new();
    for (lineno, line) in unfenced(file) {
        if scan_ref_def(line, lineno, &mut found) {
            continue;
        }
        let line = strip_code(line);
        for v in attr_values(&line, b"srcset") {
            scan_srcset(&v, lineno, &mut found);
        }
        for v in attr_values(&line, b"src") {
            emit(&mut found, "image", lineno, &v);
        }
        for v in attr_values(&line, b"href") {
            emit(&mut found, "link", lineno, &v);
        }
        scan_md(&line, lineno, &mut found);
    }
    found
}

fn is_md(rel: &str) -> bool {
    let lower = rel.to_ascii_lowercase();
    lower.ends_with(".md") || lower.ends_with(".markdown")
}

fn check_links(root: &Path, canon_root: &Path, rel_file: &str, file: &[u8], report: &mut Report) {
    for (kind, lineno, raw) in link_targets(file) {
        let target = text(&raw);
        let at = format!("{rel_file}:{lineno}");
        if target.is_empty() {
            report.fail(&format!("{at}: empty {kind} target."));
            continue;
        }
        let target = target
            .strip_prefix("https://github.com/yungSNAT/yungSNAT/blob/main/")
            .unwrap_or(&target);
        if let Some(frag) = target.strip_prefix('#') {
            if kind == "image" {
                continue;
            }
            if frag.is_empty() {
                report.fail(&format!("{at}: empty fragment target '{target}'."));
            } else if !has_anchor(file, frag.as_bytes()) {
                report.fail(&format!("{at}: missing anchor '#{frag}' in '{rel_file}'."));
            }
            continue;
        }
        let scheme = target.bytes().position(|b| b == b':').is_some_and(|c| {
            target.as_bytes()[0].is_ascii_alphabetic()
                && target.as_bytes()[1..c]
                    .iter()
                    .all(|&b| b.is_ascii_alphanumeric() || b"+.-".contains(&b))
        });
        if target.starts_with("//") || scheme {
            continue;
        }
        let frag = target.split_once('#').map(|(_, f)| f);
        let rel = &target[..target.find(['#', '?']).unwrap_or(target.len())];
        let rel = rel.strip_prefix('/').unwrap_or(rel);
        if rel.is_empty() {
            report.fail(&format!(
                "{at}: {kind} target resolves to an empty path: {target}"
            ));
            continue;
        }
        if format!("/{rel}/").contains("/../") {
            report.fail(&format!(
                "{at}: {kind} path escapes repository root: {target}"
            ));
            continue;
        }
        let path = root.join(rel);
        if kind == "image" && !path.is_file() {
            report.fail(&format!("{at}: missing image file '{rel}'."));
            continue;
        }
        if kind != "image" && !path.exists() {
            report.fail(&format!("{at}: missing relative link '{rel}'."));
            continue;
        }
        if !std::fs::canonicalize(&path).is_ok_and(|p| p.starts_with(canon_root)) {
            report.fail(&format!(
                "{at}: {kind} path resolves outside repository root: '{rel}'."
            ));
            continue;
        }
        match frag {
            Some(_) if kind == "image" => {}
            Some("") => report.fail(&format!("{at}: empty fragment in '{target}'.")),
            Some(frag) if is_md(rel) && path.is_file() => {
                let other = std::fs::read(&path).unwrap_or_default();
                if !has_anchor(&other, frag.as_bytes()) {
                    report.fail(&format!("{at}: missing anchor '#{frag}' in '{rel}'."));
                }
            }
            _ => {}
        }
    }
}

/// Valid UTF-8 lower-cased (U+0130 becomes 'i' and U+0307); other bytes kept.
fn utf8_lower(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for chunk in s.utf8_chunks() {
        for c in chunk.valid().chars() {
            for l in c.to_lowercase() {
                out.extend_from_slice(l.encode_utf8(&mut [0; 4]).as_bytes());
            }
        }
        out.extend_from_slice(chunk.invalid());
    }
    out
}

/// Characters GitHub drops from heading slugs: Unicode punctuation, symbols,
/// controls and non-ASCII spaces, keeping letters, decimal digits, marks
/// (such as U+FE0F and U+20E3), connector punctuation and ZWNJ/ZWJ.
fn is_stripped(cp: u32) -> bool {
    match cp {
        128..=191 => !matches!(cp, 170 | 181 | 186),
        215 | 247 => true,
        8192..=8303 => !matches!(cp, 8204 | 8205 | 8255 | 8256 | 8276),
        8304..=8334 => !matches!(cp, 8305 | 8319),
        8352..=8399 => true,
        8448..=8449
        | 8451..=8454
        | 8456
        | 8457
        | 8468
        | 8470..=8472
        | 8478..=8483
        | 8485
        | 8487
        | 8489
        | 8494
        | 8506
        | 8507
        | 8512..=8516
        | 8522..=8525
        | 8527 => true,
        8592..=11263 => true,
        11776..=11903 => cp != 11823,
        12288..=12292 | 12296..=12320 | 12336 | 12342 | 12343 | 12349..=12351 => true,
        12800..=13311 => true,
        65040..=65055 => true,
        65072..=65135 => !matches!(cp, 65075 | 65076 | 65101..=65103),
        65281..=65295 | 65306..=65312 | 65339..=65342 | 65344 | 65371..=65381 | 65504..=65519 => {
            true
        }
        126976..=130047 => !(130032..=130041).contains(&cp),
        917536..=917631 => true,
        _ => false,
    }
}

/// Heading text without HTML tags, links and images (their text kept) and
/// code, emphasis and strike marks.
fn strip_inline(s: &[u8]) -> Vec<u8> {
    let mut s = s.to_vec();
    let mut i = 0;
    while i < s.len() {
        let close = s[i..]
            .iter()
            .position(|&b| b == b'>')
            .filter(|&j| s[i] == b'<' && j > 1);
        match close {
            Some(j) => drop(s.drain(i..=i + j)),
            None => i += 1,
        }
    }
    while let Some((start, inner, end)) = (0..s.len()).find_map(|b| md_link(&s, b)) {
        let t = s[inner.clone()].to_vec();
        s.splice(start..end, t);
    }
    s.retain(|b| !b"`*~".contains(b));
    s
}

/// A '[text](target)' or '![text](target)' whose '[' is at `b`: (start,
/// text range, end).
fn md_link(s: &[u8], b: usize) -> Option<(usize, std::ops::Range<usize>, usize)> {
    if s[b] != b'[' {
        return None;
    }
    let close = b + 1 + s[b + 1..].iter().position(|&c| c == b'[' || c == b']')?;
    if s[close] != b']' || s.get(close + 1) != Some(&b'(') {
        return None;
    }
    let paren = close + 2 + s[close + 2..].iter().position(|&c| c == b')')?;
    let start = if b > 0 && s[b - 1] == b'!' { b - 1 } else { b };
    Some((start, b + 1..close, paren + 1))
}

fn slug(heading: &[u8], used: &mut HashSet<Vec<u8>>) -> Option<Vec<u8>> {
    let s = utf8_lower(trim(&strip_inline(heading)));
    let mut out = Vec::new();
    for chunk in s.utf8_chunks() {
        for c in chunk.valid().chars() {
            match c {
                ' ' => out.push(b'-'),
                'a'..='z' | '0'..='9' | '-' | '_' => out.push(c as u8),
                _ if c.is_ascii() || is_stripped(c as u32) => {}
                _ => out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes()),
            }
        }
        out.extend_from_slice(chunk.invalid());
    }
    if out.is_empty() {
        return None;
    }
    let mut cand = out.clone();
    let mut k = 0;
    while used.contains(&cand) {
        k += 1;
        cand = [&out[..], format!("-{k}").as_bytes()].concat();
    }
    used.insert(cand.clone());
    Some(cand)
}

/// The text of an ATX heading line ('# Title #'), if the line is one.
fn heading(line: &[u8]) -> Option<&[u8]> {
    let indent = line.iter().take(3).take_while(|&&b| b == b' ').count();
    let s = &line[indent..];
    let hashes = s.iter().take_while(|&&b| b == b'#').count();
    let after = &s[hashes..];
    if !(1..=6).contains(&hashes) || !after.first().is_some_and(|&b| is_blank(b)) {
        return None;
    }
    let h = ltrim(after);
    let t = &h[..h.iter().rposition(|&b| !is_blank(b)).map_or(0, |e| e + 1)];
    let no_hashes = &t[..t.iter().rposition(|&b| b != b'#').map_or(0, |e| e + 1)];
    if no_hashes.len() < t.len() && no_hashes.last().is_some_and(|&b| is_blank(b)) {
        return Some(
            &no_hashes[..no_hashes
                .iter()
                .rposition(|&b| !is_blank(b))
                .map_or(0, |e| e + 1)],
        );
    }
    Some(h)
}

fn pct_decode(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let digit = |at: usize| s.get(at).and_then(|&c| (c as char).to_digit(16));
        match digit(i + 1)
            .zip(digit(i + 2))
            .map(|(h, l)| (h * 16 + l) as u8)
        {
            Some(v) if s[i] == b'%' && v > 0 => {
                out.push(v);
                i += 3;
            }
            _ => {
                out.push(s[i]);
                i += 1;
            }
        }
    }
    out
}

/// Whether a file has the anchor: an HTML id or name (exact case) or a
/// heading slug (any case, percent-encoded or not), as GitHub matches them.
pub fn has_anchor(file: &[u8], want: &[u8]) -> bool {
    let (mut anchors, mut used, mut ids) = (HashSet::new(), HashSet::new(), HashSet::new());
    for (_, line) in unfenced(file) {
        if let Some(s) = heading(line).and_then(|h| slug(h, &mut used)) {
            anchors.insert(s);
        }
        let code_free = strip_code(line);
        let mut values = attr_values(&code_free, b"id");
        if code_free
            .windows(3)
            .any(|w| w[0] == b'<' && (w[1] | 0x20) == b'a' && is_blank(w[2]))
        {
            values.extend(attr_values(&code_free, b"name"));
        }
        ids.extend(values.into_iter().filter(|v| !v.is_empty()));
    }
    let decoded = pct_decode(want);
    ids.contains(want)
        || ids.contains(&decoded)
        || anchors.contains(&utf8_lower(want))
        || anchors.contains(&utf8_lower(&decoded))
}

/// The label of a dated release row: '\'-escapes allowed, no bare brackets.
fn label_len(s: &[u8]) -> Option<usize> {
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
fn release_tag(line: &[u8]) -> Option<Vec<u8>> {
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
fn has_char_ref(s: &[u8]) -> bool {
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
fn invalid_release_lines(readme: &[u8]) -> Vec<(usize, &[u8])> {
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
fn repo_urls(s: &[u8]) -> Vec<&[u8]> {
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

fn add_name(list: &mut Vec<String>, raw: &[u8]) {
    let raw = raw.strip_suffix(b".git").unwrap_or(raw);
    let name = text(raw);
    if !raw.is_empty() && name != "yungSNAT" && !list.contains(&name) {
        list.push(name);
    }
}

/// README.md and llms.txt list the same repositories: every active
/// repository the README lists or links from a card is in llms.txt, and
/// every repository llms.txt names is in the README.
fn parity(readme: &[u8], llms: &[u8], report: &mut Report) {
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
