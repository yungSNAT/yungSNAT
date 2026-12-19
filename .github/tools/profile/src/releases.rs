//! Rewrites the list between the release markers in a README: the latest
//! published release of each active repository the README lists as
//! '- [Name](https://github.com/yungSNAT/Name)', newest first.
//! Rows marked '(archived)' are skipped without querying the API; a repository
//! that also has an unmarked row is still listed.
//! A listed repository with no published release is named on stderr and left
//! out. If none has one, or any other API failure occurs, the run stops before
//! the README is written.

use std::io::Write;
use std::path::Path;

use crate::{GhOutput, day_month_year, json, parse_timestamp, update_section};

pub const START: &str = "<!-- releases:start -->";
pub const END: &str = "<!-- releases:end -->";

pub fn run(readme: &Path, gh: &mut dyn FnMut(&[String]) -> GhOutput, err: &mut dyn Write) -> u8 {
    update_section(readme, START, END, err, &mut |repos, err| {
        let mut rows = Vec::new();
        for name in repos {
            rows.push(fetch(name, gh, err)?);
        }
        let mut rows: Vec<String> = rows.into_iter().flatten().collect();
        if rows.is_empty() {
            writeln!(
                err,
                "::error::No listed repository has a published release."
            )
            .ok();
            return Err(1);
        }
        rows.sort_unstable_by(|a, b| b.as_bytes().cmp(a.as_bytes()));
        rows.iter().map(|row| format_row(row, err)).collect()
    })
}

/// jq's @tsv escaping of one field.
fn tsv(v: &json::Value) -> String {
    let text = match v {
        json::Value::Str(s) => s.clone(),
        json::Value::Num(n) => n.to_string(),
        json::Value::Bool(b) => b.to_string(),
        _ => String::new(),
    };
    text.replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

/// 'published TAB tag TAB url TAB name' for the latest release, or `None`
/// when the repository exists but has published none.
fn fetch(
    name: &str,
    gh: &mut dyn FnMut(&[String]) -> GhOutput,
    err: &mut dyn Write,
) -> Result<Option<String>, u8> {
    let path = format!("repos/yungSNAT/{name}");
    let answer = gh(&["api".into(), format!("{path}/releases/latest")]);
    if answer.ok
        && let Ok(r) = json::parse(&answer.stdout)
    {
        let fields = [r.get("published_at"), r.get("tag_name"), r.get("html_url")].map(tsv);
        return Ok(Some(format!(
            "{}\t{}\t{}\t{name}",
            fields[0], fields[1], fields[2]
        )));
    }
    if !answer.ok && crate::contains(&answer.stderr, b"(HTTP 404)") {
        let repo = gh(&["api".into(), path, "--jq".into(), ".id".into()]);
        err.write_all(&repo.stderr).ok();
        if repo.ok {
            writeln!(err, "{name}: no published release").ok();
            return Ok(None);
        }
    }
    err.write_all(&answer.stderr).ok();
    writeln!(err, "::error::Could not read {name}'s latest release.").ok();
    Err(1)
}

fn invalid_tag_path(p: &str) -> bool {
    p.starts_with('/')
        || p.ends_with('/')
        || p.contains("//")
        || p.split('/').any(|seg| seg == "." || seg == "..")
}

fn format_row(row: &str, err: &mut dyn Write) -> Result<String, u8> {
    let f: Vec<&str> = row.split('\t').collect();
    let (published, tag, url, name) = (f[0], f[1], f[2], f[3]);
    if f.iter().any(|x| x.is_empty()) {
        writeln!(
            err,
            "::error::A latest release lacks a date, tag or URL: {published} {tag} {url} {name}"
        )
        .ok();
        return Err(1);
    }
    let prefix = format!("https://github.com/yungSNAT/{name}/releases/tag/");
    let path = &url[..url.find(['?', '#']).unwrap_or(url.len())];
    let tag_path = path.strip_prefix(prefix.as_str()).unwrap_or(path);
    let tag_path = tag_path
        .replace("%2e", ".")
        .replace("%2E", ".")
        .replace("%2f", "/")
        .replace("%2F", "/");
    let odd = |c: char| c.is_ascii_whitespace() || c == '\u{b}' || matches!(c, '<' | '>' | '\\');
    if !path.starts_with(&prefix)
        || tag_path.is_empty()
        || url.contains(odd)
        || invalid_tag_path(&tag_path)
    {
        writeln!(
            err,
            "::error::{name}'s release URL is not a plain link: {url}"
        )
        .ok();
        return Err(1);
    }
    let Some(secs) = parse_timestamp(published) else {
        writeln!(
            err,
            "::error::{name}'s release date does not parse: {published}"
        )
        .ok();
        return Err(1);
    };
    let mut label = String::new();
    for c in format!("{name} {tag}").chars() {
        if "[]\\`*_~<>&".contains(c) {
            label.push('\\');
        }
        label.push(c);
    }
    let suffix = &url[path.len()..];
    let link = format!(
        "{}{}",
        path.replace('&', "%26"),
        suffix.replace('&', "&amp;")
    );
    let link = link.replace('(', "%28").replace(')', "%29");
    Ok(format!("- {}: [{label}]({link})", day_month_year(secs)))
}
