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

//! The form a request's body carries, read as Starlette reads it

use crate::http::reply::{ApiError, bad_request};
use crate::http::request::{Request, percent_decode};

/// The most bytes of a field that is no file
const MAX_FIELD: usize = 1024 * 1024;
const MAX_PARTS: usize = 1000;

#[derive(Debug, PartialEq)]
pub(crate) enum FormValue {
    Text(String),
    File(Vec<u8>),
}

/// The fields of a form, in order
#[derive(Debug, Default)]
pub(crate) struct Form(Vec<(String, FormValue)>);

impl Form {
    /// The last field of the name
    pub fn take(mut self, name: &str) -> Option<FormValue> {
        let at = self.0.iter().rposition(|(field, _)| field == name)?;
        Some(self.0.swap_remove(at).1)
    }
}

/// A header's value and its parameters, their quotes removed
fn options(header: &str) -> (String, Vec<(String, String)>) {
    let mut parts = Vec::new();
    let (mut part, mut is_quoted, mut is_escaped) = (String::new(), false, false);
    for c in header.chars() {
        if is_escaped {
            part.push(c);
            is_escaped = false;
        } else if c == '\\' && is_quoted {
            is_escaped = true;
        } else if c == '"' {
            is_quoted = !is_quoted;
        } else if c == ';' && !is_quoted {
            parts.push(std::mem::take(&mut part));
        } else {
            part.push(c);
        }
    }
    parts.push(part);
    let value = parts.remove(0).trim().to_ascii_lowercase();
    let parameters = parts
        .iter()
        .filter_map(|part| part.split_once('='))
        .map(|(key, value)| (key.trim().to_ascii_lowercase(), value.trim().to_owned()))
        .collect();
    (value, parameters)
}

fn parameter<'a>(parameters: &'a [(String, String)], name: &str) -> Option<&'a str> {
    parameters
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

fn find(bytes: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    let first = *needle.first()?;
    let mut at = from;
    loop {
        at += bytes.get(at..)?.iter().position(|byte| *byte == first)?;
        if bytes[at..].starts_with(needle) {
            return Some(at);
        }
        at += 1;
    }
}

fn invalid() -> ApiError {
    bad_request("Invalid multipart data.")
}

/// The parts of a multipart body; a part that the body ends within is left out
fn parts(body: &[u8], boundary: &str) -> Result<Form, ApiError> {
    let dashed = format!("--{boundary}");
    let between = format!("\r\n{dashed}");
    let mut form = Form::default();
    let (mut files, mut fields) = (0, 0);
    let mut at = body
        .iter()
        .take_while(|byte| matches!(byte, b'\r' | b'\n'))
        .count();
    if at == body.len() {
        return Ok(form);
    }
    if !body[at..].starts_with(dashed.as_bytes()) {
        return Err(invalid());
    }
    at += dashed.len();
    while !body[at..].starts_with(b"--") {
        if !body[at..].starts_with(b"\r\n") {
            if body.len() - at < 2 {
                break;
            }
            return Err(invalid());
        }
        at += 2;
        let Some(end) = find(body, b"\r\n\r\n", at) else {
            break;
        };
        let mut disposition = String::new();
        for line in String::from_utf8_lossy(&body[at..end]).split("\r\n") {
            let (name, value) = line.split_once(':').ok_or_else(invalid)?;
            if name.is_empty() || name.contains(|c: char| c.is_ascii_whitespace()) {
                return Err(invalid());
            }
            if name.eq_ignore_ascii_case("content-disposition") {
                disposition = value.trim().to_owned();
            }
        }
        let start = end + 4;
        let Some(end) = find(body, between.as_bytes(), start) else {
            break;
        };
        let (_, parameters) = options(&disposition);
        let name = parameter(&parameters, "name").ok_or_else(|| {
            bad_request("The Content-Disposition header field \"name\" must be provided.")
        })?;
        let data = &body[start..end];
        let value = if parameter(&parameters, "filename").is_some() {
            files += 1;
            if files > MAX_PARTS {
                return Err(bad_request(
                    "Too many files. Maximum number of files is 1000.",
                ));
            }
            FormValue::File(data.to_vec())
        } else {
            fields += 1;
            if fields > MAX_PARTS {
                return Err(bad_request(
                    "Too many fields. Maximum number of fields is 1000.",
                ));
            }
            if data.len() > MAX_FIELD {
                return Err(bad_request("Part exceeded maximum size of 1024KB."));
            }
            FormValue::Text(String::from_utf8_lossy(data).into_owned())
        };
        form.0.push((name.to_owned(), value));
        at = end + between.len();
    }
    Ok(form)
}

/// The form of the request: empty if its body is no form
pub(crate) fn read_form(request: &Request) -> Result<Form, ApiError> {
    let content_type = request.header("content-type").unwrap_or_default();
    let (kind, parameters) = options(&content_type);
    match kind.as_str() {
        "multipart/form-data" => {
            let boundary = parameter(&parameters, "boundary")
                .ok_or_else(|| bad_request("Missing boundary in multipart."))?;
            parts(&request.body, boundary)
        }
        "application/x-www-form-urlencoded" => {
            let text: String = request.body.iter().map(|byte| *byte as char).collect();
            let decode = |text: &str| percent_decode(&text.replace('+', " "));
            Ok(Form(
                text.split('&')
                    .filter(|pair| !pair.is_empty())
                    .map(|pair| {
                        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
                        (decode(key), FormValue::Text(decode(value)))
                    })
                    .collect(),
            ))
        }
        _ => Ok(Form::default()),
    }
}
