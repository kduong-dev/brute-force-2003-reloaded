//! A small JSON reader and writer for the demo's own files (#188: bf_play's map files,
//! play_editor_maps.rs). Not a game format: the game has no editor and no map files of its own.
//!
//! The crate has no JSON library, and the map file needs two things one would have to be told
//! about: a float written and read back is the same f32 to the bit (a map saved and loaded draws
//! the same frames), and what a reader doesn't know is passed over, not refused (the file grows
//! with later tickets). So:
//!
//!  - **Numbers keep their text** (`Value::Number`). A float is written as Rust's `{}` writes an
//!    f32, the shortest decimal that reads back as the same f32, and read by parsing that text as
//!    an f32 (`Value::f32`), never through an f64 (rounding twice can land one ulp off). A value
//!    that isn't finite is written as `null`.
//!  - **Objects keep their members in order** (`Value::Object`), so a file is written in the order
//!    it was made and `get` finds a member by name; members nobody asks for are simply never read.
//!  - **The layout** (`write`): an object's members one to a line, but an object or array of plain
//!    values written on one line where it fits (`ONE_LINE`); an array of plain values (a row of a
//!    ground's heights) always on one line. Two spaces an indent, a newline at the end.
//!  - **The reader** (`parse`) takes RFC 8259 JSON (a UTF-8 byte-order mark before it is skipped):
//!    it says what's wrong and where (line and column, from 1) and refuses nesting deeper than
//!    MAX_DEPTH, so a broken or hostile file is an error, never a crash.

use std::fmt;

/// How deep arrays and objects may nest before a file is refused (a map file nests four deep: the
/// ground, its paint, a layer, its rows). The demo's.
pub const MAX_DEPTH: usize = 64;

/// How long (characters) an object or array of plain values may be to be written on one line;
/// an array of numbers is one line whatever its length. The demo's.
const ONE_LINE: usize = 100;

/// A JSON value (see the module's notes).
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    /// a number, as its text (checked against JSON's grammar when read)
    Number(String),
    String(String),
    Array(Vec<Value>),
    /// an object's members, in their order (two of a name: `get` finds the first)
    Object(Vec<(String, Value)>),
}

impl Value {
    /// An f32 as a number: its shortest text that reads back as itself; `null` if it isn't finite.
    pub fn f32(x: f32) -> Value {
        if x.is_finite() { Value::Number(format!("{x}")) } else { Value::Null }
    }

    /// An unsigned integer as a number.
    pub fn uint(x: u64) -> Value {
        Value::Number(x.to_string())
    }

    /// A string.
    pub fn text(s: impl Into<String>) -> Value {
        Value::String(s.into())
    }

    /// An object of these members, in this order.
    pub fn object(members: Vec<(&str, Value)>) -> Value {
        Value::Object(members.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }

    /// Member `key` of an object (the first of that name); None for a missing member or a value
    /// that isn't an object.
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Object(m) => m.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// Member `key` of an object (the first of that name) to change in place; None as for `get`.
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        match self {
            Value::Object(m) => m.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The members of an object.
    pub fn members(&self) -> Option<&[(String, Value)]> {
        match self {
            Value::Object(m) => Some(m),
            _ => None,
        }
    }

    /// The items of an array.
    pub fn items(&self) -> Option<&[Value]> {
        match self {
            Value::Array(a) => Some(a),
            _ => None,
        }
    }

    /// A string's text.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(s) => Some(s),
            _ => None,
        }
    }

    /// A boolean.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// A number read as an f32 from its text (the same f32 `Value::f32` wrote); None if it isn't a
    /// number or is too big for an f32 (it would read as infinite).
    pub fn as_f32(&self) -> Option<f32> {
        match self {
            Value::Number(t) => t.parse::<f32>().ok().filter(|x| x.is_finite()),
            _ => None,
        }
    }

    /// A number read as a u32 (an integer, written without a fraction or an exponent).
    pub fn as_u32(&self) -> Option<u32> {
        match self {
            Value::Number(t) => t.parse::<u32>().ok(),
            _ => None,
        }
    }

    /// Whether it's `null`.
    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }

    /// Whether it's a plain value: not an array or an object.
    fn plain(&self) -> bool {
        !matches!(self, Value::Array(_) | Value::Object(_))
    }
}

/// What's wrong with a text that isn't JSON, and where: the line and the column (characters), from 1.
#[derive(Clone, Debug, PartialEq)]
pub struct Error {
    pub line: usize,
    pub column: usize,
    pub what: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at line {}, column {}", self.what, self.line, self.column)
    }
}

