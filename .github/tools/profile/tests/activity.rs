//! `activity` against a stub gh: one case for each case of the shell suite it replaces.

mod common;

use common::{Temp, js, tail_from};
use profile::GhOutput;

/// 6 December 2026, 12:00 UTC: 'yesterday' is 2026-12-05.
const NOW: i64 = 1_796_558_400;

/// Answers the search with `fixture`, or `window` for a 'merged:>=' search
/// when that is set. A fixture 'FAIL <message>' prints the message and
/// fails. Logs each call.
#[derive(Default)]
struct Stub {
    fixture: String,
    window: Option<String>,
    log: Vec<String>,
}

impl Stub {
    fn gh(&mut self, args: &[String]) -> GhOutput {
        let call = args.join(" ");
        self.log.push(call.clone());
        let f = match &self.window {
            Some(w) if call.contains("merged:>=") => w.clone(),
            _ => self.fixture.clone(),
        };
        match f.strip_prefix("FAIL ") {
            Some(message) => GhOutput {
                ok: false,
                stdout: Vec::new(),
                stderr: format!("{}\n", message.trim_end()).into_bytes(),
            },
            None => GhOutput {
                ok: true,
                stdout: f.into_bytes(),
                stderr: Vec::new(),
            },
        }
    }
}

/// One search result; `merged` may be "null"; `updated` defaults to `merged`.
/// Like the real API's, each result carries counts the section must ignore.
fn item(
    repo: &str,
    n: u32,
    login: &str,
    merged: &str,
    title: &str,
    updated: Option<&str>,
) -> String {
    let updated = updated.unwrap_or(if merged == "null" {
        "2026-12-06T00:00:00Z"
    } else {
        merged
    });
    let merged = if merged == "null" {
        "null".to_string()
    } else {
        js(merged)
    };
    format!(
        r#"{{"number":{n},"title":{},"comments":7,"reactions":{{"total_count":3}},"user":{{"login":{}}},"updated_at":{},"repository_url":"https://api.github.com/repos/yungSNAT/{repo}","pull_request":{{"merged_at":{merged}}}}}"#,
        js(title),
        js(login),
        js(updated)
    )
}

fn it(repo: &str, n: u32, merged: &str, title: &str) -> String {
    item(repo, n, "yungSNAT", merged, title, None)
}

fn page(total: usize, items: &[String]) -> String {
    format!(
        r#"{{"total_count":{total},"incomplete_results":false,"items":[{}]}}"#,
        items.join(",")
    )
}

fn results(items: &[String]) -> String {
    page(items.len(), items)
}

fn readme(t: &Temp, after_list: &str) {
    t.write(
        "README.md",
        format!(
            "# Profile\n\n- [Alpha](https://github.com/yungSNAT/Alpha): a tool.\n- [Beta_Two](https://github.com/yungSNAT/Beta_Two): another tool.\n- [Old_One](https://github.com/yungSNAT/Old_One): kept for history (archived).\n\n<!-- releases:start -->\n<!-- releases:end -->\n\n## Recent work\n\nRecent work.\n<!-- activity:start -->\n- stale line\n{after_list}\n"
        ),
    );
}

const END_AFTER: &str = "<!-- activity:end -->\nAfter.";

fn list(rows: &str) -> String {
    format!("Recent work.\n<!-- activity:start -->\n{rows}\n<!-- activity:end -->\nAfter.")
}

/// Runs `activity` and checks its exit status; a failure must leave the
/// README unchanged; with `want`, checks the README from the intro line on.
fn expect(t: &Temp, stub: &mut Stub, code: u8, name: &str, want: Option<&str>) -> String {
    let before = t.read("README.md");
    let mut err = Vec::new();
    let got = profile::activity::run(
        &t.path("README.md"),
        &mut |a: &[String]| stub.gh(a),
        NOW,
        &mut err,
    );
    let printed = String::from_utf8_lossy(&err).into_owned();
    assert_eq!(got, code, "{name}: {printed}");
    let after = t.read("README.md");
    if code != 0 {
        assert_eq!(after, before, "{name}: the README changed");
    }
    if let Some(want) = want {
        assert_eq!(tail_from(&after, "Recent work."), want, "{name}");
    }
    printed
}

/// The run must exit 0 and leave the README byte for byte as it was.
fn unchanged(t: &Temp, stub: &mut Stub, name: &str) -> String {
    let before = t.read("README.md");
    let out = expect(t, stub, 0, name, None);
    assert_eq!(t.read("README.md"), before, "{name}: the README changed");
    out
}

fn expect_warning(t: &Temp, stub: &mut Stub, name: &str) {
    let out = expect(t, stub, 1, name, None);
    assert!(
        out.contains("::warning::Could not list recent merged pull requests"),
        "{name}: no warning: {out}"
    );
}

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

