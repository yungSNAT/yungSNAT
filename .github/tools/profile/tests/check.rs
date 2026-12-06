//! `check` against fixture checkouts: one case for each case of the shell suite it replaces.

mod common;

use common::Temp;

type SiteEdit = fn(&Temp);
type TextEdit = fn(&str) -> String;

const README: &str = r#"<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/banner-light.svg 1x, .github/assets/banner.svg 2x">
    <img src=".github/assets/banner.svg" alt="Banner">
  </picture>
</p>

[Tools](#tools) · [Notes](docs/notes.md#notes)

## Tools

<p>
<a href="https://github.com/yungSNAT/Antifragile"><img src=".github/assets/cards/antifragile.svg" alt="Antifragile"></a>
</p>

- [Antifragile](https://github.com/yungSNAT/Antifragile): a tool that gains from disorder.

## Forks

- [OldFork](https://github.com/yungSNAT/OldFork): kept for history (archived).

## Latest releases

<!-- releases:start -->
- 14 Nov 2026: [Antifragile v1.0.0](https://github.com/yungSNAT/Antifragile/releases/tag/v1.0.0)
<!-- releases:end -->
"#;

const LLMS: &str = "# yungSNAT\n\n## Tools\n\n- [Antifragile](https://github.com/yungSNAT/Antifragile): a tool that gains from disorder.\n";

fn site() -> Temp {
    let t = Temp::new();
    for svg in [
        ".github/assets/banner.svg",
        ".github/assets/banner-light.svg",
        ".github/assets/cards/antifragile.svg",
    ] {
        t.write(svg, "<svg/>\n");
    }
    t.write("docs/notes.md", "# Notes\n");
    t.write("README.md", README);
    t.write("llms.txt", LLMS);
    t
}

/// Runs the check on the site and returns what it printed.
fn expect(t: &Temp, code: u8, name: &str) -> String {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let got = profile::check::run(&t.0, &mut out, &mut err);
    let printed = format!(
        "{}{}",
        String::from_utf8_lossy(&out),
        String::from_utf8_lossy(&err)
    );
    assert_eq!(got, code, "{name}: {printed}");
    printed
}

/// A fresh site with `text` appended to the README.
fn with_readme(text: &str) -> Temp {
    let t = site();
    t.append("README.md", text);
    t
}

fn edit_readme(t: &Temp, from: &str, to: &str) {
    let r = t.read("README.md");
    assert!(r.contains(from), "{from}");
    t.write("README.md", r.replace(from, to));
}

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
fn unicode_heading_slugs() {
    let cases = [
        (
            0,
            "GitHub heading slugs for Unicode dashes, symbols, emoji, tags and letters pass",
            "\n## Tools — notes\n## Tools—tight\n## Tools – en-dash\n## 🚀 Quick start\n## Quick 🚀 start\n## Quick start 🚀\n## Check ✅ done\n## Warn ⚠️ note\n## Family 👨‍👩‍👧 test\n## École Café\n## Quotes “smart” ‘single’\n## Hello — World\n## Hello – World\n## Math ⟂ perp ⟶ arrow ⠁ braille\n## Sup ⁰ ⁱ ⁴ ⁺ ⁿ ₀ ₊ ₐ\n## England 🏴\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f} flag\n## Care ℅ ℞ ℮\n## Tilde ⸯ vert\n## Seg 🯰🯹 digits\n\n[Em](#tools--notes) [Tight](#toolstight) [En](#tools--en-dash) [Lead](#-quick-start) [Mid](#quick--start) [Trail](#quick-start-) [Check](#check--done) [Warn](#warn-\u{fe0f}-note) [WarnPct](#warn-%ef%b8%8f-note) [Family](#family-\u{200d}\u{200d}-test) [Cafe](#école-café) [CafeUp](#École-Café) [CafePct](#%c3%a9cole-caf%c3%a9) [Quotes](#quotes-smart-single) [H1](#hello--world) [H2](#hello--world-1) [Math](#math--perp--arrow--braille) [Sup](#sup--ⁱ---ⁿ---ₐ) [England](#england--flag) [Care](#care---) [Tilde](#tilde-ⸯ-vert) [Seg](#seg-🯰🯹-digits)\n",
        ),
        (
            1,
            "fragment retaining em dash fails",
            "\n## Tools — notes\n\n[Bad](#tools-—-notes)\n",
        ),
        (
            1,
            "fragment dropping leading hyphen after leading emoji fails",
            "\n## 🚀 Quick start\n\n[Bad](#quick-start)\n",
        ),
        (
            1,
            "emoji-only heading produces no anchor",
            "\n## 🚀\n\n[Bad](#🚀)\n",
        ),
        (
            1,
            "fragment dropping U+FE0F variation selector fails",
            "\n## Warn ⚠️ note\n\n[Bad](#warn--note)\n",
        ),
        (
            1,
            "percent-encoded NUL in fragment fails",
            "\n[Bad](#tools%00)\n",
        ),
        (
            0,
            "GitHub Unicode lowercase heading slugs (Greek, Cyrillic, Latin-Extended, Armenian, fullwidth, Deseret) pass",
            "\n## ΔΟΚΙΜΗ\n## ΟΔΟΣ ΣΙΓΜΑ\n## ΆΈΉΊΌΎΏ\n## ПРИВЕТ ЁЖ\n## ČŘŠŽ ŁİŸ ẞ\n## ԱԲԳ\n## ＡＢＺ\n## 𐐀𐐁\n\n[Gr](#δοκιμη) [GrUp](#ΔΟΚΙΜΗ) [GrPct](#%ce%b4%ce%bf%ce%ba%ce%b9%ce%bc%ce%b7) [Sig](#οδοσ-σιγμα) [GrAcc](#άέήίόύώ) [Cyr](#привет-ёж) [Lat](#čřšž-łi\u{307}ÿ-ß) [Arm](#աբգ) [Fw](#ａｂｚ) [Des](#𐐨𐐩)\n",
        ),
        (
            1,
            "lowercase Greek fragment differing in case from HTML id fails",
            "\n<a id=\"ΔΟΚΙΜΗ\"></a>\n\n[Bad](#δοκιμη)\n",
        ),
        (
            0,
            "a percent sign that is not an escape stays literal",
            "\n## 100% sure\n\n[Sure](#100-sure) [Pct](#100%zz)\n<a id=\"100%zz\"></a>\n",
        ),
        (
            0,
            "HTML tags and empty link text in a heading",
            "\n## <b>Bold</b> <> [](docs/notes.md) and [a]\n\n[Bold](#bold---and-a)\n",
        ),
    ];
    for (code, name, text) in cases {
        expect(&with_readme(text), code, name);
    }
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

fn bullets(text: &str) -> Vec<String> {
    let (active, archived) = profile::bullet_repos(text.as_bytes());
    active
        .into_iter()
        .map(|r| format!("active\t{r}"))
        .chain(archived.into_iter().map(|r| format!("archived\t{r}")))
        .collect()
}

#[test]
fn bullet_repositories_and_fences() {
    assert_eq!(
        bullets("```\n- [Inside](https://github.com/yungSNAT/Inside)\n"),
        Vec::<String>::new(),
        "an unclosed fence hides the rest of a file"
    );
    assert_eq!(
        bullets("- [AfterFence](https://github.com/yungSNAT/AfterFence)\n"),
        ["active\tAfterFence"],
        "each file starts outside a fence"
    );
    let nested = "````markdown\n```\n- [FakeInner](https://github.com/yungSNAT/FakeInner)\n```\n- [StillFenced](https://github.com/yungSNAT/StillFenced)\n~~~~\n- [AlsoFenced](https://github.com/yungSNAT/AlsoFenced)\n````\n~~~\n```\n- [InsideTilde](https://github.com/yungSNAT/InsideTilde)\n~~~\n- [AfterNested](https://github.com/yungSNAT/AfterNested)\n";
    assert_eq!(
        bullets(nested),
        ["active\tAfterNested"],
        "a fence closed on a shorter or mismatched delimiter"
    );
    let openers = "    ```\n- [AfterFourSpaceOpener](https://github.com/yungSNAT/AfterFourSpaceOpener)\n```info`with-backtick\n- [AfterBacktickInfo](https://github.com/yungSNAT/AfterBacktickInfo)\n";
    assert_eq!(
        bullets(openers),
        ["active\tAfterFourSpaceOpener", "active\tAfterBacktickInfo"],
        "an invalid delimiter opened a fence"
    );
    let indent = "   ```\n    ```\n- [StillInsideFourSpace](https://github.com/yungSNAT/StillInsideFourSpace)\n   ```\n- [AfterThreeSpaceClose](https://github.com/yungSNAT/AfterThreeSpaceClose)\n";
    assert_eq!(
        bullets(indent),
        ["active\tAfterThreeSpaceClose"],
        "a 4-space-indented delimiter closed a fence"
    );
    let tabs = "\t```\n- [AfterTabOpener](https://github.com/yungSNAT/AfterTabOpener)\n~~~\n\t~~~\n- [StillInsideTab](https://github.com/yungSNAT/StillInsideTab)\n~~~\n- [AfterTabClose](https://github.com/yungSNAT/AfterTabClose)\n";
    assert_eq!(
        bullets(tabs),
        ["active\tAfterTabOpener", "active\tAfterTabClose"],
        "a tab-indented delimiter was a fence"
    );
    let shapes = "- [A](https://github.com/yungSNAT/B)\n- [](https://github.com/yungSNAT/)\n- [C](https://github.com/yungSNAT/C\n- [D](https://github.com/yungSNAT/D.git) (ARCHIVED)\n- [D](https://github.com/yungSNAT/D)\n- [E](https://github.com/yungSNAT/E) (archived)\n- [E](https://github.com/yungSNAT/E) (archived)\n";
    assert_eq!(
        bullets(shapes),
        ["active\tD", "archived\tE"],
        "bullet shapes"
    );
    assert_eq!(
        bullets("- [X](https://github.com/yungSNAT/X)"),
        ["active\tX"],
        "a last line without a newline"
    );
}

#[test]
fn link_target_scanner() {
    let text = "<img srcset=\"\">\n<img srcset=\"data:image/png;base64,\">\n<img srcset=\"data:image/png;base64,AAAA 2x\">\n<img srcset=\"data:image/png;base64,AAAA 2x, \">\n<img srcset=\"banner.svg 1x, \">\n<a href=\"incomplete\n[blank]:\n[angle](<docs/notes.md>)\n[unclosed](<unfinished\n[nested](images/icon(foo).svg)\n[ref]: <unclosed\n`unpaired [x](y.md)\n<img srcset=\" a.svg 1x , data:x,y , b.svg\">\n";
    let got: Vec<String> = profile::check::link_targets(text.as_bytes())
        .into_iter()
        .map(|(k, n, t)| format!("{k}\t{n}\t{}", String::from_utf8_lossy(&t)))
        .collect();
    let want = [
        "image\t1\t",
        "image\t2\tdata:image/png;base64",
        "image\t2\t",
        "image\t3\tdata:image/png;base64,AAAA",
        "image\t4\tdata:image/png;base64,AAAA",
        "image\t4\t",
        "image\t5\tbanner.svg",
        "image\t5\t",
        "link\t7\t",
        "link\t8\tdocs/notes.md",
        "link\t10\timages/icon(foo).svg",
        "link\t11\t",
        "link\t12\ty.md",
        "image\t13\ta.svg",
        "image\t13\tdata:x,y",
        "image\t13\tb.svg",
    ];
    assert_eq!(got, want);
}

#[test]
fn anchors_in_fences_and_names() {
    let file = "```\n## Fenced\n```\n<a name=\"named\"></a> <b name=\"not-anchor\"></b>\n`<a id=\"code\">`\n# Plain\n####### Seven\n#NoSpace\n";
    let has = |w: &str| profile::check::has_anchor(file.as_bytes(), w.as_bytes());
    assert!(has("named") && has("plain"));
    assert!(!has("fenced") && !has("code") && !has("seven") && !has("nospace"));
}
