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

//! The job file a job is uploaded as, checked as the Python backend's `JobFile` checks it,
//! with its error as pydantic writes it

use indexmap::IndexMap;
use serde_json::{Map, Value};

use crate::json::{self, Dialect, Json};
use crate::validate::{Coerced, Refusal, to_int, to_str};

const QOBJ_REFUSAL: &str = "the backend takes OpenQASM 3 circuits only, not a qobj; \
                            upgrade the tergite SDK to send them";

/// A circuit of a job, written in OpenQASM 3
#[derive(Debug, Clone, PartialEq)]
pub struct Circuit {
    pub name: String,
    pub qasm: String,
    pub num_clbits: Option<i64>,
    pub metadata: Map<String, Value>,
}

/// A job file
#[derive(Debug, Clone, PartialEq)]
pub struct JobFile {
    pub job_id: String,
    pub circuits: Vec<Circuit>,
    /// at least 1; a number beyond 64 bits is the largest that fits
    pub shots: i64,
    pub meas_level: u8,
    /// `single` or `avg`
    pub meas_return: String,
}

struct Error {
    refusal: Refusal,
    loc: Vec<String>,
    input: String,
    input_type: &'static str,
}

/// The text as Python's `repr` writes a string
fn str_repr(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut repr = String::from(quote);
    for c in text.chars() {
        match c {
            '\\' => repr += "\\\\",
            '\n' => repr += "\\n",
            '\r' => repr += "\\r",
            '\t' => repr += "\\t",
            c if c == quote => {
                repr.push('\\');
                repr.push(c);
            }
            c if (c as u32) < 0x20 || (0x7f..0xa1).contains(&(c as u32)) => {
                repr += &format!("\\x{:02x}", c as u32);
            }
            c if matches!(
                c,
                '\u{2028}' | '\u{2029}' | '\u{200b}'..='\u{200f}' | '\u{feff}'
            ) =>
            {
                repr += &format!("\\u{:04x}", c as u32);
            }
            c => repr.push(c),
        }
    }
    repr.push(quote);
    repr
}

fn repr(value: &Json) -> String {
    match value {
        Json::Null => "None".to_owned(),
        Json::Bool(true) => "True".to_owned(),
        Json::Bool(false) => "False".to_owned(),
        Json::Int(digits) => digits.clone(),
        Json::Float(number) => bcc_config::pyjson::float_repr(*number),
        Json::Str(text) => str_repr(text),
        Json::Array(items) => {
            let items: Vec<String> = items.iter().map(repr).collect();
            format!("[{}]", items.join(", "))
        }
        Json::Object(entries) => {
            let entries: Vec<String> = entries
                .iter()
                .map(|(key, value)| format!("{}: {}", str_repr(key), repr(value)))
                .collect();
            format!("{{{}}}", entries.join(", "))
        }
    }
}

fn type_name(value: &Json) -> &'static str {
    match value {
        Json::Null => "NoneType",
        Json::Bool(_) => "bool",
        Json::Int(_) => "int",
        Json::Float(_) => "float",
        Json::Str(_) => "str",
        Json::Array(_) => "list",
        Json::Object(_) => "dict",
    }
}

/// A repr cut in its middle, as pydantic cuts one too long to show
fn truncated(repr: String) -> String {
    if repr.len() <= 50 {
        return repr;
    }
    let head = (0..=25).rev().find(|at| repr.is_char_boundary(*at));
    let tail = (repr.len() - 24..repr.len()).find(|at| repr.is_char_boundary(*at));
    format!(
        "{}...{}",
        &repr[..head.unwrap_or(0)],
        &repr[tail.unwrap_or(repr.len())..]
    )
}

#[derive(Default)]
struct Errors(Vec<Error>);

impl Errors {
    fn add(&mut self, loc: &[String], refusal: Refusal, input: &Json) {
        self.0.push(Error {
            refusal,
            loc: loc.to_vec(),
            input: truncated(repr(input)),
            input_type: type_name(input),
        });
    }

    fn refuse(&mut self, loc: &[String], kind: &'static str, message: &str, input: &Json) {
        let refusal = Refusal {
            kind,
            message: message.to_owned(),
            context: None,
        };
        self.add(loc, refusal, input);
    }

