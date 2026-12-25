//! Rewrites the list between the activity markers in a README: the 8 most
//! recently merged pull requests that the account opened in the active
//! repositories the README lists as '- [Name](https://github.com/yungSNAT/Name)',
//! newest first, each as 'date: [Repo #n](link): title'.
//! Public repositories only; a title is cut at 72 characters and made inert
//! Markdown. If the search fails, the README is left as it is: a transient
//! failure of the last search (server error, rate limit, network, or results
//! that cannot prove the list, partial results included) logs a notice and
//! exits 0; any other failure, including an empty answer or nothing to list,
//! warns and exits 1, as `releases` does for a failed API call.

use std::io::Write;
use std::path::Path;

use crate::json::Value;
use crate::{GhOutput, day_month_year, parse_timestamp, update_section};

pub const START: &str = "<!-- activity:start -->";
pub const END: &str = "<!-- activity:end -->";
pub const QUERY: &str = "is:pr is:merged is:public user:yungSNAT author:yungSNAT";
const TRANSIENT: [&str; 5] = [
    "rate limit",
    "error connecting",
    "timeout",
    "could not be confirmed",
    "HTTP 429",
];

pub fn run(
    readme: &Path,
    gh: &mut dyn FnMut(&[String]) -> GhOutput,
    now: i64,
    err: &mut dyn Write,
) -> u8 {
    update_section(readme, START, END, err, &mut |repos, err| {
        // Merges since yesterday first, so older pull requests updated since
        // cannot crowd them out; all merges when fewer than 8 are that recent.
        let (y, m, d) = crate::civil(now - 86400);
        let since = format!("{y:04}-{m:02}-{d:02}");
        let mut last = search(gh, repos, &since);
        if last.is_err() {
            last = search(gh, repos, "");
        }
        last.map_err(|message| {
            err.write_all(message.as_bytes()).ok();
            if is_transient(&message) {
                writeln!(err, "::notice::Could not list recent merged pull requests; the section is unchanged.").ok();
                return 0;
            }
            writeln!(err, "::warning::Could not list recent merged pull requests; the section is unchanged.").ok();
            1
        })
    })
}

/// 'HTTP 5xx', 'HTTP 429', a rate limit, a network failure or results that
/// cannot prove the list.
fn is_transient(message: &str) -> bool {
    TRANSIENT.iter().any(|t| message.contains(t))
        || message.match_indices("HTTP 5").any(|(i, _)| {
            message
                .as_bytes()
                .get(i + 6..i + 8)
                .is_some_and(|d| d.iter().all(u8::is_ascii_digit))
        })
}

/// One search and its rows; on failure, what the search printed.
fn search(
    gh: &mut dyn FnMut(&[String]) -> GhOutput,
    repos: &[String],
    since: &str,
) -> Result<Vec<String>, String> {
    let q = if since.is_empty() {
        QUERY.to_string()
    } else {
        format!("{QUERY} merged:>={since}")
    };
    let args = [
        "api",
        "-X",
        "GET",
        "search/issues",
        "-f",
        &format!("q={q}"),
        "-f",
        "sort=updated",
        "-f",
        "order=desc",
        "-f",
        "per_page=100",
    ];
    let answer = gh(&args.map(String::from));
    let printed = String::from_utf8_lossy(&answer.stderr).into_owned();
    if !answer.ok {
        return Err(printed);
    }
    rows(&answer.stdout, repos, since).map_err(|e| format!("{printed}{e}\n"))
}

struct Row {
    merged: i64,
    repo: String,
    n: i64,
    title: String,
}