impl std::error::Error for Error {}

/// Reads a JSON text (see the module's notes).
pub fn parse(text: &str) -> Result<Value, Error> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut p = Parser { s: text.as_bytes(), at: 0, text };
    p.space();
    let v = p.value(0)?;
    p.space();
    if p.at < p.s.len() {
        return Err(p.error("more after the end of the value"));
    }
    Ok(v)
}

/// The reader's state: the text and where it is in it (a byte offset).
struct Parser<'a> {
    s: &'a [u8],
    at: usize,
    text: &'a str,
}

impl Parser<'_> {
    /// An error here: its line and column worked out from the text before it. The place is taken
    /// back to the start of the character it's in: the reader steps a byte at a time, and an escape
    /// of a character past ASCII (`"\é"`) is refused one byte into it (#188's review: slicing the
    /// text there panicked, and the maps' listing reads each map file's first bytes as each map starts).
    fn error(&self, what: &str) -> Error {
        let mut at = self.at.min(self.text.len());
        while !self.text.is_char_boundary(at) {
            at -= 1;
        }
        let before = &self.text[..at];
        let line = before.matches('\n').count() + 1;
        let column = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
        Error { line, column, what: what.to_string() }
    }

    /// Past the white space (space, tab, line feed, carriage return).
    fn space(&mut self) {
        while self.at < self.s.len() && matches!(self.s[self.at], b' ' | b'\t' | b'\n' | b'\r') {
            self.at += 1;
        }
    }

    /// The next byte, if any.
    fn peek(&self) -> Option<u8> {
        self.s.get(self.at).copied()
    }

    /// A value at nesting depth `depth`.
    fn value(&mut self, depth: usize) -> Result<Value, Error> {
        if depth > MAX_DEPTH {
            return Err(self.error(&format!("nested more than {MAX_DEPTH} deep")));
        }
        match self.peek() {
            None => Err(self.error("the text ends where a value should be")),
            Some(b'{') => self.object(depth),
            Some(b'[') => self.array(depth),
            Some(b'"') => self.string().map(Value::String),
            Some(b't') => self.word("true", Value::Bool(true)),
            Some(b'f') => self.word("false", Value::Bool(false)),
            Some(b'n') => self.word("null", Value::Null),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(_) => Err(self.error("not a value")),
        }
    }

    /// `true`, `false` or `null`.
    fn word(&mut self, w: &str, v: Value) -> Result<Value, Error> {
        if self.s[self.at..].starts_with(w.as_bytes()) {
            self.at += w.len();
            Ok(v)
        } else {
            Err(self.error("not a value"))
        }
    }

    /// A number, by JSON's grammar: `-`, an integer part with no leading zero, an optional
    /// fraction and an optional exponent. Its text is kept.
    fn number(&mut self) -> Result<Value, Error> {
        let start = self.at;
        let digits = |p: &mut Parser| -> usize {
            let from = p.at;
            while p.peek().is_some_and(|c| c.is_ascii_digit()) {
                p.at += 1;
            }
            p.at - from
        };
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        match self.peek() {
            Some(b'0') => self.at += 1,
            Some(b'1'..=b'9') => {
                digits(self);
            }
            _ => return Err(self.error("a number without digits")),
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            if digits(self) == 0 {
                return Err(self.error("a number's fraction without digits"));
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            if digits(self) == 0 {
                return Err(self.error("a number's exponent without digits"));
            }
        }
        Ok(Value::Number(self.text[start..self.at].to_string()))
    }

    /// Four hex digits of a `\u` escape (no sign: `from_str_radix` would take one).
    fn hex4(&mut self) -> Result<u32, Error> {
        let digits = self.s.get(self.at..self.at + 4).filter(|d| d.iter().all(u8::is_ascii_hexdigit))
            .and_then(|d| std::str::from_utf8(d).ok()).and_then(|d| u32::from_str_radix(d, 16).ok());
        match digits {
            Some(n) => {
                self.at += 4;
                Ok(n)
            }
            None => Err(self.error("a \\u escape without four hex digits")),
        }
    }

    /// A string: its escapes made into what they stand for (a `\u` pair of surrogates into its
    /// character); a control character in it, or a surrogate alone, is an error.
    fn string(&mut self) -> Result<String, Error> {
        self.at += 1;
        let mut out = String::new();
        loop {
            let run = self.at;
            while self.peek().is_some_and(|c| c != b'"' && c != b'\\' && c >= 0x20) {
                self.at += 1;
            }
            out.push_str(&self.text[run..self.at]);
            match self.peek() {
                None => return Err(self.error("a string that doesn't end")),
                Some(b'"') => {
                    self.at += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.at += 1;
                    let Some(c) = self.peek() else { return Err(self.error("a string that doesn't end")) };
                    // (an escape is an ASCII letter or sign: one past ASCII is refused where it starts)
                    if !c.is_ascii() {
                        return Err(self.error("an escape JSON hasn't"));
                    }
                    self.at += 1;
                    match c {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hi = self.hex4()?;
                            let code = if (0xD800..0xDC00).contains(&hi) {
                                if !self.s[self.at..].starts_with(b"\\u") {
                                    return Err(self.error("a surrogate without its pair"));
                                }
                                self.at += 2;
                                let lo = self.hex4()?;
                                if !(0xDC00..0xE000).contains(&lo) {
                                    return Err(self.error("a surrogate without its pair"));
                                }
                                0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                            } else {
                                hi
                            };
                            match char::from_u32(code) {
                                Some(ch) => out.push(ch),
                                None => return Err(self.error("a surrogate without its pair")),
                            }
                        }
                        _ => return Err(self.error("an escape JSON hasn't")),
                    }
                }
                Some(_) => return Err(self.error("a control character in a string")),
            }
        }
    }

    /// An array.
    fn array(&mut self, depth: usize) -> Result<Value, Error> {
        self.at += 1;
        let mut items = vec![];
        self.space();
        if self.peek() == Some(b']') {
            self.at += 1;
            return Ok(Value::Array(items));
        }
        loop {
            self.space();
            items.push(self.value(depth + 1)?);
            self.space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b']') => {
                    self.at += 1;
                    return Ok(Value::Array(items));
                }
                _ => return Err(self.error("an array's items need a comma between them and a ] after them")),
            }
        }
    }

    /// An object.
    fn object(&mut self, depth: usize) -> Result<Value, Error> {
        self.at += 1;
        let mut members = vec![];
        self.space();
        if self.peek() == Some(b'}') {
            self.at += 1;
            return Ok(Value::Object(members));
        }
        loop {
            self.space();
            if self.peek() != Some(b'"') {
                return Err(self.error("an object's member needs a name in quotes"));
            }
            let key = self.string()?;
            self.space();
            if self.peek() != Some(b':') {
                return Err(self.error("a member's name needs a : after it"));
            }
            self.at += 1;
            self.space();
            let v = self.value(depth + 1)?;
            members.push((key, v));
            self.space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b'}') => {
                    self.at += 1;
                    return Ok(Value::Object(members));
                }
                _ => return Err(self.error("an object's members need a comma between them and a } after them")),
            }
        }
    }
}

