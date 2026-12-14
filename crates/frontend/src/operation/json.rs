//! Strict bounded JSON for the additive operation envelope. Mathematical
//! integers are strings; JSON numeric tokens are nonnegative metadata only.
use super::Error;
use std::collections::BTreeMap;

pub(super) const INPUT_BYTES: usize = 32_768;
const OUTPUT_BYTES: usize = 2 * 1024 * 1024;
const DEPTH: usize = 128;
const NODES: usize = 4096;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Value {
    Null,
    Bool(bool),
    Count(u64),
    String(String),
    Array(Vec<Value>),
    Object(BTreeMap<String, Value>),
}

impl Value {
    pub(super) fn object(self) -> Result<BTreeMap<String, Value>, Error> {
        match self {
            Self::Object(v) => Ok(v),
            _ => Err(Error::Invalid),
        }
    }

    pub(super) fn array(self) -> Result<Vec<Self>, Error> {
        match self {
            Self::Array(v) => Ok(v),
            _ => Err(Error::Invalid),
        }
    }

    pub(super) fn string(self) -> Result<String, Error> {
        match self {
            Self::String(v) => Ok(v),
            _ => Err(Error::Invalid),
        }
    }

    pub(super) fn count(self) -> Result<u64, Error> {
        match self {
            Self::Count(v) => Ok(v),
            _ => Err(Error::Invalid),
        }
    }
}

struct Parser<'a> {
    input: &'a str,
    pos: usize,
    nodes: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.input.as_bytes().get(self.pos).copied()
    }

    fn whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.pos += 1;
        }
    }

    fn consume(&mut self, byte: u8) -> Result<(), Error> {
        if self.peek() != Some(byte) {
            return Err(Error::Invalid);
        }
        self.pos += 1;
        Ok(())
    }

    fn node(&mut self) -> Result<(), Error> {
        self.nodes += 1;
        if self.nodes > NODES {
            Err(Error::Resource)
        } else {
            Ok(())
        }
    }

    fn hex4(&mut self) -> Result<u16, Error> {
        let bytes = self
            .input
            .as_bytes()
            .get(self.pos..self.pos + 4)
            .ok_or(Error::Invalid)?;
        if !bytes.iter().all(u8::is_ascii_hexdigit) {
            return Err(Error::Invalid);
        }
        let digits = std::str::from_utf8(bytes).map_err(|_| Error::Invalid)?;
        let number = u16::from_str_radix(digits, 16).map_err(|_| Error::Invalid)?;
        self.pos += 4;
        Ok(number)
    }

    fn unicode(&mut self) -> Result<char, Error> {
        let first = self.hex4()?;
        let scalar = if (0xd800..=0xdbff).contains(&first) {
            self.consume(b'\\')?;
            self.consume(b'u')?;
            let second = self.hex4()?;
            if !(0xdc00..=0xdfff).contains(&second) {
                return Err(Error::Invalid);
            }
            0x10000 + ((u32::from(first) - 0xd800) << 10) + (u32::from(second) - 0xdc00)
        } else {
            u32::from(first)
        };
        char::from_u32(scalar).ok_or(Error::Invalid)
    }

    fn string(&mut self) -> Result<String, Error> {
        self.consume(b'"')?;
        let mut out = String::new();
        loop {
            match self.peek().ok_or(Error::Invalid)? {
                b'"' => {
                    self.pos += 1;
                    return Ok(out);
                }
                b'\\' => {
                    self.pos += 1;
                    let escaped = self.peek().ok_or(Error::Invalid)?;
                    self.pos += 1;
                    out.push(match escaped {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\u{0008}',
                        b'f' => '\u{000c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => self.unicode()?,
                        _ => return Err(Error::Invalid),
                    });
                }
                0..=31 => return Err(Error::Invalid),
                _ => {
                    let c = self
                        .input
                        .get(self.pos..)
                        .and_then(|s| s.chars().next())
                        .ok_or(Error::Invalid)?;
                    self.pos += c.len_utf8();
                    out.push(c);
                }
            }
        }
    }

    fn literal(&mut self, text: &str, value: Value) -> Result<Value, Error> {
        if !self
            .input
            .get(self.pos..)
            .is_some_and(|s| s.starts_with(text))
        {
            return Err(Error::Invalid);
        }
        self.pos += text.len();
        Ok(value)
    }

    fn count(&mut self) -> Result<Value, Error> {
        let start = self.pos;
        while self.peek().is_some_and(|b| b.is_ascii_digit()) {
            self.pos += 1;
        }
        let text = &self.input[start..self.pos];
        if text.len() > 20 {
            return Err(Error::Resource);
        }
        if text.len() > 1 && text.starts_with('0') {
            return Err(Error::Invalid);
        }
        let n = text.parse().map_err(|_| Error::Resource)?;
        Ok(Value::Count(n))
    }

    fn value(&mut self, depth: usize) -> Result<Value, Error> {
        if depth > DEPTH {
            return Err(Error::Resource);
        }
        self.node()?;
        self.whitespace();
        match self.peek().ok_or(Error::Invalid)? {
            b'"' => Ok(Value::String(self.string()?)),
            b'0'..=b'9' => self.count(),
            b't' => self.literal("true", Value::Bool(true)),
            b'f' => self.literal("false", Value::Bool(false)),
            b'n' => self.literal("null", Value::Null),
            b'[' => {
                self.pos += 1;
                self.whitespace();
                let mut values = Vec::new();
                if self.peek() != Some(b']') {
                    loop {
                        values.push(self.value(depth + 1)?);
                        self.whitespace();
                        if self.peek() == Some(b']') {
                            break;
                        }
                        self.consume(b',')?;
                    }
                }
                self.consume(b']')?;
                Ok(Value::Array(values))
            }
            b'{' => {
                self.pos += 1;
                self.whitespace();
                let mut fields = BTreeMap::new();
                if self.peek() != Some(b'}') {
                    loop {
                        self.whitespace();
                        self.node()?;
                        let key = self.string()?;
                        self.whitespace();
                        self.consume(b':')?;
                        let value = self.value(depth + 1)?;
                        if fields.insert(key, value).is_some() {
                            return Err(Error::Invalid);
                        }
                        self.whitespace();
                        if self.peek() == Some(b'}') {
                            break;
                        }
                        self.consume(b',')?;
                    }
                }
                self.consume(b'}')?;
                Ok(Value::Object(fields))
            }
            _ => Err(Error::Invalid),
        }
    }
}

