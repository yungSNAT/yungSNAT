//! `activity` failures and crowded searches against a stub gh.

mod common;

use common::Temp;
use common::activity::*;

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

    let mut older = vec![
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
    for i in 0..91u32 {
        older.push(it("Gamma", 100 + i, "2026-11-01T00:00:00Z", "Older pad"));
    }
    assert_eq!(recent.len() + older.len(), 100);
    stub.fixture = page(2775, &[recent.clone(), older].concat());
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
        (
            "non-boolean incomplete_results",
            results(&eight).replace(
                r#""incomplete_results":false"#,
                r#""incomplete_results":"false""#,
            ),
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
        if name.starts_with("partial,") {
            assert_eq!(got, 0, "{name}: partial results should remain transient");
            assert!(
                out.contains("::notice::")
                    && out.contains("partial search results: the list could not be confirmed"),
                "{name}: missing partial notice in {out:?}"
            );
        }
        if matches!(
            name,
            "no incomplete_results" | "non-boolean incomplete_results"
        ) {
            assert_eq!(got, 1, "{name}: must fail loudly, not count as transient");
            assert!(
                out.contains("incomplete_results is not a boolean"),
                "{name}: missing error detail in {out:?}"
            );
        }
    }
}

fn crowd_page(total: usize, updated: impl Fn(usize) -> String) -> String {
    let items: Vec<String> = (0..100)
        .map(|i| {
            item(
                "Hidden",
                i as u32,
                "yungSNAT",
                "2026-01-01T00:00:00Z",
                "Crowd",
                Some(&updated(i)),
            )
        })
        .collect();
    page(total, &items)
}

#[test]
fn follow_on_paging_failures_leave_readme_unchanged() {
    let t = Temp::new();
    let cases: [(&str, &str); 5] = [
        ("rate_limit_p2", "HTTP 429"),
        ("incomplete_p2", "partial search results"),
        ("truncated_p2", "partial search page"),
        ("ambiguous_boundary", "ambiguous search boundary"),
        ("budget_exhausted", "search request limit reached"),
    ];
    for (case, needle) in cases {
        readme(&t, END_AFTER);
        let before = t.read("README.md");
        let mut err = Vec::new();
        let mut slice_idx = 0usize;
        let got = profile::activity::run(
            &t.path("README.md"),
            &mut |args| {
                let call = args.join(" ");
                if call.contains("merged:>=") {
                    return profile::GhOutput {
                        ok: true,
                        stdout: results(&[]).into_bytes(),
                        stderr: Vec::new(),
                    };
                }
                let pnum: usize = call
                    .split("-f page=")
                    .nth(1)
                    .map_or(1, |s| s.split_whitespace().next().unwrap().parse().unwrap());
                if case == "rate_limit_p2" && pnum == 2 {
                    return profile::GhOutput {
                        ok: false,
                        stdout: Vec::new(),
                        stderr: b"gh: Too Many Requests (HTTP 429)\n".to_vec(),
                    };
                }
                let body = match case {
                    "incomplete_p2" if pnum == 2 => {
                        crowd_page(150, |_| "2026-12-05T10:00:00Z".into()).replace(
                            r#""incomplete_results":false"#,
                            r#""incomplete_results":true"#,
                        )
                    }
                    "truncated_p2" if pnum == 2 => {
                        page(150, &[it("Hidden", 999, "2026-01-01T00:00:00Z", "Short")])
                    }
                    "ambiguous_boundary" => crowd_page(1500, |_| "2026-12-05T10:00:00Z".into()),
                    "budget_exhausted" => {
                        if pnum == 1 && call.contains("updated:<=") {
                            slice_idx += 1;
                        }
                        let base = NOW - (slice_idx as i64 * 3600) - (pnum as i64 * 100);
                        crowd_page(1500, |i| ts(base - i as i64))
                    }
                    _ => crowd_page(150, |_| "2026-12-05T10:00:00Z".into()),
                };
                profile::GhOutput {
                    ok: true,
                    stdout: body.into_bytes(),
                    stderr: Vec::new(),
                }
            },
            NOW,
            &mut err,
        );
        let out = String::from_utf8_lossy(&err);
        assert_eq!(got, 0, "{case}: expected exit 0, got {got}: {out}");
        assert_eq!(t.read("README.md"), before, "{case}: README changed");
        assert!(
            out.contains("::notice::") && out.contains(needle),
            "{case}: missing {needle:?} in {out:?}"
        );
    }
}

#[test]
fn truncated_page_with_eight_rows_fails_closed() {
    let mut items: Vec<String> = (1..=8)
        .map(|i| {
            it(
                "Alpha",
                70 + i,
                &format!("2026-12-05T{:02}:00:00Z", 15 - i),
                &format!("Row {i}"),
            )
        })
        .collect();
    for i in 0..42u32 {
        items.push(it("Gamma", 200 + i, "2026-11-01T00:00:00Z", "Pad"));
    }
    assert_eq!(items.len(), 50);
    let t = Temp::new();
    readme(&t, END_AFTER);
    let mut stub = Stub {
        fixture: page(150, &items),
        window: Some(results(&[])),
        log: Vec::new(),
    };
    let out = unchanged(
        &t,
        &mut stub,
        "a truncated mid-page with 8 rows newer than floor must fail closed",
    );
    assert!(
        out.contains("::notice::") && out.contains("partial search page"),
        "missing partial search page notice: {out}"
    );
}
