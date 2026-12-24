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

//! Values checked and coerced as pydantic does, and the errors it reports of them

use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};
use indexmap::IndexMap;

use crate::json::Json;

/// One error of a request, as FastAPI lists it
#[derive(Debug, Clone, PartialEq)]
pub struct Detail {
    pub kind: &'static str,
    pub loc: Vec<Json>,
    pub message: String,
    pub input: Json,
    pub context: Option<Json>,
}

impl Detail {
    pub fn new(kind: &'static str, loc: &[&str], message: impl Into<String>, input: Json) -> Self {
        Self {
            kind,
            loc: loc
                .iter()
                .map(|part| Json::Str((*part).to_owned()))
                .collect(),
            message: message.into(),
            input,
            context: None,
        }
    }

    pub fn with_context(mut self, key: &str, value: Json) -> Self {
        self.context = Some(Json::Object(IndexMap::from([(key.to_owned(), value)])));
        self
    }

    pub fn missing(loc: &[&str], input: Json) -> Self {
        Self::new("missing", loc, "Field required", input)
    }

    /// The error in FastAPI's order of keys
    pub fn to_json(&self) -> Json {
        let mut entries = IndexMap::from([
            ("type".to_owned(), Json::Str(self.kind.to_owned())),
            ("loc".to_owned(), Json::Array(self.loc.clone())),
            ("msg".to_owned(), Json::Str(self.message.clone())),
            ("input".to_owned(), self.input.clone()),
        ]);
        if let Some(context) = &self.context {
            entries.insert("ctx".to_owned(), context.clone());
        }
        Json::Object(entries)
    }
}

/// An error before its place and input are known
#[derive(Debug, Clone, PartialEq)]
pub struct Refusal {
    pub kind: &'static str,
    pub message: String,
    // `Box`: kept elsewhere, so that a refusal, which every coercion can return, stays small
    pub context: Option<(&'static str, Box<Json>)>,
}

impl Refusal {
    fn new(kind: &'static str, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            context: None,
        }
    }

    pub fn at(self, loc: &[&str], input: Json) -> Detail {
        let detail = Detail::new(self.kind, loc, self.message, input);
        match self.context {
            Some((key, value)) => detail.with_context(key, *value),
            None => detail,
        }
    }
}

pub type Coerced<T> = Result<T, Refusal>;

pub fn to_str(value: &Json) -> Coerced<String> {
    match value {
        Json::Str(text) => Ok(text.clone()),
        _ => Err(Refusal::new(
            "string_type",
            "Input should be a valid string",
        )),
    }
}

/// The digits without the underscores allowed between them
fn without_underscores(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    let between_digits = |index: usize| {
        index > 0
            && bytes[index - 1].is_ascii_digit()
            && bytes.get(index + 1).is_some_and(u8::is_ascii_digit)
    };
    let mut digits = String::new();
    for (index, c) in raw.char_indices() {
        if c != '_' {
            digits.push(c);
        } else if !between_digits(index) {
            return None;
        }
    }
    Some(digits)
}

/// An integer written as text: its sign and digits, which may have a fraction of zeros
fn int_digits(raw: &str) -> Option<String> {
    let digits = without_underscores(raw.trim())?;
    let whole = match digits.split_once('.') {
        Some((whole, fraction)) if fraction.bytes().all(|byte| byte == b'0') => whole,
        Some(_) => return None,
        None => &digits,
    };
    let unsigned = whole.strip_prefix(['+', '-']).unwrap_or(whole);
    if unsigned.is_empty() || !unsigned.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    Some(whole.trim_start_matches('+').to_owned())
}

/// The digits of an integer of any size
fn to_big_int(value: &Json) -> Coerced<String> {
    let unparsed = || {
        Refusal::new(
            "int_parsing",
            "Input should be a valid integer, unable to parse string as an integer",
        )
    };
    match value {
        Json::Int(digits) => Ok(digits.clone()),
        Json::Bool(flag) => Ok(u8::from(*flag).to_string()),
        Json::Float(number) if !number.is_finite() => Err(Refusal::new(
            "finite_number",
            "Input should be a finite number",
        )),
        Json::Float(number) if number.fract() != 0.0 => Err(Refusal::new(
            "int_from_float",
            "Input should be a valid integer, got a number with a fractional part",
        )),
        Json::Float(number) if number.abs() >= 9.223_372_036_854_775e18 => Err(Refusal::new(
            "int_parsing_size",
            "Unable to parse input string as an integer, exceeded maximum size",
        )),
        Json::Float(number) => Ok((*number as i64).to_string()),
        Json::Str(text) => int_digits(text).ok_or_else(unparsed),
        _ => Err(Refusal::new("int_type", "Input should be a valid integer")),
    }
}