    /// The field's value, coerced, if the object has one that can be
    fn required<T>(
        &mut self,
        object: &IndexMap<String, Json>,
        loc: &[String],
        name: &str,
        read: impl FnOnce(&mut Self, &[String], &Json) -> Option<T>,
    ) -> Option<T> {
        let loc = [loc, &[name.to_owned()]].concat();
        match object.get(name) {
            Some(value) => read(self, &loc, value),
            None => {
                let input = Json::Object(object.clone());
                self.refuse(&loc, "missing", "Field required", &input);
                None
            }
        }
    }

    fn optional<T>(
        &mut self,
        object: &IndexMap<String, Json>,
        loc: &[String],
        name: &str,
        default: T,
        read: impl FnOnce(&mut Self, &[String], &Json) -> Option<T>,
    ) -> Option<T> {
        match object.get(name) {
            Some(value) => read(self, &[loc, &[name.to_owned()]].concat(), value),
            None => Some(default),
        }
    }

    fn coerced<T>(&mut self, loc: &[String], value: &Json, result: Coerced<T>) -> Option<T> {
        result.map_err(|refusal| self.add(loc, refusal, value)).ok()
    }

    fn forbid_extra(&mut self, object: &IndexMap<String, Json>, loc: &[String], known: &[&str]) {
        for (name, value) in object {
            if !known.contains(&name.as_str()) {
                let loc = [loc, std::slice::from_ref(name)].concat();
                self.refuse(
                    &loc,
                    "extra_forbidden",
                    "Extra inputs are not permitted",
                    value,
                );
            }
        }
    }

    fn object<'v>(
        &mut self,
        loc: &[String],
        value: &'v Json,
    ) -> Option<&'v IndexMap<String, Json>> {
        match value {
            Json::Object(entries) => Some(entries),
            _ => {
                self.refuse(loc, "model_type", "Input should be an object", value);
                None
            }
        }
    }

    fn text(&mut self, loc: &[String], value: &Json) -> Option<String> {
        self.coerced(loc, value, to_str(value))
    }

    fn circuit(&mut self, loc: &[String], value: &Json) -> Option<Circuit> {
        let object = self.object(loc, value)?;
        let name = self.required(object, loc, "name", Self::text);
        let qasm = self.required(object, loc, "qasm", Self::text);
        let num_clbits = self.optional(object, loc, "num_clbits", None, |errors, loc, value| {
            if *value == Json::Null {
                return Some(None);
            }
            let number = errors.coerced(loc, value, to_int(value))?;
            if number < 0 {
                let message = "Input should be greater than or equal to 0";
                errors.refuse(loc, "greater_than_equal", message, value);
                return None;
            }
            Some(Some(number))
        });
        let metadata =
            self.optional(
                object,
                loc,
                "metadata",
                Map::new(),
                |errors, loc, value| match value {
                    Json::Object(entries) => Some(
                        entries
                            .iter()
                            .map(|(key, value)| {
                                let value = serde_json::to_value(value).unwrap_or(Value::Null);
                                (key.clone(), value)
                            })
                            .collect(),
                    ),
                    _ => {
                        errors.refuse(loc, "dict_type", "Input should be an object", value);
                        None
                    }
                },
            );
        self.forbid_extra(object, loc, &["name", "qasm", "num_clbits", "metadata"]);
        Some(Circuit {
            name: name?,
            qasm: qasm?,
            num_clbits: num_clbits?,
            metadata: metadata?,
        })
    }

    fn circuits(&mut self, loc: &[String], value: &Json) -> Option<Vec<Circuit>> {
        let Json::Array(items) = value else {
            self.refuse(loc, "list_type", "Input should be a valid array", value);
            return None;
        };
        if items.is_empty() {
            let message = "List should have at least 1 item after validation, not 0";
            self.refuse(loc, "too_short", message, value);
            return None;
        }
        let circuits: Vec<Option<Circuit>> = items
            .iter()
            .enumerate()
            .map(|(index, item)| self.circuit(&[loc, &[index.to_string()]].concat(), item))
            .collect();
        circuits.into_iter().collect()
    }

    fn params(&mut self, loc: &[String], value: &Json) -> Option<JobFile> {
        if matches!(value, Json::Object(entries) if entries.contains_key("qobj")) {
            let message = format!("Value error, {QOBJ_REFUSAL}");
            self.refuse(loc, "value_error", &message, value);
            return None;
        }
        let object = self.object(loc, value)?;
        let circuits = self.required(object, loc, "circuits", Self::circuits);
        let shots = self.required(object, loc, "shots", |errors, loc, value| {
            let shots = errors.coerced(loc, value, to_int(value))?;
            if shots <= 0 {
                let message = "Input should be greater than 0";
                errors.refuse(loc, "greater_than", message, value);
                return None;
            }
            Some(shots)
        });
        let meas_level = self.optional(object, loc, "meas_level", 2, |errors, loc, value| {
            let level = match value {
                Json::Int(digits) => digits.parse::<f64>().ok(),
                Json::Float(number) => Some(*number),
                Json::Bool(flag) => Some(f64::from(u8::from(*flag))),
                _ => None,
            };
            match level {
                Some(1.0) => Some(1),
                Some(2.0) => Some(2),
                _ => {
                    errors.refuse(loc, "literal_error", "Input should be 1 or 2", value);
                    None
                }
            }
        });
        let meas_return = self.optional(
            object,
            loc,
            "meas_return",
            "single".to_owned(),
            |errors, loc, value| match value {
                Json::Str(text) if text == "single" || text == "avg" => Some(text.clone()),
                _ => {
                    let message = "Input should be 'single' or 'avg'";
                    errors.refuse(loc, "literal_error", message, value);
                    None
                }
            },
        );
        let known = ["circuits", "shots", "meas_level", "meas_return"];
        self.forbid_extra(object, loc, &known);
        Some(JobFile {
            job_id: String::new(),
            circuits: circuits?,
            shots: shots?,
            meas_level: meas_level?,
            meas_return: meas_return?,
        })
    }

    fn job_file(&mut self, value: &Json) -> Option<JobFile> {
        let object = self.object(&[], value)?;
        let job_id = self.required(object, &[], "job_id", Self::text);
        let params = self.required(object, &[], "params", Self::params);
        self.forbid_extra(object, &[], &["job_id", "params"]);
        Some(JobFile {
            job_id: job_id?,
            ..params?
        })
    }

    fn render(&self) -> String {
        let count = self.0.len();
        let plural = if count == 1 { "" } else { "s" };
        let mut text = format!("{count} validation error{plural} for JobFile");
        for error in &self.0 {
            if !error.loc.is_empty() {
                text += &format!("\n{}", error.loc.join("."));
            }
            let kind = error.refusal.kind;
            text += &format!(
                "\n  {} [type={kind}, input_value={}, input_type={}]\n    For further \
                 information visit https://errors.pydantic.dev/2.14/v/{kind}",
                error.refusal.message, error.input, error.input_type
            );
        }
        text
    }
}

