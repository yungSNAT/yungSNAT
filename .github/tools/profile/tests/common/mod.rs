#![allow(dead_code)]

pub mod activity;
pub mod site;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A fresh directory, removed when dropped.
pub struct Temp(pub PathBuf);

impl Temp {
    pub fn new() -> Temp {
        static N: AtomicUsize = AtomicUsize::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("profile-test-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Temp(dir)
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    pub fn write(&self, name: &str, text: impl AsRef<[u8]>) {
        let p = self.path(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    pub fn append(&self, name: &str, text: &str) {
        let mut old = self.read(name);
        old.push_str(text);
        self.write(name, old);
    }

    pub fn read(&self, name: &str) -> String {
        String::from_utf8(std::fs::read(self.path(name)).unwrap()).unwrap()
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The text from the first line starting with `from`, without trailing
/// newlines, as `$(sed -n '/^from/,$p')` gives it.
pub fn tail_from(text: &str, from: &str) -> String {
    let start = if text.starts_with(from) {
        0
    } else {
        text.find(&format!("\n{from}"))
            .map_or(text.len(), |i| i + 1)
    };
    text[start..].trim_end_matches('\n').to_string()
}

/// A JSON string literal.
pub fn js(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn output(code: u8, err: &[u8]) -> String {
    format!("exit {code}: {}", String::from_utf8_lossy(err))
}

pub fn exists(p: &Path) -> bool {
    p.exists()
}
