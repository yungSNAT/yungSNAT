//! A small JSON reader for `gh api` answers. Hand-written so the scheduled
//! workflows build the crate in seconds.

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(Vec<(String, Value)>),
}

impl Value {
    /// A member of an object (the last of duplicate keys, as jq reads them);
    /// `Null` for anything else.
    pub fn get(&self, key: &str) -> &Value {
        match self {
            Value::Obj(members) => members
                .iter()
                .rev()
                .find(|(k, _)| k == key)
                .map_or(&Value::Null, |(_, v)| v),
            _ => &Value::Null,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }
}

/// Parses one JSON value, allowing surrounding whitespace.
pub fn parse(text: &[u8]) -> Result<Value, String> {
    let mut p = Parser {
        b: text,
        i: 0,
        depth: 0,
    };
    let v = p.value()?;
    p.ws();
    if p.i == p.b.len() {
        Ok(v)
    } else {
        Err(p.fail("unexpected text after the value"))
    }
}

/// Deeper nesting is refused rather than allowed to overflow the stack.
const MAX_DEPTH: usize = 128;

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
    depth: usize,
}

impl Parser<'_> {
    fn fail(&self, what: &str) -> String {
        format!("invalid JSON at byte {}: {what}", self.i)
    }

    fn ws(&mut self) {
        while matches!(self.b.get(self.i), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.i += 1;
        }
    }

    fn eat(&mut self, lit: &[u8]) -> bool {
        let found = self.b[self.i..].starts_with(lit);
        if found {
            self.i += lit.len();
        }
        found
    }

    fn value(&mut self) -> Result<Value, String> {
        self.ws();
        match self.b.get(self.i) {
            Some(&open @ (b'{' | b'[')) => {
                if self.depth == MAX_DEPTH {
                    return Err(self.fail("nested too deeply"));
                }
                self.depth += 1;
                let v = if open == b'{' {
                    self.object()
                } else {
                    self.array()
                };
                self.depth -= 1;
                v
            }
            Some(b'"') => self.string().map(Value::Str),
            _ if self.eat(b"null") => Ok(Value::Null),
            _ if self.eat(b"true") => Ok(Value::Bool(true)),
            _ if self.eat(b"false") => Ok(Value::Bool(false)),
            _ => self.number(),
        }
    }

    fn object(&mut self) -> Result<Value, String> {
        self.i += 1;
        let mut members = Vec::new();
        self.ws();
        if self.eat(b"}") {
            return Ok(Value::Obj(members));
        }
        loop {
            self.ws();
            if self.b.get(self.i) != Some(&b'"') {
                return Err(self.fail("expected a key"));
            }
            let key = self.string()?;
            self.ws();
            if !self.eat(b":") {
                return Err(self.fail("expected ':'"));
            }
            members.push((key, self.value()?));
            self.ws();
            if self.eat(b"}") {
                return Ok(Value::Obj(members));
            }
            if !self.eat(b",") {
                return Err(self.fail("expected ',' or '}'"));
            }
        }
    }

    fn array(&mut self) -> Result<Value, String> {
        self.i += 1;
        let mut items = Vec::new();
        self.ws();
        if self.eat(b"]") {
            return Ok(Value::Arr(items));
        }
        loop {
            items.push(self.value()?);
            self.ws();
            if self.eat(b"]") {
                return Ok(Value::Arr(items));
            }
            if !self.eat(b",") {
                return Err(self.fail("expected ',' or ']'"));
            }
        }
    }

    fn number(&mut self) -> Result<Value, String> {
        let start = self.i;
        while matches!(
            self.b.get(self.i),
            Some(b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        ) {
            self.i += 1;
        }
        let text = std::str::from_utf8(&self.b[start..self.i]).unwrap_or_default();
        let ok = text.starts_with(|c: char| c == '-' || c.is_ascii_digit());
        match text.parse::<f64>() {
            Ok(n) if ok => Ok(Value::Num(n)),
            _ => Err(self.fail("expected a value")),
        }
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let digits = self
            .b
            .get(self.i..self.i + 4)
            .and_then(|h| std::str::from_utf8(h).ok());
        let n = digits
            .and_then(|h| u32::from_str_radix(h, 16).ok())
            .ok_or_else(|| self.fail("bad \\u escape"))?;
        self.i += 4;
        Ok(n)
    }

    fn string(&mut self) -> Result<String, String> {
        self.i += 1;
        let mut out = Vec::new();
        loop {
            let Some(&c) = self.b.get(self.i) else {
                return Err(self.fail("unterminated string"));
            };
            self.i += 1;
            match c {
                b'"' => {
                    return String::from_utf8(out).map_err(|_| self.fail("string is not UTF-8"));
                }
                b'\\' => {
                    let e = self.b.get(self.i).copied().unwrap_or(b'?');
                    self.i += 1;
                    let ch = match e {
                        b'"' | b'\\' | b'/' => e as char,
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => self.unicode()?,
                        _ => return Err(self.fail("bad escape")),
                    };
                    out.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
                }
                _ => out.push(c),
            }
        }
    }

    /// A \u escape; a lone surrogate becomes U+FFFD, as jq reads it.
    fn unicode(&mut self) -> Result<char, String> {
        let hi = self.hex4()?;
        if (0xD800..0xDC00).contains(&hi) && self.b[self.i..].starts_with(b"\\u") {
            let save = self.i;
            self.i += 2;
            let lo = self.hex4()?;
            if (0xDC00..0xE000).contains(&lo) {
                return Ok(
                    char::from_u32(0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00))
                        .unwrap_or('\u{fffd}'),
                );
            }
            self.i = save;
        }
        Ok(char::from_u32(hi).unwrap_or('\u{fffd}'))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_kind_of_value() {
        let v = parse(br#" {"a": [1, -2.5e1, true, false, null], "s": "q\"\\\/\b\f\n\r\t\u00e9\ud83d\ude00\ud800x", "a2": {}, "e": [], "a": 3} "#).unwrap();
        assert_eq!(v.get("a"), &Value::Num(3.0));
        assert_eq!(
            v.get("s").as_str(),
            Some("q\"\\/\u{8}\u{c}\n\r\té😀\u{fffd}x")
        );
        assert_eq!(v.get("a2"), &Value::Obj(vec![]));
        assert_eq!(v.get("e"), &Value::Arr(vec![]));
        assert_eq!(v.get("missing"), &Value::Null);
        assert_eq!(Value::Arr(vec![]).get("a"), &Value::Null);
        assert_eq!(Value::Null.as_str(), None);
        assert_eq!(
            parse(b"[1,[true]]").unwrap(),
            Value::Arr(vec![Value::Num(1.0), Value::Arr(vec![Value::Bool(true)])])
        );
        assert_eq!(
            parse(br#""\ud800\u0041""#).unwrap().as_str(),
            Some("\u{fffd}A")
        );
    }

    #[test]
    fn caps_nesting_at_128() {
        let nested = |open: &str, close: &str, n: usize| open.repeat(n) + &close.repeat(n);
        assert!(parse(nested("[", "]", 128).as_bytes()).is_ok());
        assert!(parse(nested("{\"a\":", "}", 127).replace(":}", ":{}}").as_bytes()).is_ok());
        assert_eq!(
            parse(nested("[", "]", 129).as_bytes()).unwrap_err(),
            "invalid JSON at byte 128: nested too deeply"
        );
        assert_eq!(
            parse(nested("{\"a\":", "}", 129).as_bytes()).unwrap_err(),
            "invalid JSON at byte 640: nested too deeply"
        );
        assert!(parse(nested("[", "]", 1_000_000).as_bytes()).is_err());
    }

    #[test]
    fn refuses_what_is_not_json() {
        for bad in [
            &b""[..],
            b"not json",
            b"{1:2}",
            b"{\"a\" 1}",
            b"{\"a\":1 2}",
            b"[1 2]",
            b"\"abc",
            b"\"\\x\"",
            b"\"\\u12\"",
            b"\"\xff\"",
            b"1 2",
            b"+1",
            b"[",
            b"-",
        ] {
            assert!(parse(bad).is_err(), "{}", String::from_utf8_lossy(bad));
        }
        assert_eq!(
            parse(b"x").unwrap_err(),
            "invalid JSON at byte 0: expected a value"
        );
    }
}