/// The bytes as Python's `repr` writes them
fn bytes_repr(bytes: &[u8]) -> String {
    let quote = if bytes.contains(&b'\'') && !bytes.contains(&b'"') {
        '"'
    } else {
        '\''
    };
    let mut repr = format!("b{quote}");
    for byte in bytes {
        match *byte {
            b'\\' => repr += "\\\\",
            b'\n' => repr += "\\n",
            b'\r' => repr += "\\r",
            b'\t' => repr += "\\t",
            byte if byte as char == quote => {
                repr.push('\\');
                repr.push(quote);
            }
            0x20..0x7f => repr.push(*byte as char),
            byte => repr += &format!("\\x{byte:02x}"),
        }
    }
    repr.push(quote);
    repr
}

impl JobFile {
    /// Reads a job file, or gives pydantic's message of what is wrong with it
    pub fn from_json(bytes: &[u8]) -> Result<Self, String> {
        let value = json::parse(bytes, Dialect::Pydantic).map_err(|error| {
            let (line, column) = error.line_and_column(bytes);
            format!(
                "1 validation error for JobFile\n  Invalid JSON: {} at line {line} column \
                 {column} [type=json_invalid, input_value={}, input_type=bytes]\n    For \
                 further information visit https://errors.pydantic.dev/2.14/v/json_invalid",
                error.message,
                truncated(bytes_repr(bytes))
            )
        })?;
        let mut errors = Errors::default();
        match errors.job_file(&value) {
            Some(job) if errors.0.is_empty() => Ok(job),
            _ => Err(errors.render()),
        }
    }
}
