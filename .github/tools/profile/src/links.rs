//! Link and image targets in Markdown and text files, and the check that each exists.

use crate::anchors::has_anchor;
use std::path::Path;

use crate::check::{
    Report, attr_values, find, first_word, ltrim, strip_code, text, trim, unfenced,
};

pub type Target = (&'static str, usize, Vec<u8>);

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

pub(crate) fn check_links(
    root: &Path,
    canon_root: &Path,
    rel_file: &str,
    file: &[u8],
    report: &mut Report,
) {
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
