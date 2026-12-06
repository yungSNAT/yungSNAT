use std::io::Write;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let env = |name: &str| std::env::var(name).ok();
    let mut out = std::io::stdout();
    let mut err = std::io::stderr();
    let code = profile::run(
        &args,
        &env,
        now,
        &mut profile::system_gh,
        &mut out,
        &mut err,
    );
    out.flush().ok();
    ExitCode::from(code)
}
