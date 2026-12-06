//! `activity` against a stub gh: one case for each case of the shell suite it replaces.

mod common;

use common::Temp;
use common::activity::*;

#[test]
fn the_8_newest_of_listed_repositories() {
    let t = Temp::new();
    let mut stub = Stub {
        fixture: results(&[
            it("Alpha", 1, "2026-11-30T23:59:59Z", "Newest by timestamp"),
            it("Alpha", 2, "2026-11-20T01:00:00Z", "Second"),
            it("Alpha", 3, "2026-11-19T01:00:00Z", "Third"),
            it("Beta_Two", 4, "2026-11-18T01:00:00Z", "Fourth"),
            it(
                "Hidden",
                5,
                "2026-12-05T01:00:00Z",
                "An unlisted repository",
            ),
            item(
                "Beta_Two",
                6,
                "dependabot[bot]",
                "2026-12-05T02:00:00Z",
                "Bump a package",
                None,
            ),
            item(
                "Beta_Two",
                7,
                "someone-else",
                "2026-12-05T03:00:00Z",
                "Another author",
                None,
            ),
            it("Beta_Two", 8, "null", "Closed unmerged"),
            it(
                "Gamma",
                9,
                "2026-12-05T05:00:00Z",
                "Not listed in the README",
            ),
            it("Old_One", 10, "2026-12-05T06:00:00Z", "Archived"),
            it(
                "Beta_Two",
                11,
                "2026-11-17T01:00:00Z",
                "Tie, later repository first",
            ),
            it(
                "Alpha",
                12,
                "2026-11-17T01:00:00Z",
                "Tie, lower number second",
            ),
            it(
                "Alpha",
                13,
                "2026-11-17T01:00:00Z",
                "Tie, higher number first",
            ),
            it("Alpha", 14, "2026-11-16T01:00:00Z", "Seventh"),
            it("Alpha", 15, "2026-11-15T01:00:00Z", "Eighth"),
            it("Alpha", 16, "2026-11-14T01:00:00Z", "Ninth is cut off"),
            it("Alpha", 17, "2026-01-02T03:04:05Z", "Tenth is cut off"),
        ]),
        ..Stub::default()
    };
    let want = "- 30 Nov 2026: [Alpha #1](https://github.com/yungSNAT/Alpha/pull/1): Newest by timestamp
- 20 Nov 2026: [Alpha #2](https://github.com/yungSNAT/Alpha/pull/2): Second
- 19 Nov 2026: [Alpha #3](https://github.com/yungSNAT/Alpha/pull/3): Third
- 18 Nov 2026: [Beta\\_Two #4](https://github.com/yungSNAT/Beta_Two/pull/4): Fourth
- 17 Nov 2026: [Beta\\_Two #11](https://github.com/yungSNAT/Beta_Two/pull/11): Tie, later repository first
- 17 Nov 2026: [Alpha #13](https://github.com/yungSNAT/Alpha/pull/13): Tie, higher number first
- 17 Nov 2026: [Alpha #12](https://github.com/yungSNAT/Alpha/pull/12): Tie, lower number second
- 16 Nov 2026: [Alpha #14](https://github.com/yungSNAT/Alpha/pull/14): Seventh";
    readme(&t, END_AFTER);
    expect(
        &t,
        &mut stub,
        0,
        "the 8 newest merged pull requests of listed repositories, with no unlisted, bot, other-author, unmerged or archived rows",
        Some(&list(want)),
    );
    // Privacy rests on 3 limits a test can check: the query asks for public
    // repositories only, rows outside the README's list are dropped (above),
    // and the workflow passes the job's own token, which reaches no other repository.
    for term in [
        "is:pr",
        "is:merged",
        "is:public",
        "user:yungSNAT",
        "author:yungSNAT",
        "per_page=100",
        "merged:>=2026-12-05",
    ] {
        assert!(
            stub.log.iter().any(|c| c.contains(term)),
            "the query lacks {term}"
        );
    }
    assert_eq!(
        stub.log.len(),
        1,
        "a complete list since yesterday needs one call"
    );
    let workflow = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../workflows/releases.yml"
    ))
    .unwrap();
    assert!(
        !workflow.contains("secrets."),
        "the workflow passes a secret"
    );
    assert_eq!(
        workflow.matches("GH_TOKEN:").count(),
        workflow.matches("GH_TOKEN: ${{ github.token }}").count(),
        "the workflow passes a token other than the job token"
    );

    expect(
        &t,
        &mut stub,
        0,
        "a second run changes nothing",
        Some(&list(want)),
    );
    unchanged(
        &t,
        &mut stub,
        "a second run leaves the README byte for byte as it was",
    );
    let readme = t.read("README.md").to_lowercase();
    let thousands = readme
        .as_bytes()
        .windows(5)
        .any(|w| w[0].is_ascii_digit() && w[1] == b',' && w[2..].iter().all(u8::is_ascii_digit));
    assert!(
        !readme.contains("download")
            && !thousands
            && !readme.contains(" 7 ")
            && !readme.contains(" 3 "),
        "the README shows a count"
    );
}

#[test]
fn ties_order_by_repository_then_number() {
    let t = Temp::new();
    let mut stub = Stub {
        fixture: results(&[
            it("Alpha", 1, "2026-11-17T01:00:00Z", "First"),
            it("Beta_Two", 2, "2026-11-17T01:00:00Z", "Second"),
            it("Alpha", 3, "2026-11-17T01:00:00Z", "Third"),
        ]),
        ..Stub::default()
    };
    readme(&t, END_AFTER);
    expect(
        &t,
        &mut stub,
        0,
        "tied timestamps order by repository then number",
        Some(&list(
            "- 17 Nov 2026: [Beta\\_Two #2](https://github.com/yungSNAT/Beta_Two/pull/2): Second\n- 17 Nov 2026: [Alpha #3](https://github.com/yungSNAT/Alpha/pull/3): Third\n- 17 Nov 2026: [Alpha #1](https://github.com/yungSNAT/Alpha/pull/1): First",
        )),
    );
}

#[test]
fn titles_are_escaped_and_cut() {
    let long72 = "Seventy two characters, counted with the final word reaching exactly 72.";
    assert_eq!(long72.chars().count(), 72);
    let t = Temp::new();
    let mut stub = Stub {
        fixture: results(&[
            it(
                "Alpha",
                1,
                "2026-11-17T01:00:00Z",
                "Use `a_b` [c](d) *e* ~f~ <g> &amp; h\\i\t|  j\n",
            ),
            it("Alpha", 2, "2026-11-16T01:00:00Z", long72),
            it("Alpha", 3, "2026-11-15T01:00:00Z", &format!("{long72} x")),
            it("Alpha", 4, "2026-11-14T01:00:00Z", &"aaaa ".repeat(20)),
            it("Alpha", 5, "2026-11-13T01:00:00Z", &"W".repeat(80)),
            it(
                "Alpha",
                6,
                "2026-11-12T01:00:00Z",
                "Héllo wörld, “quoted” – dash",
            ),
        ]),
        ..Stub::default()
    };
    readme(&t, END_AFTER);
    let want = format!(
        "- 17 Nov 2026: [Alpha #1](https://github.com/yungSNAT/Alpha/pull/1): Use \\`a\\_b\\` \\[c\\]\\(d\\) \\*e\\* \\~f\\~ \\<g\\> \\&amp; h\\\\i \\| j
- 16 Nov 2026: [Alpha #2](https://github.com/yungSNAT/Alpha/pull/2): {long72}
- 15 Nov 2026: [Alpha #3](https://github.com/yungSNAT/Alpha/pull/3): {long72}…
- 14 Nov 2026: [Alpha #4](https://github.com/yungSNAT/Alpha/pull/4): {}…
- 13 Nov 2026: [Alpha #5](https://github.com/yungSNAT/Alpha/pull/5): {}…
- 12 Nov 2026: [Alpha #6](https://github.com/yungSNAT/Alpha/pull/6): Héllo wörld, “quoted” – dash",
        ["aaaa"; 14].join(" "),
        "W".repeat(73)
    );
    expect(
        &t,
        &mut stub,
        0,
        "titles are escaped and cut at a sensible length",
        Some(&list(&want)),
    );
}

#[test]
fn crlf_keeps_line_endings() {
    let t = Temp::new();
    let mut stub = Stub {
        fixture: results(&[it("Alpha", 1, "2026-11-17T01:00:00Z", "Only one")]),
        ..Stub::default()
    };
    readme(&t, END_AFTER);
    t.write("README.md", t.read("README.md").replace('\n', "\r\n"));
    expect(&t, &mut stub, 0, "CRLF markers are accepted", None);
    let want = format!(
        "{}\r\n",
        list("- 17 Nov 2026: [Alpha #1](https://github.com/yungSNAT/Alpha/pull/1): Only one")
            .replace('\n', "\r\n")
    );
    let after = t.read("README.md");
    assert_eq!(
        &after[after.find("Recent work.").unwrap()..],
        want,
        "the CRLF list was not updated with its original line endings"
    );
}

#[test]
fn hostile_titles_are_inert() {
    // A README rendered by GitHub still reads '\$a\$' as maths and links
    // 'https\://', 'www\.' and 'a\@b.com'; a span around the '$', ':', '.' or
    // '@' stops both. Format and bidirectional characters become spaces.
    let t = Temp::new();
    t.write("llms.txt", "# Profile\n- [Alpha](https://github.com/yungSNAT/Alpha): a tool.\n- [Beta_Two](https://github.com/yungSNAT/Beta_Two): another tool.\n");
    let mut stub = Stub {
        fixture: results(&[
            it(
                "Alpha",
                1,
                "2026-11-17T08:00:00Z",
                "Fix the [guide](docs/guide.md) link",
            ),
            it(
                "Alpha",
                2,
                "2026-11-17T07:00:00Z",
                "<img src=\"logo.png\"> and ![i](pic.png)",
            ),
            it(
                "Alpha",
                3,
                "2026-11-17T06:00:00Z",
                "<a href='docs/x.md'>x</a>",
            ),
            it(
                "Alpha",
                4,
                "2026-11-17T05:00:00Z",
                "[x]() [y](#nope) [z]: q.md",
            ),
            it("Alpha", 5, "2026-11-17T04:00:00Z", "Cost is $a$ then $b$"),
            it(
                "Alpha",
                6,
                "2026-11-17T03:00:00Z",
                "See https://example.com/x, WWW.example.org, a@b.com, @someone",
            ),
            it(
                "Alpha",
                7,
                "2026-11-17T02:00:00Z",
                "Pipe | and `code` and \"quotes\"",
            ),
            it(
                "Alpha",
                8,
                "2026-11-17T01:00:00Z",
                "a\u{202e}b\u{2028}c\u{200b}d",
            ),
        ]),
        ..Stub::default()
    };
    readme(&t, END_AFTER);
    let hostile = r#"- 17 Nov 2026: [Alpha #1](https://github.com/yungSNAT/Alpha/pull/1): Fix the \[guide\]\(docs/guide.md\) link
- 17 Nov 2026: [Alpha #2](https://github.com/yungSNAT/Alpha/pull/2): \<img src=\"logo.png\"\> and !\[i\]\(pic.png\)
- 17 Nov 2026: [Alpha #3](https://github.com/yungSNAT/Alpha/pull/3): \<a href=\'docs/x.md\'\>x\</a\>
- 17 Nov 2026: [Alpha #4](https://github.com/yungSNAT/Alpha/pull/4): \[x\]\(\) \[y\]\(#nope\) \[z\]\: q.md
- 17 Nov 2026: [Alpha #5](https://github.com/yungSNAT/Alpha/pull/5): Cost is <span>$</span>a<span>$</span> then <span>$</span>b<span>$</span>
- 17 Nov 2026: [Alpha #6](https://github.com/yungSNAT/Alpha/pull/6): See https<span>:</span>//example.com/x, WWW<span>.</span>example.org, a<span>@</span>b.com, <span>@</span>someone
- 17 Nov 2026: [Alpha #7](https://github.com/yungSNAT/Alpha/pull/7): Pipe \| and \`code\` and \"quotes\"
- 17 Nov 2026: [Alpha #8](https://github.com/yungSNAT/Alpha/pull/8): a b c d"#;
    expect(
        &t,
        &mut stub,
        0,
        "hostile titles are written inert",
        Some(&list(hostile)),
    );
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(
        profile::check::run(&t.0, &mut out, &mut err),
        0,
        "the profile check fails on hostile titles: {}",
        String::from_utf8_lossy(&err)
    );
}

#[test]
fn the_readme_must_take_the_section() {
    let t = Temp::new();
    let mut stub = Stub {
        fixture: results(&[it("Alpha", 1, "2026-11-17T01:00:00Z", "Only one")]),
        ..Stub::default()
    };
    readme(&t, "After.");
    expect(&t, &mut stub, 2, "no end marker fails", None);
    readme(&t, "<!-- activity:end -->\n<!-- activity:end -->");
    expect(&t, &mut stub, 2, "two end markers fail", None);
    t.write("README.md", "<!-- activity:end -->\n- [Alpha](https://github.com/yungSNAT/Alpha)\n<!-- activity:start -->\n");
    expect(&t, &mut stub, 2, "markers out of order fail", None);
    t.write(
        "README.md",
        "<!-- activity:start -->\n<!-- activity:end -->\n",
    );
    expect(&t, &mut stub, 2, "no listed repository fails", None);
}
