// This code is part of Tergite
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! JSON read as the Python backend reads it, with the errors it reports: those of
//! Python's `json.loads` for a request's body, and those of pydantic's parser for a job
//! file
//!
//! Both take `NaN` and `Infinity`, and integers of any size.

use indexmap::IndexMap;
use serde::{Serialize, Serializer};

/// A JSON value
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    /// an integer, as written
    Int(String),
    Float(f64),
    Str(String),
    Array(Vec<Json>),
    /// a key given twice keeps the last of its values
    Object(IndexMap<String, Json>),
}

/// Whose errors to report
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    /// Python's `json.loads`
    Python,
    /// pydantic's parser
    Pydantic,
}

#[derive(Debug, Clone, PartialEq)]
pub struct JsonError {
    pub message: &'static str,
    /// the byte the error is at
    pub position: usize,
}

const CONTROL: &str = "control character (\\u0000-\\u001F) found while parsing a string";
const TOO_DEEP: &str = "recursion limit exceeded";

// `'a`: the parser borrows the bytes it reads rather than copying them
struct Parser<'a> {
    bytes: &'a [u8],
    position: usize,
    depth: usize,
    dialect: Dialect,
}

type Parsed<T> = Result<T, JsonError>;

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.position).copied()
    }

    fn skip_space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.position += 1;
        }
    }

    fn error_at<T>(&self, position: usize, message: &'static str) -> Parsed<T> {
        Err(JsonError { message, position })
    }

    /// An error of the next byte, which for pydantic's parser is another at the end
    fn expected<T>(
        &self,
        python: &'static str,
        pydantic: &'static str,
        at_end: &'static str,
    ) -> Parsed<T> {
        let message = match self.dialect {
            Dialect::Python => python,
            Dialect::Pydantic if self.peek().is_none() => at_end,
            Dialect::Pydantic => pydantic,
        };
        self.error_at(self.position, message)
    }

    fn no_value<T>(&self) -> Parsed<T> {
        self.expected(
            "Expecting value",
            "expected value",
            "EOF while parsing a value",
        )
    }

    fn value(&mut self) -> Parsed<Json> {
        match self.peek() {
            Some(b'{') => self.nested(Self::object),
            Some(b'[') => self.nested(Self::array),
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b'n') => self.literal("null", Json::Null),
            Some(b't') => self.literal("true", Json::Bool(true)),
            Some(b'f') => self.literal("false", Json::Bool(false)),
            Some(b'N') => self.literal("NaN", Json::Float(f64::NAN)),
            Some(b'I') => self.literal("Infinity", Json::Float(f64::INFINITY)),
            Some(b'-') if self.bytes.get(self.position + 1) == Some(&b'I') => {
                self.position += 1;
                self.literal("Infinity", Json::Float(f64::NEG_INFINITY))
            }
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => self.no_value(),
        }
    }

    fn nested(&mut self, read: fn(&mut Self) -> Parsed<Json>) -> Parsed<Json> {
        let limit = match self.dialect {
            Dialect::Python => 500,
            Dialect::Pydantic => 200,
        };
        if self.depth == limit {
            return self.error_at(self.position, TOO_DEEP);
        }
        self.depth += 1;
        let value = read(self);
        self.depth -= 1;
        value
    }

    fn literal(&mut self, word: &str, value: Json) -> Parsed<Json> {
        let rest = &self.bytes[self.position..];
        if rest.starts_with(word.as_bytes()) {
            self.position += word.len();
            return Ok(value);
        }
        if self.dialect == Dialect::Python {
            return self.no_value();
        }
        let matching = rest
            .iter()
            .zip(word.bytes())
            .take_while(|(byte, expected)| **byte == *expected)
            .count();
        if matching == rest.len() {
            return self.error_at(self.bytes.len(), "EOF while parsing a value");
        }
        self.error_at(self.position + matching, "expected ident")
    }

    fn digits(&mut self) -> usize {
        let start = self.position;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.position += 1;
        }
        self.position - start
    }

    fn number(&mut self) -> Parsed<Json> {
        let start = self.position;
        if self.peek() == Some(b'-') {
            self.position += 1;
        }
        match self.peek() {
            Some(b'0') => self.position += 1,
            Some(b'1'..=b'9') => {
                self.digits();
            }
            _ => {
                if self.dialect == Dialect::Python {
                    self.position = start;
                    return self.no_value();
                }
                return self.expected("", "invalid number", "EOF while parsing a value");
            }
        }
        let has_fraction = self.fraction()?;
        let has_exponent = self.exponent()?;
        let text = String::from_utf8_lossy(&self.bytes[start..self.position]).into_owned();
        Ok(if has_fraction || has_exponent {
            Json::Float(text.parse().unwrap_or(f64::NAN))
        } else {
            Json::Int(text)
        })
    }

    /// Reads a number's `.` and digits, and gets whether it has them
    fn fraction(&mut self) -> Parsed<bool> {
        if self.peek() != Some(b'.') {
            return Ok(false);
        }
        let dot = self.position;
        self.position += 1;
        if self.digits() == 0 {
            return self.without_digits(dot);
        }
        Ok(true)
    }

    /// Reads a number's `e`, sign and digits, and gets whether it has them
    fn exponent(&mut self) -> Parsed<bool> {
        if !matches!(self.peek(), Some(b'e' | b'E')) {
            return Ok(false);
        }
        let e = self.position;
        self.position += 1;
        if matches!(self.peek(), Some(b'+' | b'-')) {
            self.position += 1;
        }
        if self.digits() == 0 {
            return self.without_digits(e);
        }
        Ok(true)
    }

    /// A `.` or `e` without digits: an error to pydantic, and to Python the number's end
    fn without_digits(&mut self, start: usize) -> Parsed<bool> {
        if self.dialect == Dialect::Pydantic {
            return self.expected("", "invalid number", "EOF while parsing a value");
        }
        self.position = start;
        Ok(false)
    }

    fn hex(&mut self) -> Option<u32> {
        let text = self.bytes.get(self.position..self.position + 4)?;
        let text = std::str::from_utf8(text).ok()?;
        if !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        self.position += 4;
        u32::from_str_radix(text, 16).ok()
    }

    fn bad_hex<T>(&self, u: usize) -> Parsed<T> {
        match self.dialect {
            Dialect::Python => self.error_at(u, "Invalid \\uXXXX escape"),
            Dialect::Pydantic if self.bytes.len() < u + 5 => {
                self.error_at(self.bytes.len(), "EOF while parsing a string")
            }
            Dialect::Pydantic => self.error_at(u + 1, "invalid escape"),
        }
    }

    /// The character of a `\u` escape, whose `u` is read
    fn unicode(&mut self) -> Parsed<char> {
        let u = self.position - 1;
        let Some(code) = self.hex() else {
            return self.bad_hex(u);
        };
        if (0xD800..0xDC00).contains(&code) && self.bytes[self.position..].starts_with(b"\\u") {
            let back = self.position;
            self.position += 2;
            match self.hex() {
                Some(low) if (0xDC00..0xE000).contains(&low) => {
                    let code = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                    return Ok(char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER));
                }
                _ => self.position = back,
            }
        }
        if (0xD800..0xE000).contains(&code) && self.dialect == Dialect::Pydantic {
            return self.error_at(self.position - 1, "lone leading surrogate in hex escape");
        }
        // Python keeps a lone surrogate, which no Rust string holds
        Ok(char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER))
    }

    /// The character that the escape, whose backslash and letter are read, stands for
    fn escaped(&mut self, escape: u8, backslash: usize) -> Parsed<char> {
        match escape {
            b'"' | b'\\' | b'/' => Ok(escape as char),
            b'b' => Ok('\u{8}'),
            b'f' => Ok('\u{c}'),
            b'n' => Ok('\n'),
            b'r' => Ok('\r'),
            b't' => Ok('\t'),
            b'u' => self.unicode(),
            _ => match self.dialect {
                Dialect::Python => self.error_at(backslash, "Invalid \\escape"),
                Dialect::Pydantic => self.error_at(backslash + 1, "invalid escape"),
            },
        }
    }

    fn string(&mut self) -> Parsed<String> {
        let quote = self.position;
        self.position += 1;
        let mut text = Vec::new();
        let unterminated = |parser: &Self| match parser.dialect {
            Dialect::Python => parser.error_at(quote, "Unterminated string starting at"),
            Dialect::Pydantic => parser.error_at(parser.bytes.len(), "EOF while parsing a string"),
        };
        loop {
            let Some(byte) = self.peek() else {
                return unterminated(self);
            };
            match byte {
                b'"' => break,
                b'\\' => {
                    let backslash = self.position;
                    self.position += 1;
                    let Some(escape) = self.peek() else {
                        return unterminated(self);
                    };
                    self.position += 1;
                    let c = self.escaped(escape, backslash)?;
                    text.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                }
                0..0x20 => {
                    let message = match self.dialect {
                        Dialect::Python => "Invalid control character at",
                        Dialect::Pydantic => CONTROL,
                    };
                    return self.error_at(self.position, message);
                }
                _ => {
                    text.push(byte);
                    self.position += 1;
                }
            }
        }
        self.position += 1;
        String::from_utf8(text).or_else(|error| {
            let at = quote + 1 + error.utf8_error().valid_up_to();
            self.error_at(at, "invalid unicode code point")
        })
    }

    fn array(&mut self) -> Parsed<Json> {
        self.position += 1;
        let mut items = Vec::new();
        self.skip_space();
        if self.peek() == Some(b']') {
            self.position += 1;
            return Ok(Json::Array(items));
        }
        if self.peek().is_none() && self.dialect == Dialect::Pydantic {
            return self.error_at(self.position, "EOF while parsing a list");
        }
        loop {
            items.push(self.value()?);
            self.skip_space();
            match self.peek() {
                Some(b']') => break,
                Some(b',') => {
                    let comma = self.position;
                    self.position += 1;
                    self.skip_space();
                    if self.peek() == Some(b']') {
                        return match self.dialect {
                            Dialect::Python => {
                                self.error_at(comma, "Illegal trailing comma before end of array")
                            }
                            Dialect::Pydantic => self.error_at(self.position, "trailing comma"),
                        };
                    }
                }
                _ => {
                    return self.expected(
                        "Expecting ',' delimiter",
                        "expected `,` or `]`",
                        "EOF while parsing a list",
                    );
                }
            }
        }
        self.position += 1;
        Ok(Json::Array(items))
    }

    fn object(&mut self) -> Parsed<Json> {
        const NO_KEY: &str = "Expecting property name enclosed in double quotes";
        const EOF: &str = "EOF while parsing an object";
        self.position += 1;
        let mut entries = IndexMap::new();
        self.skip_space();
        if self.peek() == Some(b'}') {
            self.position += 1;
            return Ok(Json::Object(entries));
        }
        loop {
            if self.peek() != Some(b'"') {
                return self.expected(NO_KEY, "key must be a string", EOF);
            }
            let key = self.string()?;
            self.skip_space();
            if self.peek() != Some(b':') {
                return self.expected("Expecting ':' delimiter", "expected `:`", EOF);
            }
            self.position += 1;
            self.skip_space();
            let value = self.value()?;
            entries.insert(key, value);
            self.skip_space();
            match self.peek() {
                Some(b'}') => break,
                Some(b',') => {
                    let comma = self.position;
                    self.position += 1;
                    self.skip_space();
                    if self.peek() == Some(b'}') {
                        return match self.dialect {
                            Dialect::Python => {
                                self.error_at(comma, "Illegal trailing comma before end of object")
                            }
                            Dialect::Pydantic => self.error_at(self.position, "trailing comma"),
                        };
                    }
                    if self.peek().is_none() && self.dialect == Dialect::Pydantic {
                        return self.error_at(self.position, "EOF while parsing a value");
                    }
                }
                _ => {
                    return self.expected("Expecting ',' delimiter", "expected `,` or `}`", EOF);
                }
            }
        }
        self.position += 1;
        Ok(Json::Object(entries))
    }
}

