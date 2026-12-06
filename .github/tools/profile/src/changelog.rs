//! Fails when BASE...HEAD changes a path matching SHIPPED (less any matching
//! EXCLUDE) without adding a non-blank line to CHANGELOG.md. The patterns are
//! POSIX extended regular expressions, matched by grep as before.

use std::hash::BuildHasher;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// Runs a command in `dir`, feeding it `input`; its stderr passes through.
/// Gives the exit status (127 if it cannot start) and stdout.
fn pipe(dir: &Path, program: &str, args: &[&str], input: &[u8]) -> Result<(i32, Vec<u8>), u8> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    let mut child = cmd.spawn().map_err(|_| 127u8)?;
    let mut stdin = child.stdin.take().expect("piped stdin");
    std::thread::scope(|s| {
        s.spawn(move || stdin.write_all(input));
        let out = child.wait_with_output().map_err(|_| 127u8)?;
        Ok((out.status.code().unwrap_or(128), out.stdout))
    })
}

/// grep's selected NUL-terminated paths; status 1 (no match) is a clean result,
/// any other failure (a bad pattern is 2) ends the run with that status.
fn grep(dir: &Path, flags: &str, pattern: &str, paths: &[u8]) -> Result<Vec<u8>, u8> {
    match pipe(dir, "grep", &[flags, "--", pattern], paths)? {
        (0 | 1, out) => Ok(out),
        (code, _) => Err(code as u8),
    }
}

/// A command's stdout, or its exit status on failure.
fn output(dir: &Path, program: &str, args: &[&str]) -> Result<Vec<u8>, u8> {
    match pipe(dir, program, args, b"")? {
        (0, out) => Ok(out),
        (code, _) => Err(code as u8),
    }
}

pub fn run(
    dir: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let vars =
        ["BASE", "HEAD", "SHIPPED", "HEADING"].map(|name| (name, env(name).unwrap_or_default()));
    if let Some((name, _)) = vars.iter().find(|(_, v)| v.is_empty()) {
        writeln!(err, "{name}: {name} is required").ok();
        return 127;
    }
    let [base, head, shipped, heading] = vars.map(|(_, v)| v);
    let exclude = env("EXCLUDE").unwrap_or_default();
    // grep reads a newline in a pattern as 2 patterns, and an empty one matches
    // everything, so a YAML block scalar's trailing newline would void the check.
    if shipped.contains('\n') || exclude.contains('\n') {
        writeln!(
            out,
            "::error::The shipped and exclude patterns must be one line each."
        )
        .ok();
        return 2;
    }
    match check(dir, &base, &head, &shipped, &exclude, &heading, out) {
        Ok(code) | Err(code) => code,
    }
}

fn check(
    dir: &Path,
    base: &str,
    head: &str,
    shipped: &str,
    exclude: &str,
    heading: &str,
    out: &mut dyn Write,
) -> Result<u8, u8> {
    // NUL-separated, so no path is split; --no-renames lists a moved file
    // under its old path as well as its new one.
    let range = format!("{base}...{head}");
    let changed = output(
        dir,
        "git",
        &["diff", "-z", "--no-renames", "--name-only", &range],
    )?;
    let mut list = grep(dir, "-azE", shipped, &changed)?;
    if !exclude.is_empty() {
        list = grep(dir, "-azvE", exclude, &list)?;
    }
    if list.is_empty() {
        writeln!(out, "No shipped files changed.").ok();
        return Ok(0);
    }
    // Added lines follow the first hunk header, so the '+++' file header is
    // never counted, even when an added line itself starts with '++'.
    let log = output(
        dir,
        "git",
        &[
            "diff",
            "--unified=0",
            "--no-renames",
            &range,
            "--",
            "CHANGELOG.md",
        ],
    )?;
    let added = log
        .split(|&b| b == b'\n')
        .skip_while(|l| !l.starts_with(b"@@"))
        .any(|l| {
            l.strip_prefix(b"+")
                .is_some_and(|rest| rest.iter().any(|b| !b" \t\n\x0b\x0c\r".contains(b)))
        });
    if added {
        writeln!(out, "CHANGELOG.md has a new line.").ok();
        return Ok(0);
    }
    // File names are untrusted: stop workflow commands whilst printing them.
    let token = stop_token();
    let names: Vec<u8> = list
        .iter()
        .map(|&b| if b == 0 { b'\n' } else { b })
        .collect();
    writeln!(out, "Shipped files changed:\n::stop-commands::{token}").ok();
    out.write_all(&names).ok();
    writeln!(out, "::{token}::").ok();
    writeln!(
        out,
        "::error file=CHANGELOG.md::This pull request changes shipped files but adds no line to CHANGELOG.md. Add one under {heading}, or apply the skip-changelog label if users will not notice the change."
    )
    .ok();
    Ok(1)
}

/// A token no file name can predict: a hash of the time and process id under
/// the standard library's randomly keyed hasher. Needs no OS random device,
/// so the failure message prints on every platform.
fn stop_token() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let hash = std::collections::hash_map::RandomState::new().hash_one((nanos, std::process::id()));
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    #[test]
    fn stop_tokens_are_hex_and_differ() {
        let (a, b) = (super::stop_token(), super::stop_token());
        assert_eq!(a.len(), 16);
        assert!(a.bytes().all(|c| c.is_ascii_hexdigit()), "{a}");
        assert_ne!(a, b);
    }
}
