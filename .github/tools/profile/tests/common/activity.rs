use super::{Temp, js, tail_from};
use profile::GhOutput;

/// 6 December 2026, 12:00 UTC: 'yesterday' is 2026-12-05.
pub const NOW: i64 = 1_796_558_400;

/// Answers the search with `fixture`, or `window` for a 'merged:>=' search
/// when that is set. A fixture 'FAIL <message>' prints the message and
/// fails. Logs each call.
#[derive(Default)]
pub struct Stub {
    pub fixture: String,
    pub window: Option<String>,
    pub log: Vec<String>,
}

impl Stub {
    pub fn gh(&mut self, args: &[String]) -> GhOutput {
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
pub fn item(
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

pub fn it(repo: &str, n: u32, merged: &str, title: &str) -> String {
    item(repo, n, "yungSNAT", merged, title, None)
}

pub fn page(total: usize, items: &[String]) -> String {
    format!(
        r#"{{"total_count":{total},"incomplete_results":false,"items":[{}]}}"#,
        items.join(",")
    )
}

pub fn results(items: &[String]) -> String {
    page(items.len(), items)
}

pub fn readme(t: &Temp, after_list: &str) {
    t.write(
        "README.md",
        format!(
            "# Profile\n\n- [Alpha](https://github.com/yungSNAT/Alpha): a tool.\n- [Beta_Two](https://github.com/yungSNAT/Beta_Two): another tool.\n- [Old_One](https://github.com/yungSNAT/Old_One): kept for history (archived).\n\n<!-- releases:start -->\n<!-- releases:end -->\n\n## Recent work\n\nRecent work.\n<!-- activity:start -->\n- stale line\n{after_list}\n"
        ),
    );
}

pub const END_AFTER: &str = "<!-- activity:end -->\nAfter.";

pub fn list(rows: &str) -> String {
    format!("Recent work.\n<!-- activity:start -->\n{rows}\n<!-- activity:end -->\nAfter.")
}

/// Runs `activity` and checks its exit status; a failure must leave the
/// README unchanged; with `want`, checks the README from the intro line on.
pub fn expect(t: &Temp, stub: &mut Stub, code: u8, name: &str, want: Option<&str>) -> String {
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
pub fn unchanged(t: &Temp, stub: &mut Stub, name: &str) -> String {
    let before = t.read("README.md");
    let out = expect(t, stub, 0, name, None);
    assert_eq!(t.read("README.md"), before, "{name}: the README changed");
    out
}

pub fn expect_warning(t: &Temp, stub: &mut Stub, name: &str) {
    let out = expect(t, stub, 1, name, None);
    assert!(
        out.contains("::warning::Could not list recent merged pull requests"),
        "{name}: no warning: {out}"
    );
}

pub fn ts(secs: i64) -> String {
    let (y, m, d) = profile::civil(secs);
    let tod = secs.rem_euclid(86400);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        tod / 3600,
        (tod % 3600) / 60,
        tod % 60
    )
}