/// Reads the whole of the bytes as one JSON value
pub fn parse(bytes: &[u8], dialect: Dialect) -> Result<Json, JsonError> {
    let mut parser = Parser {
        bytes,
        position: 0,
        depth: 0,
        dialect,
    };
    parser.skip_space();
    let value = parser.value()?;
    parser.skip_space();
    if parser.peek().is_some() {
        return parser.expected("Extra data", "trailing characters", "");
    }
    Ok(value)
}

impl JsonError {
    /// Whether the value was nested too deeply to read
    pub fn is_too_deep(&self) -> bool {
        self.message == TOO_DEEP
    }

    /// The line, from 1, and column of the error, as pydantic's parser counts them
    pub fn line_and_column(&self, bytes: &[u8]) -> (usize, usize) {
        let before = &bytes[..self.position.min(bytes.len())];
        let line = 1 + before.iter().filter(|byte| **byte == b'\n').count();
        let line_start = match before.iter().rposition(|byte| *byte == b'\n') {
            Some(newline) => newline + 1,
            None => 0,
        };
        let on_byte = usize::from(self.position < bytes.len());
        (line, before.len() - line_start + on_byte)
    }
}

/// Written in the order of its keys
impl Serialize for Json {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Null => serializer.serialize_unit(),
            Self::Bool(flag) => serializer.serialize_bool(*flag),
            Self::Int(text) => {
                if let Ok(number) = text.parse::<i64>() {
                    serializer.serialize_i64(number)
                } else if let Ok(number) = text.parse::<u64>() {
                    serializer.serialize_u64(number)
                } else {
                    serializer.serialize_f64(text.parse().unwrap_or(f64::MAX))
                }
            }
            Self::Float(number) => serializer.serialize_f64(*number),
            Self::Str(text) => serializer.serialize_str(text),
            Self::Array(items) => serializer.collect_seq(items),
            Self::Object(entries) => serializer.collect_map(entries),
        }
    }
}