/// The search sorts by update time, not merge time, so recently updated
/// older pull requests can fill its 100 results. Merges since yesterday are
/// searched first; all merges only when fewer than 8 are that recent, and
/// then a row is trusted only if it merged after the least recently updated result.
#[test]
fn crowded_searches() {
    let recent: Vec<String> = (1..=5)
        .map(|i| {
            it(
                "Alpha",
                20 + i,
                &format!("2026-12-05T{:02}:00:00Z", 15 - i),
                &format!("Recent {i}"),
            )
        })
        .collect();
    let crowded: Vec<String> = (1..=3)
        .map(|i| {
            item(
                "Alpha",
                30 + i,
                "yungSNAT",
                &format!("2026-01-0{}T00:00:00Z", 4 - i),
                &format!("Old {i}"),
                Some("2026-12-05T09:00:00Z"),
            )
        })
        .collect();
    let rows5: String = (1..=5).map(|i| format!("- 5 Dec 2026: [Alpha #{n}](https://github.com/yungSNAT/Alpha/pull/{n}): Recent {i}\n", n = 20 + i)).collect();
    let full = page(2775, &[recent.clone(), crowded.clone()].concat());
    let t = Temp::new();

    let mut window = recent.clone();
    for (n, m, title) in [
        (26, "09:30", "Recent 6"),
        (27, "09:20", "Recent 7"),
        (28, "09:10", "Recent 8"),
    ] {
        window.push(it("Alpha", n, &format!("2026-12-05T{m}:00Z"), title));
    }
    let mut stub = Stub {
        fixture: full.clone(),
        window: Some(results(&window)),
        log: Vec::new(),
    };
    readme(&t, END_AFTER);
    let more: String = (6..=8).map(|i| format!("- 5 Dec 2026: [Alpha #{n}](https://github.com/yungSNAT/Alpha/pull/{n}): Recent {i}\n", n = 20 + i)).collect();
    expect(
        &t,
        &mut stub,
        0,
        "old pull requests updated recently cannot crowd out merges since yesterday",
        Some(&list(format!("{rows5}{more}").trim_end())),
    );
    assert_eq!(
        stub.log.len(),
        1,
        "merges since yesterday needed a second call"
    );

    let mut stub = Stub {
        fixture: full,
        window: Some(results(&recent)),
        log: Vec::new(),
    };
    readme(&t, END_AFTER);
    let out = unchanged(
        &t,
        &mut stub,
        "with fewer than 8 recent merges, a crowded search leaves the README unchanged",
    );
    assert!(
        out.contains("::notice::") && out.contains("could not be confirmed"),
        "a crowded search is not logged: {out}"
    );

    let older = [
        it("Alpha", 41, "2026-12-03T00:00:00Z", "Older 1"),
        it("Alpha", 42, "2026-12-02T00:00:00Z", "Older 2"),
        it("Alpha", 43, "2026-12-01T00:00:00Z", "Older 3"),
        it(
            "Gamma",
            44,
            "2026-11-01T00:00:00Z",
            "Least recently updated",
        ),
    ];
    stub.fixture = page(2775, &[recent.clone(), older.to_vec()].concat());
    stub.log.clear();
    let older_rows = "- 3 Dec 2026: [Alpha #41](https://github.com/yungSNAT/Alpha/pull/41): Older 1\n- 2 Dec 2026: [Alpha #42](https://github.com/yungSNAT/Alpha/pull/42): Older 2\n- 1 Dec 2026: [Alpha #43](https://github.com/yungSNAT/Alpha/pull/43): Older 3";
    expect(
        &t,
        &mut stub,
        0,
        "with fewer than 8 recent merges, all merges fill the list when the search proves it",
        Some(&list(&format!("{rows5}{older_rows}"))),
    );
    assert_eq!(
        stub.log.len(),
        2,
        "fewer than 8 recent merges did not search all merges"
    );
}