/// A value as a JSON text, laid out as the module's notes say, with a newline at the end.
pub fn write(value: &Value) -> String {
    let mut out = String::new();
    put(&mut out, value, 0);
    out.push('\n');
    out
}

/// A string in quotes, with `"`, `\` and the control characters escaped.
fn quote(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// A value on one line, as `put` writes the plain ones.
fn inline(value: &Value) -> String {
    let mut out = String::new();
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(t) => out.push_str(t),
        Value::String(s) => quote(&mut out, s),
        Value::Array(a) => {
            out.push('[');
            for (i, v) in a.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(&inline(v));
            }
            out.push(']');
        }
        Value::Object(m) if m.is_empty() => out.push_str("{}"),
        Value::Object(m) => {
            out.push_str("{ ");
            for (i, (k, v)) in m.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                quote(&mut out, k);
                out.push_str(": ");
                out.push_str(&inline(v));
            }
            out.push_str(" }");
        }
    }
    out
}

/// Whether a value goes on one line: a plain value; an array of plain values (any length when they
/// are all numbers); an object whose members are plain values or arrays of them, if it fits ONE_LINE.
fn one_line(value: &Value) -> bool {
    match value {
        Value::Array(a) if a.iter().all(|v| matches!(v, Value::Number(_))) => true,
        Value::Array(a) => a.iter().all(Value::plain) && inline(value).len() <= ONE_LINE,
        Value::Object(m) => m.iter().all(|(_, v)| v.plain() || v.items().is_some_and(|a| a.iter().all(Value::plain)))
            && inline(value).len() <= ONE_LINE,
        _ => true,
    }
}