impl Json {
    /// The value without the nulls its objects hold
    pub fn without_nulls(self) -> Self {
        match self {
            Self::Array(items) => Self::Array(items.into_iter().map(Self::without_nulls).collect()),
            Self::Object(entries) => {
                let mut kept = IndexMap::new();
                for (key, value) in entries {
                    if value != Self::Null {
                        kept.insert(key, value.without_nulls());
                    }
                }
                Self::Object(kept)
            }
            value => value,
        }
    }

    /// Whether a float in the value is not finite, which `json.dumps` cannot write into
    /// an answer
    pub fn has_non_finite(&self) -> bool {
        match self {
            Self::Float(number) => !number.is_finite(),
            Self::Array(items) => items.iter().any(Self::has_non_finite),
            Self::Object(entries) => entries.values().any(Self::has_non_finite),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_dialect_reports_its_own_errors() {
        let cases = [
            (
                "{",
                ("Expecting property name enclosed in double quotes", 1),
                ("EOF while parsing an object", 1),
            ),
            (
                "[1,]",
                ("Illegal trailing comma before end of array", 2),
                ("trailing comma", 4),
            ),
            ("1.", ("Extra data", 1), ("EOF while parsing a value", 2)),
            (
                "  nul",
                ("Expecting value", 2),
                ("EOF while parsing a value", 5),
            ),
            ("", ("Expecting value", 0), ("EOF while parsing a value", 0)),
            (
                "[1 2]",
                ("Expecting ',' delimiter", 3),
                ("expected `,` or `]`", 4),
            ),
        ];

        for (text, python, pydantic) in cases {
            let error = parse(text.as_bytes(), Dialect::Python).unwrap_err();
            assert_eq!((error.message, error.position), python, "{text}");
            let error = parse(text.as_bytes(), Dialect::Pydantic).unwrap_err();
            let column = error.line_and_column(text.as_bytes()).1;
            assert_eq!((error.message, column), pydantic, "{text}");
        }
    }
}
