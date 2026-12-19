//! `check` on release rows, llms.txt parity and missing files.

mod common;

use common::site::*;

#[test]
fn llms_parity() {
    let cases = [
        (
            1,
            "extra repository bullet in llms.txt missing from README.md fails",
            "\n- [GhostRepo](https://github.com/yungSNAT/GhostRepo): stale entry.\n",
            "",
        ),
        (
            1,
            "extra inline yungSNAT repo link in llms.txt missing from README.md fails",
            "\nSee [GhostRepo](https://github.com/yungSNAT/GhostRepo#install).\n",
            "",
        ),
        (
            0,
            "archived repository present in both README.md and llms.txt passes",
            "\n- [OldFork](https://github.com/yungSNAT/OldFork): archived.\n",
            "",
        ),
        (
            0,
            ".git suffixed repository URLs in llms.txt pass",
            "\nClone https://github.com/yungSNAT/Antifragile.git, https://github.com/yungSNAT/OldFork.git or [self](https://github.com/yungSNAT/yungSNAT.git).\n",
            "",
        ),
        (
            0,
            "bare sentence-ending .git. repository URLs in llms.txt pass",
            "\nClone https://github.com/yungSNAT/Antifragile.git. Mirror https://github.com/yungSNAT/yungSNAT.git.\n",
            "",
        ),
        (
            0,
            "an empty repository URL, code and fences in llms.txt are ignored",
            "\nSee https://github.com/yungSNAT/ and `https://github.com/yungSNAT/Code`.\n```\nhttps://github.com/yungSNAT/Fenced\n```\n",
            "",
        ),
        (
            1,
            "mixed archived and active repository missing from llms.txt fails",
            "",
            "\n- [Hybrid](https://github.com/yungSNAT/Hybrid): older copy (archived).\n- [Hybrid](https://github.com/yungSNAT/Hybrid): active tool.\n",
        ),
        (
            0,
            "mixed archived and active repository present in llms.txt passes",
            "\n- [Hybrid](https://github.com/yungSNAT/Hybrid): active tool.\n",
            "\n- [Hybrid](https://github.com/yungSNAT/Hybrid): older copy (archived).\n- [Hybrid](https://github.com/yungSNAT/Hybrid): active tool.\n",
        ),
        (
            1,
            "extra .git suffixed repository URL in llms.txt fails",
            "\nClone [GhostRepo](https://github.com/yungSNAT/GhostRepo.git).\n",
            "",
        ),
        (
            1,
            "extra bare sentence-ending .git. URL in llms.txt fails",
            "\nClone https://github.com/yungSNAT/GhostRepo.git.\n",
            "",
        ),
        (
            1,
            ".git suffixed card-only repository missing from llms.txt fails",
            "",
            "\n<a href=\"https://github.com/yungSNAT/CardOnly.git\">Card</a>\n",
        ),
        (
            0,
            "a card href that is not a repository URL is ignored",
            "",
            "\n<a href=\"https://example.com\" href='https://github.com/yungSNAT/' href=\"https://github.com/yungSNAT/Antifragile\">x</a>\n",
        ),
    ];
    for (code, name, llms, readme) in cases {
        let t = site();
        t.append("llms.txt", llms);
        t.append("README.md", readme);
        let out = expect(&t, code, name);
        let want = match name {
            n if n.starts_with("mixed archived and active repository missing") => {
                "Active repository 'Hybrid' in README.md is missing from llms.txt."
            }
            n if n.starts_with("extra .git") || n.starts_with("extra bare") => {
                "Repository 'GhostRepo' in llms.txt is missing from README.md."
            }
            n if n.starts_with(".git suffixed card-only") => {
                "Active repository 'CardOnly' in README.md is missing from llms.txt."
            }
            _ => "",
        };
        assert!(out.contains(want), "{name}: {out}");
    }

    let t = site();
    t.write(
        "llms.txt",
        LLMS.replace(
            "https://github.com/yungSNAT/Antifragile)",
            "https://github.com/yungSNAT/Antifragile.git)",
        ),
    );
    expect(&t, 0, ".git suffixed repository bullet in llms.txt passes");

    let t = with_readme("\n<a href=\"https://github.com/yungSNAT/yungSNAT.git\">Profile</a>\n");
    edit_readme(
        &t,
        "href=\"https://github.com/yungSNAT/Antifragile\"",
        "href=\"https://github.com/yungSNAT/Antifragile.git\"",
    );
    expect(&t, 0, ".git suffixed README.md card hrefs pass");
}