/// Writes a value at indent `depth` (its first line's indent is the caller's).
fn put(out: &mut String, value: &Value, depth: usize) {
    if one_line(value) {
        out.push_str(&inline(value));
        return;
    }
    let pad = "  ".repeat(depth + 1);
    match value {
        Value::Array(a) => {
            out.push_str("[\n");
            for (i, v) in a.iter().enumerate() {
                out.push_str(&pad);
                put(out, v, depth + 1);
                out.push_str(if i + 1 < a.len() { ",\n" } else { "\n" });
            }
            out.push_str(&"  ".repeat(depth));
            out.push(']');
        }
        Value::Object(m) => {
            out.push_str("{\n");
            for (i, (k, v)) in m.iter().enumerate() {
                out.push_str(&pad);
                quote(out, k);
                out.push_str(": ");
                put(out, v, depth + 1);
                out.push_str(if i + 1 < m.len() { ",\n" } else { "\n" });
            }
            out.push_str(&"  ".repeat(depth));
            out.push('}');
        }
        _ => out.push_str(&inline(value)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Floats written and read back are the same f32 to the bit: the shortest text Rust's `{}`
    /// gives reads back as itself through `as_f32`, for awkward ones too (tiny, huge, negative zero,
    /// a spread of bit patterns).
    #[test]
    fn floats_read_back_to_the_bit() {
        let mut xs = vec![0.0f32, -0.0, 0.1, -1.05, 1.0 / 3.0, std::f32::consts::PI, 1e-30, 3.4e38, f32::MIN_POSITIVE, 1.17e-40, 123456.79];
        let mut bits = 0x1234_5678u32;
        for _ in 0..2000 {
            bits = bits.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let x = f32::from_bits(bits);
            if x.is_finite() {
                xs.push(x);
            }
        }
        let text = write(&Value::Array(xs.iter().map(|&x| Value::f32(x)).collect()));
        let back = parse(&text).expect("parses");
        let read: Vec<f32> = back.items().expect("an array").iter().map(|v| v.as_f32().expect("a number")).collect();
        assert_eq!(read.len(), xs.len());
        for (a, b) in xs.iter().zip(&read) {
            assert_eq!(a.to_bits(), b.to_bits(), "{a} read back as {b}");
        }
        // (not finite: null, which reads as no number)
        assert_eq!(Value::f32(f32::NAN), Value::Null);
        assert_eq!(Value::Null.as_f32(), None);
    }

    /// A text written and read back is the same value: strings with escapes and characters past
    /// ASCII, nesting, empty arrays and objects, members in their order.
    #[test]
    fn values_round_trip() {
        let v = Value::object(vec![
            ("name", Value::text("a \"map\" \\ with\ttabs\nand lines, é and 漢 and \u{1f600}")),
            ("version", Value::uint(1)),
            ("empty", Value::Array(vec![])),
            ("none", Value::Object(vec![])),
            ("on", Value::Bool(true)),
            ("rows", Value::Array(vec![Value::Array(vec![Value::f32(1.5), Value::f32(-2.0)]), Value::Array(vec![])])),
            ("nothing", Value::Null),
            ("things", Value::Array(vec![Value::object(vec![("id", Value::uint(7)), ("at", Value::Array(vec![Value::f32(0.25)]))])])),
        ]);
        let text = write(&v);
        assert_eq!(parse(&text), Ok(v.clone()));
        assert!(text.ends_with("}\n"));
        assert_eq!(v.get("version").and_then(Value::as_u32), Some(1));
        assert_eq!(v.get("missing"), None);
    }

    /// The layout: an object's members one to a line; a row of numbers on one line however long;
    /// a short object of plain values on one line.
    #[test]
    fn the_layout() {
        let row = Value::Array((0..200).map(|i| Value::f32(i as f32 * 0.5)).collect());
        let v = Value::object(vec![("a", Value::uint(1)), ("row", row), ("at", Value::object(vec![("x", Value::f32(1.0)), ("y", Value::f32(2.0))]))]);
        let text = write(&v);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 5, "{text}");
        assert_eq!(lines[0], "{");
        assert_eq!(lines[1], "  \"a\": 1,");
        assert!(lines[2].starts_with("  \"row\": [0, 0.5, 1, 1.5") && lines[2].ends_with("99.5],"));
        assert_eq!(lines[3], "  \"at\": { \"x\": 1, \"y\": 2 }");
        assert_eq!(lines[4], "}");
    }

    /// What isn't JSON is an error saying what and where, never a panic: a file cut short, a
    /// missing comma, a bad number, a control character, a lone surrogate, more after the end,
    /// nesting past MAX_DEPTH. A byte-order mark before the text is fine.
    #[test]
    fn broken_texts_are_errors() {
        let e = parse("{\n  \"a\": [1, 2,\n").unwrap_err();
        assert_eq!((e.line, e.what.as_str()), (3, "the text ends where a value should be"));
        let e = parse("{\"a\": 1 \"b\": 2}").unwrap_err();
        assert_eq!((e.line, e.column), (1, 9));
        for bad in ["01", "1.", "-", "1e", "\"a\u{1}b\"", "\"\\ud800\"", "\"\\x\"", "[1] 2", "tru", "", "{\"a\" 1}", "[1,]", "{,}"] {
            assert!(parse(bad).is_err(), "{bad:?} read");
        }
        let deep = "[".repeat(MAX_DEPTH + 2) + &"]".repeat(MAX_DEPTH + 2);
        assert!(parse(&deep).unwrap_err().what.contains("nested"));
        let ok = "[".repeat(MAX_DEPTH) + &"]".repeat(MAX_DEPTH);
        assert!(parse(&ok).is_ok());
        assert_eq!(parse("\u{feff}{\"a\": -0.5e2}").unwrap().get("a").and_then(Value::as_f32), Some(-50.0));
        // (random bytes: errors or values, never a panic)
        let mut seed = 7u32;
        let mut next = move || {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            (seed >> 16) as usize
        };
        for _ in 0..500 {
            let s: String = (0..40).map(|_| b"{}[]\",:0123456789.-eE \\utrfalsn"[next() % 31] as char).collect();
            let _ = parse(&s);
        }
        // an escape of a character past ASCII, and characters of every length after a backslash or
        // anywhere (#188's review: `"\é"` sliced the text inside the é and panicked)
        for bad in ["\"\\é\"", "\"\\漢\"", "\"\\\u{1f600}\"", "{\"name\": \"\\é", "[\"a\\\u{80}\"]", "\"\\u00é9\"", "é", "\"é\\"] {
            let e = parse(bad).expect_err(bad);
            assert!(e.column >= 1, "{bad:?}: {e}");
        }
        // (the place is the é's: the third character)
        assert_eq!(parse("\"\\é\"").unwrap_err(), Error { line: 1, column: 3, what: "an escape JSON hasn't".into() });
        let alphabet: Vec<char> = "{}[]\",:01.-eE \\utrfalsné漢\u{1f600}\u{80}\u{7ff}\u{800}\u{ffff}\n\u{1}".chars().collect();
        for _ in 0..3000 {
            let s: String = (0..(next() % 48)).map(|_| alphabet[next() % alphabet.len()]).collect();
            let _ = parse(&s);
        }
        // (random bytes taken as UTF-8 the way the maps' listing takes a file's start)
        for _ in 0..3000 {
            let bytes: Vec<u8> = (0..(next() % 48)).map(|_| match next() % 4 {
                0 => b"\"\\{}[]:,"[next() % 8],
                _ => next() as u8,
            }).collect();
            let _ = parse(&String::from_utf8_lossy(&bytes));
        }
    }

    /// A number's readers: an integer as a u32, not one with a fraction; an f32 too big for one is
    /// none.
    #[test]
    fn number_readers() {
        let n = |t: &str| Value::Number(t.to_string());
        assert_eq!(n("42").as_u32(), Some(42));
        assert_eq!(n("4.2").as_u32(), None);
        assert_eq!(n("-1").as_u32(), None);
        assert_eq!(n("1e39").as_f32(), None);
        assert_eq!(n("1e-50").as_f32(), Some(0.0));
        assert_eq!(Value::text("1").as_f32(), None);
    }

    /// A member changed in place is the first of its name, and the object keeps its order; a value
    /// that isn't an object has no members to change.
    #[test]
    fn a_member_changes_in_place() {
        let mut v = parse(r#"{"id": 1, "kind": "npc", "id": 2}"#).unwrap();
        *v.get_mut("id").unwrap() = Value::uint(9);
        let members: Vec<(&str, &Value)> = v.members().unwrap().iter().map(|(k, x)| (k.as_str(), x)).collect();
        assert_eq!(members, vec![("id", &Value::uint(9)), ("kind", &Value::text("npc")), ("id", &Value::uint(2))]);
        assert!(v.get_mut("number").is_none());
        assert!(Value::uint(1).get_mut("id").is_none());
    }
}
