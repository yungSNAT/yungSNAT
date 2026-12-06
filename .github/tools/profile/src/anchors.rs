//! Anchors a fragment can name: HTML ids and names and GitHub heading slugs.

use std::collections::HashSet;

use crate::check::{attr_values, is_blank, ltrim, strip_code, trim, unfenced};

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