#[test]
fn release_markers_and_rows() {
    let marker_cases: [(&str, TextEdit); 2] = [
        ("missing releases:end marker fails", |r| {
            r.replace("<!-- releases:end -->\n", "")
        }),
        ("reversed release markers fail", |r| {
            r.replace("<!-- releases:start -->", "@@")
                .replace("<!-- releases:end -->", "<!-- releases:start -->")
                .replace("@@", "<!-- releases:end -->")
        }),
    ];
    for (name, edit) in marker_cases {
        let t = site();
        t.write("README.md", edit(&t.read("README.md")));
        expect(&t, 1, name);
    }
    let row = "/releases/tag/v1.0.0)";
    let mut row_cases = vec![
        (
            1,
            "a download count after a release link fails".to_string(),
            row,
            format!("{row}, 1,234 downloads"),
        ),
        (
            1,
            "a dated release row must link to its tag".into(),
            row,
            "/releases/latest)".into(),
        ),
        (
            1,
            "a dated release row rejects a dot-segment repository".into(),
            "/Antifragile/releases/",
            "/../releases/".into(),
        ),
        (
            1,
            "a second link cannot supply the first link’s tag URL".into(),
            "/tag/v1.0.0)",
            "/latest) [notes](https://github.com/yungSNAT/Antifragile/releases/tag/v1.0.0)".into(),
        ),
        (
            1,
            "a dated release row rejects a character reference".into(),
            row,
            "/releases/tag/v1&amp;)".into(),
        ),
        (
            1,
            "a dated release row rejects a space".into(),
            row,
            "/releases/tag/v 1)".into(),
        ),
        (
            1,
            "a dated release row rejects a trailing backslash".into(),
            row,
            "/releases/tag/v1\\)".into(),
        ),
        (
            0,
            "an entity after the query passes".into(),
            row,
            "/releases/tag/v1?x=&amp;)".into(),
        ),
        (
            0,
            "a decimal and hex lookalike that is not a reference passes".into(),
            row,
            "/releases/tag/v1&#;&#x;&;)".into(),
        ),
    ];
    for target in [
        "tag/#v1",
        "tag/../latest",
        "tag/.%2e/latest",
        "tag/\\.\\./latest",
        "tag/&period;&period;/latest",
        "tag/&#46;&#46;/latest",
        "tag/&#x2e;/latest",
    ] {
        row_cases.push((
            1,
            format!("a dated release row rejects the invalid tag path {target}"),
            row,
            format!("/releases/{target})"),
        ));
    }
    for tag_path in ["channel/v1", "channel%2Fv1", "channel/R&D"] {
        row_cases.push((
            0,
            format!("a dated row accepts the tag path {tag_path}"),
            row,
            format!("/releases/tag/{tag_path})"),
        ));
    }
    for (code, name, from, to) in row_cases {
        let t = site();
        edit_readme(&t, from, &to);
        expect(&t, code, &name);
    }
    let t = site();
    edit_readme(&t, "v1.0.0]", "v1\\]a]");
    edit_readme(&t, "/tag/v1.0.0)", "/tag/v1%5Da#release\\-notes)");
    expect(
        &t,
        0,
        "an escaped release label and fragment after a real tag pass",
    );

    for (name, from, to) in [
        (
            "a label with an unescaped bracket fails",
            "[Antifragile v1.0.0]",
            "[Antifragile [v1.0.0]",
        ),
        ("an empty label fails", "[Antifragile v1.0.0]", "[]"),
        (
            "a label without its closing bracket fails",
            "[Antifragile v1.0.0](https://github.com/yungSNAT/Antifragile/releases/tag/v1.0.0)",
            "[Antifragile",
        ),
        ("a three-digit day fails", "- 14 Nov", "- 140 Nov"),
        (
            "a link elsewhere fails",
            "(https://github.com/yungSNAT/Antifragile/releases",
            "(https://example.com/x/releases",
        ),
        (
            "a path that is only a query fails",
            "/tag/v1.0.0)",
            "/tag/?x)",
        ),
        (
            "an unterminated label fails",
            "[Antifragile v1.0.0](https://github.com/yungSNAT/Antifragile/releases/tag/v1.0.0)",
            "[Antifragile v1.0.0\\",
        ),
    ] {
        let t = site();
        edit_readme(&t, from, to);
        expect(&t, 1, name);
    }

    let t = site();
    t.write("README.md", t.read("README.md").replace('\n', "\r\n"));
    expect(&t, 0, "CRLF README passes");

    let t = site();
    edit_readme(
        &t,
        "<!-- releases:start -->\n",
        "<!-- releases:start -->\nSome notes.\n",
    );
    let out = expect(
        &t,
        1,
        "a line between the release markers that is not a release fails",
    );
    assert!(
        out.contains("README.md:25: expected a dated release link: Some notes."),
        "{out}"
    );
}

