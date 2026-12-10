//! `check` against fixture checkouts: one case for each case of the shell suite it replaces.

mod common;

use common::site::*;

#[test]
fn valid_profiles_pass() {
    let t = site();
    assert_eq!(
        expect(
            &t,
            0,
            "valid profile with archived fork omitted from llms.txt passes"
        ),
        "Profile checks passed.\n"
    );
    t.write("FORKS.md", "# Forks\n");
    expect(&t, 0, "a Markdown file can have no link targets");
}

#[test]
fn missing_targets_fail() {
    let cases: [(&str, SiteEdit); 4] = [
        ("missing srcset asset fails", |t| {
            std::fs::remove_file(t.path(".github/assets/banner-light.svg")).unwrap()
        }),
        ("missing img src asset fails", |t| {
            std::fs::remove_file(t.path(".github/assets/cards/antifragile.svg")).unwrap()
        }),
        ("missing relative markdown link fails", |t| {
            std::fs::remove_file(t.path("docs/notes.md")).unwrap()
        }),
        ("directory used as image src fails", |t| {
            edit_readme(t, ".github/assets/banner.svg", ".github/assets")
        }),
    ];
    for (name, edit) in cases {
        let t = site();
        edit(&t);
        expect(&t, 1, name);
    }
}

#[test]
fn appended_readme_lines() {
    let cases = [
        (
            0,
            "relative markdown link with title passes",
            "\n[Notes](docs/notes.md \"Read notes\")\n",
        ),
        (
            1,
            "missing relative HTML href fails",
            "\n<a href=\"docs/missing.md\">Missing</a>\n",
        ),
        (
            1,
            "missing markdown image fails",
            "\n![Broken](.github/assets/none.svg)\n",
        ),
        (
            1,
            "directory used as markdown image fails",
            "\n![Dir](.github/assets)\n",
        ),
        (
            1,
            "relative link escaping repository root fails",
            "\n[Escape](../outside.md)\n",
        ),
        (
            0,
            "valid markdown reference link definitions pass",
            "\n[notes-ref]: docs/notes.md \"Notes\"\n[ext-ref]: https://example.com\n",
        ),
        (
            1,
            "missing markdown reference link definition fails",
            "\n[missing-ref]: docs/missing.md \"Missing\"\n",
        ),
        (
            1,
            "missing angle-bracketed markdown reference link fails",
            "\n[missing-angle]: <docs/missing.md> \"Missing\"\n",
        ),
        (
            0,
            "data URI with comma in srcset passes",
            "\n<picture><source srcset=\"data:image/svg+xml;base64,PHN2Zy8+ 1x, .github/assets/banner.svg 2x\"><img src=\".github/assets/banner.svg\" alt=\"x\"></picture>\n",
        ),
        (
            1,
            "data URI followed by missing relative path in srcset fails",
            "\n<picture><source srcset=\"data:image/svg+xml;base64,PHN2Zy8+, .github/assets/missing.svg\"><img src=\".github/assets/banner.svg\" alt=\"x\"></picture>\n",
        ),
        (
            0,
            "multi-comma data URI with descriptor in srcset passes",
            "\n<picture><source srcset=\"data:text/plain,hello,world 1x, .github/assets/banner.svg 2x\"><img src=\".github/assets/banner.svg\" alt=\"x\"></picture>\n",
        ),
        (1, "empty markdown link fails", "\n[Empty]()\n"),
        (1, "empty in-page fragment fails", "\n[Empty](#)\n"),
        (
            1,
            "query without a relative path fails",
            "\n[Empty](?view=summary)\n",
        ),
        (
            1,
            "empty fragment on another Markdown file fails",
            "\n[Empty](docs/notes.md#)\n",
        ),
        (
            0,
            "uppercase anchor attributes survive a preceding Unicode character",
            "\n<span title=\"İ\" ID=\"after-title\"></span>\n<A NAME=\"legacy\"></A>\n\n[ID](#after-title) [Legacy](#legacy)\n",
        ),
        (
            0,
            "heading markup, Unicode symbols and malformed input preserve valid anchors",
            "\n## Portable ¡×€。㈱︐︰！\n## [Linked heading](docs/notes.md) ![Banner](.github/assets/banner.svg)\n\n<span id=\"unfinished>\n\n[Symbols](#portable-) [Markup](#linked-heading-banner)\n",
        ),
        (
            0,
            "links inside inline code and fenced blocks are ignored",
            "\nTry `[not-a-link](missing.md)`.\n\n```\n<img src=\"missing.svg\">\n```\n",
        ),
        (
            1,
            "active repository missing from llms.txt fails",
            "\n- [SecondTool](https://github.com/yungSNAT/SecondTool): missing from llms.\n",
        ),
        (
            1,
            "card-only repository missing from llms.txt fails",
            "\n<a href=\"https://github.com/yungSNAT/CardOnly\">Card</a>\n",
        ),
        (
            1,
            "missing same-file #fragment anchor fails",
            "\n[Missing](#does-not-exist)\n",
        ),
        (
            1,
            "missing cross-file #fragment anchor fails",
            "\n[Missing](docs/notes.md#does-not-exist)\n",
        ),
        (
            0,
            "duplicate heading suffix and HTML id anchors pass",
            "\n<a id=\"custom-id\"></a>\n\n## Tools\n\n[Second Tools](#tools-1) · [Custom](#custom-id)\n",
        ),
        (
            1,
            "fragment differing in case from an HTML id fails",
            "\n<a id=\"Install\"></a>\n\n[Install](#install)\n",
        ),
        (
            0,
            "upper-case fragment for a heading slug passes",
            "\n[Tools](#Tools)\n",
        ),
        (
            1,
            "duplicate releases:start marker fails",
            "\n<!-- releases:start -->\n",
        ),
        (
            1,
            "stray inline release marker fails",
            "\n<!-- releases:start --> stray\n",
        ),
        (
            0,
            "an image with only a fragment, external links and closing hashes pass",
            "\n![x](#y) [Mail](mailto:a@b.c) [Proto](//example.com/x) <img src=\"https://example.com/x.svg\">\n\n## Closed heading ##\n\n[Closed](#closed-heading)\n",
        ),
        (
            0,
            "an image fragment and a fragment on a file that is not Markdown pass",
            "\n![x](.github/assets/banner.svg#frag) [s](.github/assets/banner.svg#frag)\n",
        ),
        (1, "a backslash in a release tag fails", ""),
    ];
    for (code, name, text) in cases {
        let t = with_readme(text);
        if name.starts_with("a backslash") {
            edit_readme(&t, "/tag/v1.0.0)", "/tag/v1\\\\0)");
        }
        expect(&t, code, name);
    }

    let t = with_readme("\n## Invalid \u{fffd} UTF-8\n\n[Tools](#tools)\n");
    let raw = t.read("README.md").replace('\u{fffd}', "\u{1}");
    let mut bytes = raw.into_bytes();
    let at = bytes.iter().position(|&b| b == 1).unwrap();
    bytes[at] = 0xff;
    std::fs::write(t.path("README.md"), bytes).unwrap();
    expect(
        &t,
        0,
        "malformed UTF-8 in a heading keeps the other anchors",
    );

    let t = with_readme(
        "\n<picture><source srcset=\"data:text/plain,hello,world 1x, .github/assets/missing.svg 2x\"><img src=\".github/assets/banner.svg\" alt=\"x\"></picture>\n",
    );
    let out = expect(
        &t,
        1,
        "multi-comma data URI followed by missing path in srcset fails",
    );
    assert!(
        out.contains("missing image file '.github/assets/missing.svg'")
            && !out.contains("missing image file 'world'"),
        "multi-comma data URI error did not isolate .github/assets/missing.svg: {out}"
    );
}

