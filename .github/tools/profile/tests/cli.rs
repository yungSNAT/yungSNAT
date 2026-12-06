//! The binary itself: subcommands, usage and the real gh lookup.

mod common;

use std::process::Command;

use common::Temp;

fn profile(
    args: &[&str],
    dir: &std::path::Path,
    path: Option<&std::ffi::OsStr>,
) -> (i32, String, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_profile"));
    cmd.args(args).current_dir(dir);
    if let Some(path) = path {
        cmd.env("PATH", path);
    }
    let out = cmd.output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn usage() {
    let t = Temp::new();
    for args in [&[][..], &["releases"], &["activity"], &["other"]] {
        let (code, _, err) = profile(args, &t.0, None);
        assert_eq!(code, 1, "{args:?}");
        assert!(
            err.starts_with("usage: profile releases README.md"),
            "{err}"
        );
    }
}

#[test]
fn check_defaults_to_the_current_directory() {
    let t = Temp::new();
    let (code, _, err) = profile(&["check"], &t.0, None);
    assert_eq!((code, err.as_str()), (2, "::error::Missing ./README.md.\n"));
    t.write(
        "README.md",
        "<!-- releases:start -->\n<!-- releases:end -->\n- [A](https://github.com/yungSNAT/A)\n",
    );
    t.write("llms.txt", "- [A](https://github.com/yungSNAT/A)\n");
    let (code, out, _) = profile(&["check", "."], &t.0, None);
    assert_eq!((code, out.as_str()), (0, "Profile checks passed.\n"));
}

#[test]
fn changelog_line_reads_its_environment() {
    let t = Temp::new();
    let (code, _, err) = profile(&["changelog-line"], &t.0, None);
    assert_eq!((code, err.as_str()), (127, "BASE: BASE is required\n"));

    // No git to run: the status of a command that cannot start.
    let out = Command::new(env!("CARGO_BIN_EXE_profile"))
        .arg("changelog-line")
        .current_dir(&t.0)
        .env("PATH", t.path("no-tools"))
        .envs([
            ("BASE", "a"),
            ("HEAD", "b"),
            ("SHIPPED", "^src/"),
            ("HEADING", "## x"),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(127));
}

#[cfg(unix)]
#[test]
fn the_gh_on_path_answers() {
    use std::os::unix::fs::PermissionsExt;
    let t = Temp::new();
    t.write("README.md", "- [A](https://github.com/yungSNAT/A)\n<!-- releases:start -->\n<!-- releases:end -->\n<!-- activity:start -->\n<!-- activity:end -->\n");
    t.write(
        "bin/gh",
        "#!/bin/sh\ncase \"$2\" in\n  repos/*) echo '{\"published_at\":\"2026-11-14T02:43:49Z\",\"tag_name\":\"v1\",\"html_url\":\"https://github.com/yungSNAT/A/releases/tag/v1\"}' ;;\n  *) echo 'gh: Bad credentials (HTTP 401)' >&2; exit 1 ;;\nesac\n",
    );
    std::fs::set_permissions(t.path("bin/gh"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = t.path("bin");
    let (code, _, err) = profile(&["releases", "README.md"], &t.0, Some(path.as_os_str()));
    assert_eq!(code, 0, "{err}");
    assert!(
        t.read("README.md")
            .contains("- 14 Nov 2026: [A v1](https://github.com/yungSNAT/A/releases/tag/v1)\n")
    );

    let (code, _, err) = profile(&["activity", "README.md"], &t.0, Some(path.as_os_str()));
    assert_eq!(code, 1, "{err}");
    assert!(
        err.contains("gh: Bad credentials (HTTP 401)\n::warning::"),
        "{err}"
    );

    // No gh at all: a permanent failure.
    let empty = t.path("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let (code, _, err) = profile(&["activity", "README.md"], &t.0, Some(empty.as_os_str()));
    assert_eq!(code, 1, "{err}");
    assert!(err.starts_with("gh: "), "{err}");
}