/// An integer, one beyond 64 bits as the nearest that fits
pub fn to_int(value: &Json) -> Coerced<i64> {
    let digits = to_big_int(value)?;
    let nearest = if digits.starts_with('-') {
        i64::MIN
    } else {
        i64::MAX
    };
    Ok(digits.parse().unwrap_or(nearest))
}

fn float_from_text(text: &str) -> Option<f64> {
    without_underscores(text.trim())?.parse().ok()
}

pub fn to_float(value: &Json) -> Coerced<f64> {
    let refused = || Refusal::new("float_type", "Input should be a valid number");
    match value {
        Json::Int(digits) => digits.parse().map_err(|_| refused()),
        Json::Float(number) => Ok(*number),
        Json::Bool(flag) => Ok(f64::from(u8::from(*flag))),
        Json::Str(text) => float_from_text(text).ok_or_else(|| {
            Refusal::new(
                "float_parsing",
                "Input should be a valid number, unable to parse string as a number",
            )
        }),
        _ => Err(refused()),
    }
}

pub fn to_bool(value: &Json) -> Coerced<bool> {
    let parsed = match value {
        Json::Bool(flag) => Some(*flag),
        Json::Int(digits) => match digits.as_str() {
            "0" => Some(false),
            "1" => Some(true),
            _ => None,
        },
        Json::Float(number) if *number == 0.0 => Some(false),
        Json::Float(number) if *number == 1.0 => Some(true),
        Json::Str(text) => match text.to_ascii_lowercase().as_str() {
            "1" | "on" | "t" | "true" | "y" | "yes" => Some(true),
            "0" | "off" | "f" | "false" | "n" | "no" => Some(false),
            _ => None,
        },
        Json::Float(number) if number.fract() == 0.0 => None,
        _ => return Err(Refusal::new("bool_type", "Input should be a valid boolean")),
    };
    parsed.ok_or_else(|| {
        Refusal::new(
            "bool_parsing",
            "Input should be a valid boolean, unable to interpret input",
        )
    })
}

/// A time read, with the offset it was given, if it was given one
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timestamp {
    pub local: NaiveDateTime,
    pub offset: Option<FixedOffset>,
}

impl Timestamp {
    /// The time in UTC, one without an offset being UTC's already
    pub fn to_utc(self) -> DateTime<Utc> {
        let offset = match self.offset {
            Some(offset) => offset.local_minus_utc(),
            None => 0,
        };
        (self.local - chrono::Duration::seconds(offset.into())).and_utc()
    }
}

fn digits(text: &[u8], from: usize, count: usize) -> Option<u32> {
    let digits = text.get(from..from + count)?;
    let mut number = 0;
    for byte in digits {
        if !byte.is_ascii_digit() {
            return None;
        }
        number = number * 10 + u32::from(byte - b'0');
    }
    Some(number)
}

/// The date that a text starts with, or why it has none
fn date(text: &[u8]) -> Result<NaiveDate, &'static str> {
    if text.len() < 10 {
        return Err("input is too short");
    }
    let year = digits(text, 0, 4).ok_or("invalid character in year")?;
    if text[4] != b'-' {
        return Err("invalid date separator, expected `-`");
    }
    let month = digits(text, 5, 2).ok_or("invalid character in month")?;
    if text[7] != b'-' {
        return Err("invalid date separator, expected `-`");
    }
    let day = digits(text, 8, 2).ok_or("invalid character in day")?;
    if !(1..=12).contains(&month) {
        return Err("month value is outside expected range of 1-12");
    }
    NaiveDate::from_ymd_opt(year as i32, month, day).ok_or("day value is outside expected range")
}