pub(super) fn parse(input: &str) -> Result<Value, Error> {
    if input.len() > INPUT_BYTES {
        return Err(Error::Resource);
    }
    let mut p = Parser {
        input,
        pos: 0,
        nodes: 0,
    };
    let result = p.value(1)?;
    p.whitespace();
    if p.pos != input.len() {
        return Err(Error::Invalid);
    }
    Ok(result)
}

struct Writer(String);

impl Writer {
    fn push(&mut self, text: &str) -> Result<(), Error> {
        if text.len() > OUTPUT_BYTES.saturating_sub(self.0.len()) {
            return Err(Error::Resource);
        }
        self.0.push_str(text);
        Ok(())
    }

    fn string(&mut self, text: &str) -> Result<(), Error> {
        self.push("\"")?;
        for c in text.chars() {
            match c {
                '"' => self.push("\\\"")?,
                '\\' => self.push("\\\\")?,
                '\u{0000}'..='\u{001f}' => self.push(&format!("\\u{:04x}", u32::from(c)))?,
                c => self.push(c.encode_utf8(&mut [0; 4]))?,
            }
        }
        self.push("\"")
    }

    fn value(&mut self, value: &Value, depth: usize) -> Result<(), Error> {
        if depth > DEPTH {
            return Err(Error::Resource);
        }
        match value {
            Value::Null => self.push("null"),
            Value::Bool(true) => self.push("true"),
            Value::Bool(false) => self.push("false"),
            Value::Count(n) => self.push(&n.to_string()),
            Value::String(s) => self.string(s),
            Value::Array(a) => {
                self.push("[")?;
                for (i, x) in a.iter().enumerate() {
                    if i != 0 {
                        self.push(",")?;
                    }
                    self.value(x, depth + 1)?;
                }
                self.push("]")
            }
            Value::Object(o) => {
                self.push("{")?;
                for (i, (key, x)) in o.iter().enumerate() {
                    if i != 0 {
                        self.push(",")?;
                    }
                    self.string(key)?;
                    self.push(":")?;
                    self.value(x, depth + 1)?;
                }
                self.push("}")
            }
        }
    }
}

pub(super) fn encode(value: &Value) -> Result<String, Error> {
    let mut w = Writer(String::new());
    w.value(value, 1)?;
    Ok(w.0)
}

#[test]
fn strict_grammar_and_escaped_duplicate() {
    assert_eq!(parse(r#"{"a":0,"\u0061":1}"#), Err(Error::Invalid));
    assert_eq!(parse(r#""\uD800""#), Err(Error::Invalid));
    assert_eq!(
        parse(r#""\uD83D\uDE00""#).unwrap(),
        Value::String("😀".into())
    );
    for bad in [
        "1.0",
        "1e3",
        "-0",
        "01",
        "[1,]",
        "{\"a\":1,}",
        "{}{}",
        "NaN",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
    let depth = "[".repeat(130) + "0" + &"]".repeat(130);
    assert_eq!(parse(&depth), Err(Error::Resource));
    assert_eq!(parse(&" ".repeat(INPUT_BYTES + 1)), Err(Error::Resource));
    let control = Value::String("\u{0000}\\\"\n".into());
    assert_eq!(parse(&encode(&control).unwrap()).unwrap(), control);
}
