//! `releases` against a stub gh: one case for each case of the shell suite it replaces.

mod common;

use std::collections::HashMap;

use common::{Temp, tail_from};
use profile::GhOutput;

type TextEdit = fn(&str) -> String;

const NEW_URL: &str = "https://github.com/yungSNAT/New/releases/tag/v1.2.0-1";

/// Answers 'gh api repos/yungSNAT/<name>[/releases/latest]' from fixtures:
/// release JSON, or 404 (no release), 500 (a failure) or absent (no such
/// repository). Records every call.
struct Stub {
    fixtures: HashMap<String, String>,
    calls: Vec<String>,
}

impl Stub {
    fn new() -> Stub {
        let mut s = Stub {
            fixtures: HashMap::new(),
            calls: Vec::new(),
        };
        s.release(
            "Old",
            "2026-11-12T11:56:41Z",
            "v0.1.0",
            "https://github.com/yungSNAT/Old/releases/tag/v0.1.0",
            "[]",
        );
        s.new_release("[]");
        s.set("Unreleased", "404");
        s.set("Archived", "500");
        s
    }

    fn set(&mut self, name: &str, answer: &str) {
        self.fixtures.insert(name.into(), answer.into());
    }

    fn release(&mut self, name: &str, date: &str, tag: &str, url: &str, assets: &str) {
        self.set(name, &format!(r#"{{"published_at":"{date}","tag_name":"{tag}","html_url":"{url}","assets":{assets}}}"#));
    }

    fn new_release(&mut self, assets: &str) {
        self.release("New", "2026-11-14T02:43:49Z", "v1.2.0-1", NEW_URL, assets);
    }

    fn gh(&mut self, args: &[String]) -> GhOutput {
        self.calls.push(args.join(" "));
        let path = args[1].strip_prefix("repos/yungSNAT/").unwrap();
        let name = path.strip_suffix("/releases/latest").unwrap_or(path);
        let mut answer = self
            .fixtures
            .get(name)
            .cloned()
            .unwrap_or_else(|| "missing".into());
        if path == name {
            if answer != "missing" {
                return GhOutput {
                    ok: true,
                    stdout: b"1\n".to_vec(),
                    stderr: Vec::new(),
                };
            }
            answer = "404".into();
        } else if answer == "missing" {
            answer = "404".into();
        }
        let fail = |e: &str| GhOutput {
            ok: false,
            stdout: Vec::new(),
            stderr: format!("gh: {e}\n").into_bytes(),
        };
        match answer.as_str() {
            "404" => fail("Not Found (HTTP 404)"),
            "500" => fail("Server Error (HTTP 500)"),
            _ => GhOutput {
                ok: true,
                stdout: answer.into_bytes(),
                stderr: Vec::new(),
            },
        }
    }
}

fn readme(t: &Temp, after_list: &str) {
    t.write(
        "README.md",
        format!(
            "# Profile\n\n- [Old](https://github.com/yungSNAT/Old): an old tool.\n- [Unreleased](https://github.com/yungSNAT/Unreleased): no release.\n- [New](https://github.com/yungSNAT/New): a newer fork.\n- [Archived](https://github.com/yungSNAT/Archived): kept for history (archived).\n- [Old](https://github.com/yungSNAT/Old) again.\n- [Other](https://github.com/someone/Other): not ours.\n\n## Latest releases\n\nLatest releases.\n<!-- releases:start -->\n- stale line\n{after_list}\n"
        ),
    );
}

const END_AFTER: &str = "<!-- releases:end -->\nAfter.";

fn listed(url: &str, tag: &str) -> String {
    format!(
        "Latest releases.\n<!-- releases:start -->\n- 14 Nov 2026: [New {tag}]({url})\n- 12 Nov 2026: [Old v0.1.0](https://github.com/yungSNAT/Old/releases/tag/v0.1.0)\n<!-- releases:end -->\nAfter."
    )
}

fn want_list() -> String {
    listed(NEW_URL, "v1.2.0-1")
}

/// Runs `releases` and checks its exit status; a failure must leave the
/// README unchanged; with `want`, checks the README from the intro line on.
/// Returns what the run printed.
fn expect(t: &Temp, stub: &mut Stub, code: u8, name: &str, want: Option<&str>) -> String {
    let before = t.read("README.md");
    let mut err = Vec::new();
    let got = profile::releases::run(
        &t.path("README.md"),
        &mut |a: &[String]| stub.gh(a),
        &mut err,
    );
    let printed = String::from_utf8_lossy(&err).into_owned();
    assert_eq!(got, code, "{name}: {printed}");
    let after = t.read("README.md");
    if code != 0 {
        assert_eq!(after, before, "{name}: the README changed");
    }
    if let Some(want) = want {
        assert_eq!(tail_from(&after, "Latest releases."), want, "{name}");
    }
    printed
}

#[test]
fn newest_first_and_stable() {
    let t = Temp::new();
    let mut stub = Stub::new();
    readme(&t, END_AFTER);
    let out = expect(
        &t,
        &mut stub,
        0,
        "newest first, unreleased and duplicate and foreign links left out",
        Some(&want_list()),
    );
    assert!(
        out.contains("Unreleased: no published release"),
        "the unreleased repository is not named"
    );
    assert!(
        !stub.calls.iter().any(|c| c.contains("Archived")),
        "an archived repository was queried"
    );
    expect(
        &t,
        &mut stub,
        0,
        "a second run changes nothing",
        Some(&want_list()),
    );

    stub.new_release(r#"[{"name":"new.zip","download_count":2000}]"#);
    expect(
        &t,
        &mut stub,
        0,
        "a change in asset downloads leaves the release list unchanged",
        Some(&want_list()),
    );
    let counted: String = t
        .read("README.md")
        .lines()
        .map(|l| {
            if l.starts_with("- 1") {
                format!("{l}, 2,000 downloads\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    t.write("README.md", counted);
    expect(
        &t,
        &mut stub,
        0,
        "refresh removes existing counts from release rows",
        Some(&want_list()),
    );
    let updated = format!("{NEW_URL}-updated");
    stub.release("New", "2026-11-14T02:43:49Z", "v1.2.0-1", &updated, "[]");
    expect(
        &t,
        &mut stub,
        0,
        "a changed release link is refreshed",
        Some(&listed(&updated, "v1.2.0-1")),
    );
}

#[test]
fn crlf_markers_keep_their_line_endings() {
    let t = Temp::new();
    let mut stub = Stub::new();
    readme(&t, END_AFTER);
    t.write("README.md", t.read("README.md").replace('\n', "\r\n"));
    expect(&t, &mut stub, 0, "CRLF markers are accepted", None);
    let want = format!("{}\r\n", want_list().replace('\n', "\r\n"));
    let after = t.read("README.md");
    assert_eq!(
        &after[after.find("Latest releases.").unwrap()..],
        want,
        "the CRLF release list was not updated with its original line endings"
    );
}

#[test]
fn api_failures_fail() {
    let t = Temp::new();
    let mut stub = Stub::new();
    stub.set("Unreleased", "500");
    readme(&t, END_AFTER);
    let out = expect(&t, &mut stub, 1, "an API failure fails", None);
    assert!(
        out.contains(
            "gh: Server Error (HTTP 500)\n::error::Could not read Unreleased's latest release."
        ),
        "{out}"
    );
    stub.fixtures.remove("Unreleased");
    expect(
        &t,
        &mut stub,
        1,
        "a listed repository that does not exist fails",
        None,
    );
    stub.set("Unreleased", "not json");
    expect(&t, &mut stub, 1, "an answer that is not JSON fails", None);
}

#[test]
fn listed_repositories() {
    let mut stub = Stub::new();
    let edits: [(&str, TextEdit); 4] = [
        (
            "an archived row does not hide the same repository listed as live",
            |r| {
                r.replace("## Latest releases\n", "- [New](https://github.com/yungSNAT/New): an older copy (archived).\n## Latest releases\n")
            },
        ),
        (
            "an archived row before a live row does not hide the repository",
            |r| {
                r.replace(
                    "- [New]",
                    "- [New](https://github.com/yungSNAT/New): an older copy (archived).\n- [New]",
                )
            },
        ),
        ("a .git suffixed repository bullet is still updated", |r| {
            r.replace(
                "https://github.com/yungSNAT/New)",
                "https://github.com/yungSNAT/New.git)",
            )
        }),
        (
            "a self-referencing yungSNAT bullet is skipped without an API call",
            |r| {
                r.replace("## Latest releases\n", "- [yungSNAT](https://github.com/yungSNAT/yungSNAT): this profile.\n## Latest releases\n")
            },
        ),
    ];
    stub.set("yungSNAT", "500");
    for (name, edit) in edits {
        let t = Temp::new();
        readme(&t, END_AFTER);
        t.write("README.md", edit(&t.read("README.md")));
        expect(&t, &mut stub, 0, name, Some(&want_list()));
    }
}

#[test]
fn release_fields() {
    let t = Temp::new();
    let mut stub = Stub::new();
    let date = "2026-11-14T02:43:49Z";
    let fails = [
        (
            "a release with no tag fails",
            date,
            "",
            "https://github.com/yungSNAT/New/releases/tag/x",
        ),
        (
            "a URL with a space fails",
            date,
            "v1",
            "https://github.com/yungSNAT/New/releases/tag/v1 x",
        ),
        (
            "a moving latest-release URL fails",
            date,
            "v1",
            "https://github.com/yungSNAT/New/releases/latest",
        ),
        (
            "a latest release rejects the invalid tag path tag/#v1",
            date,
            "v1",
            "https://github.com/yungSNAT/New/releases/tag/#v1",
        ),
        (
            "a latest release rejects the invalid tag path tag/../latest",
            date,
            "v1",
            "https://github.com/yungSNAT/New/releases/tag/../latest",
        ),
        (
            "a latest release rejects the invalid tag path tag/.%2e/latest",
            date,
            "v1",
            "https://github.com/yungSNAT/New/releases/tag/.%2e/latest",
        ),
        (
            "a URL outside the repository's releases fails",
            date,
            "v1",
            "https://example.com/yungSNAT/New/releases/tag/v1",
        ),
        (
            "a URL with an escaped newline fails",
            date,
            "v1",
            r"https://github.com/yungSNAT/New/releases/tag/v1\nx",
        ),
        (
            "a release date that does not parse fails",
            "not-a-date",
            "v1.2.0-1",
            NEW_URL,
        ),
    ];
    for (name, date, tag, url) in fails {
        stub.release("New", date, tag, url, "[]");
        readme(&t, END_AFTER);
        expect(&t, &mut stub, 1, name, None);
    }

    stub.release(
        "New",
        date,
        "v1]*_&amp;x",
        "https://github.com/yungSNAT/New/releases/tag/v1(a)&amp;",
        "[]",
    );
    readme(&t, END_AFTER);
    expect(
        &t,
        &mut stub,
        0,
        "Markdown and entities in a tag stay literal and a URL keeps its destination",
        Some(
            "Latest releases.\n<!-- releases:start -->\n- 14 Nov 2026: [New v1\\]\\*\\_\\&amp;x](https://github.com/yungSNAT/New/releases/tag/v1%28a%29%26amp;)\n- 12 Nov 2026: [Old v0.1.0](https://github.com/yungSNAT/Old/releases/tag/v0.1.0)\n<!-- releases:end -->\nAfter.",
        ),
    );

    stub.release(
        "New",
        date,
        "v1.2.0-1",
        &format!("{NEW_URL}?a=1&b=2#x&y"),
        "[]",
    );
    readme(&t, END_AFTER);
    expect(
        &t,
        &mut stub,
        0,
        "a tag link keeps its query parameters and fragment",
        Some(&listed(
            &format!("{NEW_URL}?a=1&amp;b=2#x&amp;y"),
            "v1.2.0-1",
        )),
    );

    for tag_path in ["channel/v1", "channel%2Fv1"] {
        let url = format!("https://github.com/yungSNAT/New/releases/tag/{tag_path}");
        stub.release("New", date, "channel/v1", &url, "[]");
        readme(&t, END_AFTER);
        expect(
            &t,
            &mut stub,
            0,
            &format!("a tag link preserves the path {tag_path}"),
            Some(&listed(&url, "channel/v1")),
        );
    }

    stub.set(
        "New",
        r#"{"published_at":null,"tag_name":1,"html_url":true}"#,
    );
    readme(&t, END_AFTER);
    let out = expect(&t, &mut stub, 1, "a release with no date fails", None);
    assert!(
        out.contains("::error::A latest release lacks a date, tag or URL:  1 true New"),
        "{out}"
    );
}

#[test]
fn readme_shape() {
    let t = Temp::new();
    let mut stub = Stub::new();
    readme(&t, "After.");
    expect(&t, &mut stub, 2, "no end marker fails", None);
    readme(&t, "<!-- releases:end -->\n<!-- releases:end -->");
    expect(&t, &mut stub, 2, "two end markers fail", None);
    t.write("README.md", "<!-- releases:end -->\n- [Old](https://github.com/yungSNAT/Old)\n<!-- releases:start -->\n");
    expect(&t, &mut stub, 2, "markers out of order fail", None);
    t.write(
        "README.md",
        "<!-- releases:start -->\n<!-- releases:end -->\n",
    );
    expect(&t, &mut stub, 2, "no listed repository fails", None);

    let mut err = Vec::new();
    assert_eq!(
        profile::releases::run(
            &t.path("absent.md"),
            &mut |a: &[String]| stub.gh(a),
            &mut err
        ),
        2,
        "a missing README fails"
    );
}

#[test]
fn every_release_unpublished_fails_and_keeps_the_list() {
    let t = Temp::new();
    let mut stub = Stub::new();
    readme(&t, END_AFTER);
    expect(&t, &mut stub, 0, "a good list", Some(&want_list()));
    for name in ["Old", "New"] {
        stub.set(name, "404");
    }
    let out = expect(&t, &mut stub, 1, "no releases fails", Some(&want_list()));
    assert!(
        out.contains("::error::No listed repository has a published release."),
        "{out}"
    );
}

#[test]
fn a_refresh_replaces_the_readme_without_truncating_the_old_file() {
    let t = Temp::new();
    readme(&t, END_AFTER);
    let old = t.read("README.md");
    std::fs::hard_link(t.path("README.md"), t.path("previous")).unwrap();
    expect(
        &t,
        &mut Stub::new(),
        0,
        "atomic refresh",
        Some(&want_list()),
    );
    assert_eq!(t.read("previous"), old);
    assert_eq!(std::fs::read_dir(&t.0).unwrap().count(), 2);
}

#[test]
fn a_refresh_leaves_an_existing_temporary_file_alone() {
    let t = Temp::new();
    readme(&t, END_AFTER);
    let pending = "README.md.profile.tmp";
    t.write(pending, "other write");
    expect(&t, &mut Stub::new(), 1, "staging file already exists", None);
    assert_eq!(t.read(pending), "other write");
}

#[test]
fn only_one_writer_can_refresh_the_same_snapshot() {
    let t = Temp::new();
    readme(&t, END_AFTER);
    let ready = std::sync::Barrier::new(2);
    let refresh = |line: &str| {
        profile::update_section(
            &t.path("README.md"),
            profile::releases::START,
            profile::releases::END,
            &mut Vec::new(),
            &mut |_, _| {
                ready.wait();
                Ok(vec![line.into()])
            },
        )
    };
    let winner = std::thread::scope(|scope| {
        let first = scope.spawn(|| refresh("First list"));
        let second = refresh("Second list");
        match (first.join().unwrap(), second) {
            (0, 1) => "First list",
            (1, 0) => "Second list",
            codes => panic!("unexpected refresh results {codes:?}"),
        }
    });
    assert!(t.read("README.md").contains(winner));
    assert_eq!(std::fs::read_dir(&t.0).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn a_refresh_does_not_replace_a_symlink_or_write_through_it() {
    let t = Temp::new();
    readme(&t, END_AFTER);
    std::fs::rename(t.path("README.md"), t.path("target")).unwrap();
    std::os::unix::fs::symlink("target", t.path("README.md")).unwrap();
    expect(&t, &mut Stub::new(), 1, "symlink", None);
    assert!(t.path("README.md").is_symlink());
}

#[test]
fn a_refresh_preserves_an_edit_made_while_fetching_the_list() {
    let t = Temp::new();
    readme(&t, END_AFTER);
    let old = t.read("README.md");
    let mut err = Vec::new();
    let code = profile::update_section(
        &t.path("README.md"),
        profile::releases::START,
        profile::releases::END,
        &mut err,
        &mut |_, _| {
            t.append("README.md", "New edit");
            Ok(vec!["New list".into()])
        },
    );
    assert_eq!(code, 1);
    assert!(String::from_utf8(err).unwrap().contains("Could not write"));
    assert_eq!(t.read("README.md"), format!("{old}New edit"));
    assert_eq!(std::fs::read_dir(&t.0).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn a_readme_that_cannot_be_written_fails() {
    use std::os::unix::fs::PermissionsExt;
    let t = Temp::new();
    let mut stub = Stub::new();
    readme(&t, END_AFTER);
    std::fs::set_permissions(t.path("README.md"), std::fs::Permissions::from_mode(0o444)).unwrap();
    if std::fs::OpenOptions::new()
        .write(true)
        .open(t.path("README.md"))
        .is_ok()
    {
        return; // Running as root: permissions do not stop the write.
    }
    let out = expect(&t, &mut stub, 1, "a read-only README fails", None);
    assert!(out.contains("::error::Could not write"), "{out}");
}