#[test]
fn failures_leave_the_readme() {
    let t = Temp::new();
    readme(&t, END_AFTER);
    let mut stub = Stub::default();
    for error in [
        "gh: Server Error (HTTP 500)",
        "gh: API rate limit exceeded for installation ID 1. (HTTP 403)",
        "gh: Too Many Requests (HTTP 429)",
        "error connecting to api.github.com",
        "net/http: TLS handshake timeout",
    ] {
        stub.fixture = format!("FAIL {error}\n");
        let out = unchanged(&t, &mut stub, &format!("transient: {error}"));
        assert!(
            out.contains("::notice::Could not list recent merged pull requests"),
            "{error} is not logged"
        );
    }
    for error in [
        "gh: Bad credentials (HTTP 401)",
        "gh: Resource not accessible by integration (HTTP 403)",
        "gh: Validation Failed (HTTP 422)",
    ] {
        stub.fixture = format!("FAIL {error}\n");
        expect_warning(&t, &mut stub, &format!("permanent: {error}"));
    }
    let bad_date = page(
        1,
        &[item(
            "Alpha",
            1,
            "yungSNAT",
            "not-a-date",
            "x",
            Some("2026-12-05T00:00:00Z"),
        )],
    );
    let unlisted = results(&[it("Hidden", 1, "2026-12-05T01:00:00Z", "Unlisted only")]);
    for (fixture, name) in [
        ("not json\n".to_string(), "a response that is not JSON"),
        (
            "{\"items\":[]}\n".to_string(),
            "a response without a total count",
        ),
        (bad_date, "a merge date that does not parse"),
        (unlisted, "no pull request of a listed repository"),
        (results(&[]), "no results"),
        (String::new(), "an empty answer"),
    ] {
        stub.fixture = fixture;
        expect_warning(&t, &mut stub, name);
    }
    // The last search decides: a server error on the first and a refusal on
    // the second is a permanent failure.
    stub.window = Some("FAIL gh: Server Error (HTTP 500)".into());
    stub.fixture = "FAIL gh: Bad credentials (HTTP 401)".into();
    expect_warning(&t, &mut stub, "a server error then a refusal");
}

/// Any answer that is not a complete, well-formed list that proves its rows
/// leaves the README byte for byte as it was, on every branch of the write
/// rule. A partial answer (incomplete_results true, as after a search
/// timeout) proves nothing, so it is refused even when its rows would pass.
#[test]
fn answers_that_prove_nothing_leave_the_readme() {
    let partial = |s: String| {
        s.replace(
            r#""incomplete_results":false"#,
            r#""incomplete_results":true"#,
        )
    };
    let eight: Vec<String> = (1..=8)
        .map(|i| {
            it(
                "Alpha",
                50 + i,
                &format!("2026-12-05T0{}:00:00Z", 9 - i),
                &format!("Row {i}"),
            )
        })
        .collect();
    let recent: Vec<String> = (1..=5)
        .map(|i| {
            it(
                "Alpha",
                20 + i,
                &format!("2026-12-05T{:02}:00:00Z", 15 - i),
                &format!("Recent {i}"),
            )
        })
        .collect();
    let crowded: Vec<String> = (1..=3)
        .map(|i| {
            item(
                "Alpha",
                30 + i,
                "yungSNAT",
                &format!("2026-01-0{}T00:00:00Z", 4 - i),
                &format!("Old {i}"),
                Some("2026-12-05T09:00:00Z"),
            )
        })
        .collect();
    let mut least = eight.clone();
    least.push(it(
        "Gamma",
        60,
        "2026-11-01T00:00:00Z",
        "Least recently updated",
    ));
    let mut bad = vec![
        ("partial, every match returned", partial(results(&eight))),
        (
            "partial, the 8th row after the least recently updated",
            partial(page(2775, &least)),
        ),
        (
            "partial, fewer than 8 with every match returned",
            partial(results(&eight[..3])),
        ),
        (
            "no incomplete_results",
            results(&eight).replace(r#""incomplete_results":false,"#, ""),
        ),
        ("unproven", page(2775, &[recent, crowded].concat())),
        (
            "only unlisted",
            results(&[it("Hidden", 1, "2026-12-05T01:00:00Z", "Unlisted only")]),
        ),
        ("no results", results(&[])),
        (
            "a count that is not a number",
            r#"{"total_count":"many","incomplete_results":false,"items":[]}"#.to_string(),
        ),
    ];
    for answer in [
        "",
        "null",
        "{}",
        "[]",
        "not json",
        r#"{"items":[]}"#,
        "FAIL gh: Bad credentials (HTTP 401)",
        "FAIL gh: Server Error (HTTP 500)",
    ] {
        bad.push(("an answer", answer.to_string()));
    }
    let t = Temp::new();
    for (name, fixture) in bad {
        let mut stub = Stub {
            fixture: fixture.clone(),
            ..Stub::default()
        };
        readme(&t, END_AFTER);
        let before = t.read("README.md");
        let mut err = Vec::new();
        let got = profile::activity::run(
            &t.path("README.md"),
            &mut |a: &[String]| stub.gh(a),
            NOW,
            &mut err,
        );
        let out = String::from_utf8_lossy(&err);
        assert_eq!(
            t.read("README.md"),
            before,
            "{name} {fixture:?}: the README changed"
        );
        assert!(
            (got == 0 && out.contains("::notice::")) || (got == 1 && out.contains("::warning::")),
            "{name} {fixture:?}: exit {got} without its notice or warning"
        );
    }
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
