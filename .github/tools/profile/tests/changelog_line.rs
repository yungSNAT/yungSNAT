//! `changelog-line` against throwaway Git repositories: one case for each case
//! of the shell suite it replaces.

mod common;

use std::collections::HashMap;
use std::ffi::OsStr;
use std::process::Command;

use common::Temp;

fn git(dir: &std::path::Path, args: &[&OsStr]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn g(dir: &std::path::Path, args: &[&str]) -> String {
    git(dir, &args.iter().map(OsStr::new).collect::<Vec<_>>())
}

/// A repository whose base commit has src/lib.rs, docs/guide.md and a CHANGELOG.md.
struct Repo {
    t: Temp,
    base: String,
}

impl Repo {
    fn new() -> Repo {
        let t = Temp::new();
        let d = &t.0;
        g(d, &["init", "-q"]);
        for (k, v) in [
            ("user.name", "test"),
            ("user.email", "test@example.invalid"),
            ("core.autocrlf", "false"),
            ("commit.gpgsign", "false"),
        ] {
            g(d, &["config", k, v]);
        }
        t.write("src/lib.rs", "fn main() {}\n");
        t.write("docs/guide.md", "guide\n");
        t.write("CHANGELOG.md", "# Changelog\n\n## [Unreleased]\n");
        g(d, &["add", "-A"]);
        g(d, &["commit", "-qm", "base"]);
        let base = g(d, &["rev-parse", "HEAD"]);
        Repo { t, base }
    }

    /// Stages a file at a path the file system may not allow, straight into the index.
    #[cfg(target_os = "linux")]
    fn stage_path(&self, path: &[u8]) {
        use std::os::unix::ffi::OsStrExt;
        let blob = {
            let mut c = Command::new("git")
                .args(["hash-object", "-w", "--stdin"])
                .current_dir(&self.t.0)
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            std::io::Write::write_all(&mut c.stdin.take().unwrap(), b"x\n").unwrap();
            String::from_utf8(c.wait_with_output().unwrap().stdout)
                .unwrap()
                .trim()
                .to_string()
        };
        let info = [b"100644,".as_slice(), blob.as_bytes(), b",", path].concat();
        git(
            &self.t.0,
            &[
                OsStr::new("-c"),
                OsStr::new("core.protectNTFS=false"),
                OsStr::new("update-index"),
                OsStr::new("--add"),
                OsStr::new("--cacheinfo"),
                OsStr::from_bytes(&info),
            ],
        );
    }

    /// Commits the index (and the working tree unless `staged`), runs the
    /// check and compares its exit status.
    fn expect(&self, code: u8, name: &str, staged: bool, vars: &[(&str, &str)]) -> String {
        let d = &self.t.0;
        if !staged {
            g(d, &["add", "-A"]);
        }
        g(d, &["commit", "-qm", "change"]);
        let head = g(d, &["rev-parse", "HEAD"]);
        let mut env: HashMap<&str, String> = [
            ("SHIPPED", "^src/"),
            ("EXCLUDE", "_test\\.rs$"),
            ("HEADING", "## [Unreleased]"),
        ]
        .into_iter()
        .map(|(k, v)| (k, v.to_string()))
        .collect();
        env.insert("BASE", self.base.clone());
        env.insert("HEAD", head);
        for &(k, v) in vars {
            env.insert(k, v.to_string());
        }
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let got = profile::changelog::run(d, &|k| env.get(k).cloned(), &mut out, &mut err);
        let printed = format!(
            "{}{}",
            String::from_utf8_lossy(&out),
            String::from_utf8_lossy(&err)
        );
        assert_eq!(got, code, "{name}: {printed}");
        printed
    }
}

#[test]
fn shipped_paths() {
    let r = Repo::new();
    std::fs::create_dir_all(r.t.path("attic")).unwrap();
    g(&r.t.0, &["mv", "src/lib.rs", "attic/lib.rs"]);
    r.expect(1, "rename out of a shipped folder needs a line", false, &[]);

    let r = Repo::new();
    r.t.write("src/naïve café.rs", "x\n");
    let out = r.expect(1, "non-ASCII shipped path needs a line", false, &[]);
    assert!(
        out.contains("Shipped files changed:\n::stop-commands::")
            && out.contains("\nsrc/naïve café.rs\n::"),
        "{out}"
    );
    assert!(
        out.contains("Add one under ## [Unreleased], or apply the skip-changelog label"),
        "{out}"
    );

    let r = Repo::new();
    r.t.write("src/naïve café.rs", "x\n");
    r.t.append("CHANGELOG.md", "- Add naïve café.\n");
    let out = r.expect(0, "non-ASCII shipped path with a line passes", false, &[]);
    assert_eq!(out, "CHANGELOG.md has a new line.\n");
}

// GNU grep only: macOS grep does not match a path that is not valid UTF-8,
// as it did not for the shell version either.
#[cfg(target_os = "linux")]
#[test]
fn a_path_that_is_not_utf8() {
    let r = Repo::new();
    r.stage_path(b"src/\xff.rs");
    r.expect(
        1,
        "a shipped path that is not valid UTF-8 needs a line",
        true,
        &[],
    );
}

// GNU grep only: macOS grep reports no shipped path for this name, as it did
// for the shell version too.
#[cfg(target_os = "linux")]
#[test]
fn a_newline_in_a_path() {
    let r = Repo::new();
    r.stage_path(b"src/lib_test.rs\nfoo");
    r.expect(
        1,
        "a newline in a shipped name does not split it",
        true,
        &[],
    );
}

#[test]
fn changelog_lines() {
    let cases: [(u8, &str, &str, &str); 3] = [
        (
            1,
            "blank-only changelog edit does not count",
            "\n   \n\t\n",
            "fn main() { }\n",
        ),
        (
            0,
            "an added line starting with ++ counts",
            "++ counts\n",
            "fn main() { }\n",
        ),
        (
            0,
            "shipped change with a line passes",
            "- Fix main.\n",
            "fn main() { }\n",
        ),
    ];
    for (code, name, line, src) in cases {
        let r = Repo::new();
        r.t.write("src/lib.rs", src);
        r.t.append("CHANGELOG.md", line);
        r.expect(code, name, false, &[]);
    }
    let r = Repo::new();
    r.t.write("src/lib.rs", "fn main() { }\n");
    r.expect(1, "shipped change without a line fails", false, &[]);
}

#[test]
fn exempt_and_excluded_paths() {
    let r = Repo::new();
    r.t.append("docs/guide.md", "more\n");
    assert_eq!(
        r.expect(0, "exempt-only change passes", false, &[]),
        "No shipped files changed.\n"
    );

    let r = Repo::new();
    r.t.write("src/lib_test.rs", "#[test] fn t() {}\n");
    r.expect(0, "excluded shipped path passes", false, &[]);

    let r = Repo::new();
    r.t.write("src/lib.rs", "fn main() { }\n");
    r.t.write("src/lib_test.rs", "#[test] fn t() {}\n");
    r.expect(
        1,
        "an excluded path does not clear a shipped one",
        false,
        &[],
    );

    let r = Repo::new();
    r.t.write("src/lib.rs", "fn main() { }\n");
    r.expect(1, "no exclude pattern", false, &[("EXCLUDE", "")]);
}

#[test]
fn bad_input_fails() {
    let r = Repo::new();
    r.t.write("src/lib.rs", "fn main() { }\n");
    r.expect(
        2,
        "a bad pattern fails instead of passing",
        false,
        &[("SHIPPED", "^(src")],
    );

    let r = Repo::new();
    r.t.append("docs/guide.md", "more\n");
    r.expect(
        2,
        "a bad exclude fails even when nothing shipped changed",
        false,
        &[("EXCLUDE", "(_test")],
    );

    let r = Repo::new();
    r.t.write("src/lib.rs", "fn main() { }\n");
    let out = r.expect(
        2,
        "a pattern with a newline fails instead of matching everything",
        false,
        &[("EXCLUDE", "_test\\.rs$\n")],
    );
    assert_eq!(
        out,
        "::error::The shipped and exclude patterns must be one line each.\n"
    );

    let r = Repo::new();
    r.t.write("src/lib.rs", "fn main() { }\n");
    let out = r.expect(127, "an empty heading fails", false, &[("HEADING", "")]);
    assert_eq!(out, "HEADING: HEADING is required\n");
}

#[test]
fn bases() {
    let r = Repo::new();
    let fork = r.base.clone();
    r.t.write("CHANGELOG.md", "# Changelog\n\n");
    g(&r.t.0, &["commit", "-qam", "base drops a changelog line"]);
    let r = Repo {
        base: g(&r.t.0, &["rev-parse", "HEAD"]),
        t: r.t,
    };
    g(&r.t.0, &["checkout", "-q", "-b", "pr", &fork]);
    r.t.write("src/lib.rs", "fn main() { }\n");
    r.expect(
        1,
        "a line the base removed after the fork does not count",
        false,
        &[],
    );

    let mut r = Repo::new();
    r.t.write("src/lib.rs", "fn main() { }\n");
    r.base = "0".repeat(40);
    r.expect(128, "an unknown base fails instead of passing", false, &[]);
}