/// The rows the answer proves. The query already limits results to public
/// repositories and to the account's own merged pull requests; this repeats
/// those limits and keeps only the listed repositories, so a private or
/// unlisted repository or a bot's pull request cannot appear even if the
/// query's meaning changes. Search sorts by update time, not merge time, so
/// the 100 results can miss a merge updated before the least recently updated
/// result: rows are written only when the search finished and either
/// returned every match or the 8th row merged after that result was updated.
fn rows(answer: &[u8], repos: &[String], since: &str) -> Result<Vec<String>, String> {
    let v = crate::json::parse(answer)?;
    let items: &[Value] = match v.get("items") {
        Value::Arr(items) => items,
        Value::Null => &[],
        _ => return Err("items is not a list".into()),
    };
    let total = match v.get("total_count") {
        Value::Num(n) => *n,
        Value::Str(s) => s
            .parse::<f64>()
            .map_err(|_| format!("total_count {s:?} is not a number"))?,
        _ => return Err("no total_count".into()),
    };
    let complete = total <= items.len() as f64;
    match v.get("incomplete_results") {
        Value::Bool(false) => {}
        Value::Bool(true) => {
            return Err("partial search results: the list could not be confirmed".into());
        }
        _ => return Err("incomplete_results is not a boolean".into()),
    }
    if !matches!(v.get("items"), Value::Arr(_)) {
        return Err("no items".into());
    }
    let mut floor = i64::MAX;
    for item in items {
        floor = floor.min(timestamp(item.get("updated_at"))?);
    }
    let mut found = Vec::new();
    for item in items {
        let merged_at = item.get("pull_request").get("merged_at");
        if merged_at == &Value::Null || item.get("user").get("login").as_str() != Some("yungSNAT") {
            continue;
        }
        let Some(url) = item.get("repository_url").as_str() else {
            continue;
        };
        let repo = url
            .strip_prefix("https://api.github.com/repos/yungSNAT/")
            .unwrap_or(url);
        if !repos.iter().any(|r| r == repo) {
            continue;
        }
        let n = match item.get("number") {
            Value::Num(n) if n.fract() == 0.0 => *n as i64,
            _ => return Err("number is not a whole number".into()),
        };
        let title = item.get("title").as_str().ok_or("title is not a string")?;
        found.push(Row {
            merged: timestamp(merged_at)?,
            repo: repo.to_string(),
            n,
            title: escape(&short(&clean(title))),
        });
    }
    found.sort_by(|a, b| (b.merged, &b.repo, b.n).cmp(&(a.merged, &a.repo, a.n)));
    found.truncate(8);
    let proven = found.len() == 8 && (complete || found[7].merged > floor);
    if proven || (complete && !found.is_empty() && since.is_empty()) {
        return Ok(found
            .iter()
            .map(|r| {
                format!(
                    "- {}: [{} #{}](https://github.com/yungSNAT/{}/pull/{}): {}",
                    day_month_year(r.merged),
                    escape(&r.repo),
                    r.n,
                    r.repo,
                    r.n,
                    r.title
                )
            })
            .collect());
    }
    Err(if !since.is_empty() {
        format!("fewer than 8 listed merges since {since}")
    } else if found.is_empty() {
        "no merged pull request of a listed repository".into()
    } else {
        "the newest merges could not be confirmed: recently updated pull requests fill the results"
            .into()
    })
}

fn timestamp(v: &Value) -> Result<i64, String> {
    let s = v.as_str().unwrap_or_default();
    parse_timestamp(s)
        .ok_or_else(|| format!("date \"{s}\" does not match format \"%Y-%m-%dT%H:%M:%SZ\""))
}