#[cfg(unix)]
#[test]
fn symlinks() {
    use common::Temp;
    use std::os::unix::fs::symlink;
    let outside = Temp::new();
    outside.write("outside.md", "outside\n");
    outside.write("outside-dir/secret.md", "outside\n");

    let t = with_readme("\n[Outside](docs/outside.md)\n");
    symlink(outside.path("outside.md"), t.path("docs/outside.md")).unwrap();
    expect(&t, 1, "symlink to file outside repository root fails");

    let t = with_readme("\n[Secret](docs/ext/secret.md)\n");
    symlink(outside.path("outside-dir"), t.path("docs/ext")).unwrap();
    expect(
        &t,
        1,
        "path through symlink directory outside repository root fails",
    );

    let t = with_readme("\n[Alias](docs/alias.md)\n");
    symlink("notes.md", t.path("docs/alias.md")).unwrap();
    expect(&t, 0, "internal symlink inside repository root passes");
}

#[test]
fn readme_without_an_active_repository_fails() {
    let t = site();
    let kept: String = t
        .read("README.md")
        .lines()
        .filter(|l| !l.starts_with("- [Antifragile]") && !l.starts_with("<a href="))
        .map(|l| format!("{l}\n"))
        .collect();
    t.write("README.md", kept);
    let out = expect(&t, 1, "README without an active repository fails");
    assert!(
        out.contains("README.md lists no active yungSNAT repositories."),
        "{out}"
    );
}

#[test]
fn self_repo_and_forks_links() {
    let t = site();
    t.write("AGENTS.md", "\n## Reusing this code\n");
    t.append(
        "llms.txt",
        "\n[Reuse](https://github.com/yungSNAT/yungSNAT/blob/main/AGENTS.md#reusing-this-code)\n",
    );
    expect(
        &t,
        0,
        "valid self-repo blob/main link and anchor in llms.txt passes",
    );

    let t = site();
    t.write("AGENTS.md", "\n## Reusing this code\n");
    t.append(
        "llms.txt",
        "\n[Reuse](https://github.com/yungSNAT/yungSNAT/blob/main/AGENTS.md#wrong-anchor)\n",
    );
    expect(
        &t,
        1,
        "missing anchor on self-repo blob/main link in llms.txt fails",
    );

    let t = site();
    t.write("FORKS.md", "# Forks\n\n[Broken](#nope)\n");
    expect(&t, 1, "broken #fragment anchor in FORKS.md fails");
}