#[test]
fn llms_release_links_match_the_release_list() {
    let url = "https://github.com/yungSNAT/Antifragile/releases/tag/v1.0.0";
    let old = "https://github.com/yungSNAT/Antifragile/releases/tag/v0.9.0";
    let cases = [
        (
            0,
            "the listed release passes",
            format!("\nSee [v1.0.0]({url}).\n"),
            String::new(),
        ),
        (
            0,
            "a query, fragment or angle bracket is ignored",
            format!("\nSee {url}#notes or {url}?x=1. Also <{url}>.\n"),
            String::new(),
        ),
        (
            0,
            "a sentence-ending full stop or comma is ignored",
            format!("\nSee {url}. Or {url}, next.\n"),
            String::new(),
        ),
        (
            0,
            "a blob path containing releases/tag is not a release",
            "\nSee https://github.com/yungSNAT/Antifragile/blob/main/docs/releases/tag/x.md.\n"
                .into(),
            String::new(),
        ),
        (
            0,
            "a release link in code or a fence is ignored",
            format!("\n`{old}`\n```\n{old}\n```\n"),
            String::new(),
        ),
        (
            1,
            "an older release fails",
            format!("\nSee {old}.\n"),
            String::new(),
        ),
        (
            1,
            "a release linked only outside the README's release markers fails",
            format!("\nSee {old}.\n"),
            format!("\nThe [previous release]({old}).\n"),
        ),
        (
            1,
            "a release of an unlisted repository fails",
            "\n- [OldFork](https://github.com/yungSNAT/OldFork/releases/tag/v2.0.0)\n".into(),
            String::new(),
        ),
    ];
    for (code, name, llms, readme) in cases {
        let t = site();
        t.append("llms.txt", &llms);
        t.append("README.md", &readme);
        let out = expect(&t, code, name);
        if code == 1 {
            assert!(
                out.contains("is not in README.md's release list."),
                "{name}: {out}"
            );
        }
    }
}

#[test]
fn missing_files_exit_2() {
    let t = site();
    std::fs::remove_file(t.path("llms.txt")).unwrap();
    expect(&t, 2, "missing llms.txt exits 2");
    let t = site();
    std::fs::remove_file(t.path("README.md")).unwrap();
    let out = expect(&t, 2, "missing README.md exits 2");
    assert!(
        out.contains(&format!("::error::Missing {}/README.md.", t.0.display())),
        "{out}"
    );
}