/// Controls, format characters and line or paragraph separators become
/// spaces; runs of spaces collapse; the ends are trimmed.
pub fn clean(title: &str) -> String {
    let spaced: String = title
        .chars()
        .map(|c| {
            if c.is_control() || is_format(c) || c == '\u{2028}' || c == '\u{2029}' {
                ' '
            } else {
                c
            }
        })
        .collect();
    spaced
        .split(' ')
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Unicode general category Cf (format), Unicode 17.
fn is_format(c: char) -> bool {
    matches!(c as u32,
        0xAD | 0x600..=0x605 | 0x61C | 0x6DD | 0x70F | 0x890..=0x891 | 0x8E2 | 0x180E | 0x200B..=0x200F
        | 0x202A..=0x202E | 0x2060..=0x2064 | 0x2066..=0x206F | 0xFEFF | 0xFFF9..=0xFFFB | 0x110BD | 0x110CD
        | 0x13430..=0x1343F | 0x1BCA0..=0x1BCA3 | 0x1D173..=0x1D17A | 0xE0001 | 0xE0020..=0xE007F)
}

/// A title over 72 characters is cut to 73, back to the last whitespace,
/// and ends with an ellipsis.
pub fn short(title: &str) -> String {
    if title.chars().count() <= 72 {
        return title.to_string();
    }
    let cut: String = title.chars().take(73).collect();
    let end = cut.trim_end_matches(|c: char| !c.is_whitespace());
    let kept = if end.is_empty() {
        cut.as_str()
    } else {
        end.trim_end()
    };
    format!("{kept}…")
}

/// Inert Markdown: Markdown and HTML characters are escaped, and a span
/// breaks every autolink ('://', 'www.'), mention, email and maths sign.
pub fn escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if "[]\\`*_~<>&()\"'|:".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    let out = out.replace("\\://", "<span>:</span>//");
    let mut spanned = String::new();
    let mut rest = out.as_str();
    while let Some(i) = rest.to_ascii_lowercase().find("www.") {
        spanned.push_str(&rest[..i + 3]);
        spanned.push_str("<span>.</span>");
        rest = &rest[i + 4..];
    }
    spanned.push_str(rest);
    spanned
        .replace('$', "<span>$</span>")
        .replace('@', "<span>@</span>")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transient_errors() {
        for e in [
            "gh: Server Error (HTTP 500)",
            "HTTP 503",
            "Too Many Requests (HTTP 429)",
            "API rate limit exceeded",
            "error connecting to x",
            "TLS handshake timeout",
            "the list could not be confirmed",
        ] {
            assert!(is_transient(e), "{e}");
        }
        for e in [
            "gh: Bad credentials (HTTP 401)",
            "HTTP 5x0",
            "HTTP 5",
            "Validation Failed (HTTP 422)",
        ] {
            assert!(!is_transient(e), "{e}");
        }
    }

    #[test]
    fn short_titles() {
        let s = "x".repeat(70) + " " + &"y".repeat(5);
        assert_eq!(short(&s), "x".repeat(70) + "…");
        let s = "x".repeat(72) + " y";
        assert_eq!(short(&s), "x".repeat(72) + "…");
    }

    #[test]
    fn answers_that_prove_nothing() {
        let repos = ["Alpha".to_string()];
        let item = r#"{"number":1,"title":"t","user":{"login":"yungSNAT"},"updated_at":"2026-12-05T00:00:00Z","repository_url":"https://api.github.com/repos/yungSNAT/Alpha","pull_request":{"merged_at":"2026-12-05T00:00:00Z"}}"#;
        let cases = [
            (
                r#"{"total_count":1,"incomplete_results":false,"items":{}}"#.to_string(),
                "items is not a list",
            ),
            (
                r#"{"total_count":0,"incomplete_results":false}"#.to_string(),
                "no items",
            ),
            (
                r#"{"total_count":1,"incomplete_results":true,"items":[]}"#.to_string(),
                "partial search results: the list could not be confirmed",
            ),
            (
                r#"{"total_count":0,"items":[]}"#.to_string(),
                "incomplete_results is not a boolean",
            ),
            (
                r#"{"total_count":0,"incomplete_results":"false","items":[]}"#.to_string(),
                "incomplete_results is not a boolean",
            ),
            (
                r#"{"total_count":"1","incomplete_results":false,"items":[{"number":1,"title":"t","user":{"login":"yungSNAT"},"updated_at":"2026-12-05T00:00:00Z","pull_request":{"merged_at":"2026-12-05T00:00:00Z"}}]}"#
                    .to_string(),
                "no merged pull request of a listed repository",
            ),
            (
                format!(
                    r#"{{"total_count":1,"incomplete_results":false,"items":[{}]}}"#,
                    item.replace(r#""number":1"#, r#""number":1.5"#)
                ),
                "number is not a whole number",
            ),
            (
                format!(
                    r#"{{"total_count":1,"incomplete_results":false,"items":[{}]}}"#,
                    item.replace(r#""title":"t""#, r#""title":null"#)
                ),
                "title is not a string",
            ),
        ];
        for (answer, want) in cases {
            assert_eq!(
                rows(answer.as_bytes(), &repos, "").err().as_deref(),
                Some(want)
            );
        }
    }
}