/// The time of day and offset after a date and its separator, if the text is one
fn time_and_offset(text: &[u8]) -> Option<(NaiveTime, Option<FixedOffset>)> {
    let pair = |from: usize| digits(text, from, 2);
    let hour = pair(0)?;
    if text.get(2) != Some(&b':') {
        return None;
    }
    let minute = pair(3)?;
    let mut at = 5;
    let (mut second, mut micros) = (0, 0);
    if text.get(at) == Some(&b':') {
        second = pair(at + 1)?;
        at += 3;
        if matches!(text.get(at), Some(b'.' | b',')) {
            at += 1;
            let start = at;
            while text.get(at).is_some_and(u8::is_ascii_digit) {
                if at - start < 6 {
                    micros = micros * 10 + u32::from(text[at] - b'0');
                }
                at += 1;
            }
            if at == start {
                return None;
            }
            micros *= 10_u32.pow(6_u32.saturating_sub((at - start) as u32));
        }
    }
    let time = NaiveTime::from_hms_micro_opt(hour, minute, second, micros)?;
    let offset = match &text[at..] {
        [] => None,
        [b'Z' | b'z'] => FixedOffset::east_opt(0),
        written => Some(offset_of(written)?),
    };
    Some((time, offset))
}

/// The offset written as `+HHMM` or `+HH:MM`, or none for text that is no offset
fn offset_of(written: &[u8]) -> Option<FixedOffset> {
    let (sign, rest) = match written {
        [b'+', rest @ ..] => (1, rest),
        [b'-', rest @ ..] => (-1, rest),
        // the minus sign
        [0xe2, 0x88, 0x92, rest @ ..] => (-1, rest),
        _ => return None,
    };
    let hours = digits(rest, 0, 2)?;
    let minutes = match rest.len() {
        4 => digits(rest, 2, 2)?,
        5 if rest[2] == b':' => digits(rest, 3, 2)?,
        _ => return None,
    };
    if hours > 23 || minutes > 59 {
        return None;
    }
    FixedOffset::east_opt(sign * (hours * 3600 + minutes * 60) as i32)
}

/// Seconds since 1970, or milliseconds, as a large number is taken to be
fn from_epoch(number: f64) -> Option<Timestamp> {
    let seconds = if number.abs() > 2e10 {
        number / 1000.0
    } else {
        number
    };
    if !seconds.is_finite() {
        return None;
    }
    let time = Utc
        .timestamp_micros((seconds * 1e6).round() as i64)
        .single()?;
    Some(Timestamp {
        local: time.naive_utc(),
        offset: FixedOffset::east_opt(0),
    })
}

fn is_number(text: &str) -> bool {
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    unsigned.starts_with(|c: char| c.is_ascii_digit())
        && unsigned
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'.' | b'e' | b'E' | b'+' | b'-'))
}

fn parse_datetime(text: &str) -> Result<Timestamp, &'static str> {
    if is_number(text)
        && let Some(time) = text.parse().ok().and_then(from_epoch)
    {
        return Ok(time);
    }
    let bytes = text.as_bytes();
    let day = date(bytes)?;
    if bytes.len() == 10 {
        return Ok(Timestamp {
            local: day.and_time(NaiveTime::MIN),
            offset: None,
        });
    }
    let time = match bytes[10] {
        b'T' | b't' | b' ' | b'_' => time_and_offset(&bytes[11..]),
        _ => None,
    };
    match time {
        Some((time, offset)) => Ok(Timestamp {
            local: day.and_time(time),
            offset,
        }),
        None => Err("unexpected extra characters at the end of the input"),
    }
}

pub fn to_datetime(value: &Json) -> Coerced<Timestamp> {
    let refused = |reason: &str| Refusal {
        kind: "datetime_from_date_parsing",
        message: format!("Input should be a valid datetime or date, {reason}"),
        context: Some(("error", Box::new(Json::Str(reason.to_owned())))),
    };
    let number = |number: f64| from_epoch(number).ok_or_else(|| refused("input is too large"));
    match value {
        Json::Str(text) => parse_datetime(text).map_err(refused),
        Json::Int(digits) => number(digits.parse().unwrap_or(f64::INFINITY)),
        Json::Float(float) => number(*float),
        _ => Err(Refusal::new(
            "datetime_type",
            "Input should be a valid datetime",
        )),
    }
}

/// A time as Python's `str` writes an aware datetime in UTC
pub fn python_time(time: DateTime<Utc>) -> String {
    format!("{}+00:00", python_naive_time(time))
}

/// A time as Python's `str` writes a naive datetime
pub fn python_naive_time(time: DateTime<Utc>) -> String {
    let naive = time.naive_utc();
    let whole = naive.format("%Y-%m-%d %H:%M:%S");
    match time.timestamp_subsec_micros() {
        0 => whole.to_string(),
        micros => format!("{whole}.{micros:06}"),
    }
}
