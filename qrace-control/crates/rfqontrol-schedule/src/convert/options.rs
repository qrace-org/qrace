// This code is part of rfqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! The numbers of a program: what an expression of constants comes to.

//! What a program is given when it is converted: the values of its inputs, and the files it
//! includes.

use std::collections::BTreeMap;
use std::rc::Rc;

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_qasm::ast::{
    ClassicalType, ClassicalTypeKind, Expression, IOKeyword, Identifier, Span, Statement,
    StatementKind,
};
use rfqontrol_qasm::parse;
use serde::{Deserialize, Serialize};

use super::tracks::Tracks;
use super::{Converter, MAX_DEPTH, get_error};
use crate::pulse::PulseOperation;
use crate::schedule::Schedule;

/// What a program is given when it is converted. It is made with `default()` and then given
/// its fields, as more may be added.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub struct ConversionOptions {
    /// The value of each `input` of the program, by its name.
    pub inputs: BTreeMap<String, Input>,
    /// The text of each file the program includes, by the name it is included as. The gate
    /// libraries `stdgates.inc` and `qelib1.inc` are known without being given.
    pub includes: BTreeMap<String, String>,
    /// How long `1dt` is, in seconds: the time step of the hardware the program is for. A
    /// program that uses `dt` is `Unsupported` without it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_step: Option<f64>,
}

impl ConversionOptions {
    /// Reads options from JSON: `{"inputs": {"theta": 0.5}, "includes": {"my.inc": "..."}}`,
    /// either of which may be left out.
    pub fn from_json(text: &str) -> Result<Self> {
        let invalid = |fault: String| {
            let message = format!("the conversion options cannot be read: {fault}");
            Error::new(ErrorKind::InvalidInput, message)
        };
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|error| invalid(error.to_string()))?;
        if !value.is_object() {
            return Err(invalid("expected an object".to_owned()));
        }
        if let Some(inputs) = value.get("inputs").and_then(serde_json::Value::as_object) {
            let is_value = |value: &serde_json::Value| value.is_number() || value.is_boolean();
            if let Some((name, _)) = inputs.iter().find(|(_, value)| !is_value(value)) {
                let fault =
                    format!("the value of the input '{name}' is not a number, true or false");
                return Err(Error::new(ErrorKind::InvalidInput, fault));
            }
        }
        serde_json::from_value(value).map_err(|error| invalid(error.to_string()))
    }
}

/// The value of an `input` of a program. A duration is a number of seconds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Input {
    Bool(bool),
    Integer(i64),
    Float(f64),
}

/// An error of a file, at the place the file is used from, that says where in the file.
///
/// `file` is none for the program itself, which a file uses a definition of.
pub(super) fn get_error_in_file(error: Error, file: Option<&str>, span: Span) -> Error {
    get_error(error.kind, span, &get_message_in_file(&error, file))
}

fn get_message_in_file(error: &Error, file: Option<&str>) -> String {
    let place = error.position.map_or_else(String::new, |position| {
        format!(", line {}, column {}", position.line, position.column)
    });
    match file {
        Some(file) => format!("in '{file}'{place}: {}", error.message),
        None => format!("in the program{place}: {}", error.message),
    }
}

impl Converter<'_> {
    /// Declares `input <type> <identifier>;`, which is a constant of the value that was
    /// given, or `output <type> <identifier>;`, which for bits is a declaration of them.
    pub(super) fn add_io(
        &mut self,
        span: Span,
        keyword: IOKeyword,
        classical_type: &ClassicalType,
        identifier: &Identifier,
    ) -> Result<()> {
        let name = &identifier.name;
        if keyword == IOKeyword::Input {
            self.check_is_at_top(span, "an 'input' declaration")?;
        }
        self.check_is_new(identifier)?;
        if keyword == IOKeyword::Output {
            let ClassicalTypeKind::BitType { size } = &classical_type.kind else {
                let message = "an 'output' that is not of bits is not converted yet";
                return Err(get_error(ErrorKind::Unsupported, span, message));
            };
            self.registers
                .add_bits(identifier, size.as_deref(), &self.variables)?;
            self.variables.add_bits(name);
            return Ok(());
        }
        let Some(input) = self.options.inputs.get(name).copied() else {
            let message = format!("the input '{name}' is given no value");
            return Err(get_error(
                ErrorKind::InvalidInput,
                identifier.span,
                &message,
            ));
        };
        self.used_inputs.insert(name.clone());
        self.variables.add_input(classical_type, identifier, input)
    }

    /// Does the statements of a file the program includes, where it includes it.
    pub(super) fn add_include(&mut self, span: Span, filename: &str) -> Result<()> {
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        self.check_is_at_top(span, "'include'")?;
        let Some(text) = self.options.includes.get(filename) else {
            let message = format!(
                "the file '{filename}' is included and was not given: the files of a program \
                 are given with it, by name"
            );
            return Err(invalid(&message));
        };
        if self.included.iter().any(|open| open == filename) {
            let message = format!("the file '{filename}' is included from inside itself");
            return Err(invalid(&message));
        }
        if self.included.len() >= MAX_DEPTH {
            let message = format!("files that include one another more than {MAX_DEPTH} deep");
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
        // The error of a file is at the place that includes it, and says where in the file.
        let wrap = |error: Error| get_error_in_file(error, Some(filename), span);
        let tree = parse(text).map_err(wrap)?;
        self.included.push(filename.to_owned());
        let outer = self.file.replace(Rc::from(filename));
        let result = self.add_statements(&tree.statements);
        self.file = outer;
        self.included.pop();
        result.map_err(wrap)
    }

    /// Does `add`, which is of the body of a subroutine or a calibration that is written in
    /// `file`. An error of a body that is in another file than what uses it is at `span`,
    /// where it is used, if that is known, and says where in the file.
    pub(super) fn add_from_file<T>(
        &mut self,
        span: Option<Span>,
        file: Option<&Rc<str>>,
        add: impl FnOnce(&mut Self) -> Result<T>,
    ) -> Result<T> {
        let is_same = self.file.as_deref() == file.map(|file| &**file);
        let outer = std::mem::replace(&mut self.file, file.cloned());
        let result = add(self);
        self.file = outer;
        if is_same {
            return result;
        }
        let file = file.map(|file| &**file);
        result.map_err(|error| match span {
            Some(span) => get_error_in_file(error, file, span),
            None => Error::new(error.kind, get_message_in_file(&error, file)),
        })
    }

    /// Refuses a statement of the top of a program that is in a block. The parser refuses it
    /// in a branch, a loop and a definition; a block on its own it reads as the reference
    /// parser does.
    fn check_is_at_top(&self, span: Span, what: &str) -> Result<()> {
        if !self.registers.is_in_block() {
            return Ok(());
        }
        let message =
            format!("{what} belongs at the top of a program, outside every block and definition");
        Err(get_error(ErrorKind::InvalidInput, span, &message))
    }

    /// Declares an input that is after the `end` of a program: what a program is given does
    /// not depend on where it ends.
    pub(super) fn add_input_after_end(&mut self, statement: &Statement) -> Result<()> {
        if let StatementKind::IODeclaration {
            io_identifier: IOKeyword::Input,
            classical_type,
            identifier,
        } = &statement.kind
        {
            self.add_io(statement.span, IOKeyword::Input, classical_type, identifier)?;
        }
        Ok(())
    }

    /// Refuses a time step that is not a length of time.
    pub(super) fn check_time_step(&self) -> Result<()> {
        match self.options.time_step {
            Some(time_step) if !time_step.is_finite() || time_step <= 0.0 => Err(Error::new(
                ErrorKind::InvalidInput,
                "the time step is a number of seconds above 0",
            )),
            _ => Ok(()),
        }
    }

    /// Does `add`, which is given a duration, as a schedule of that length inside the
    /// schedule: it starts when every qubit it is on is free, and what follows on any of them
    /// waits for all of it. `what` is what it is called.
    pub(super) fn add_timed(
        &mut self,
        span: Span,
        what: &str,
        duration: &Expression,
        add: impl FnOnce(&mut Self) -> Result<()>,
    ) -> Result<()> {
        let seconds = self.variables.get_duration(duration)?;
        let name = format!(
            "{what} at line {}, column {}",
            span.start_line,
            span.start_column + 1
        );
        let mut inner = Schedule::new(&name, 1);
        inner.duration = Some(seconds);
        let mut tracks = Tracks::default();
        // What holds the length: every operation of the body that starts it starts with this.
        if seconds > 0.0 {
            let idle = PulseOperation::IdlePulse { duration: seconds };
            tracks.add(&mut inner, Some(&[]), idle);
        }
        let outer = std::mem::replace(&mut self.schedule, inner);
        let outer_tracks = std::mem::replace(&mut self.tracks, tracks);
        let result = add(self);
        let mut inner = std::mem::replace(&mut self.schedule, outer);
        let tracks = std::mem::replace(&mut self.tracks, outer_tracks);
        result?;
        self.schedule.clocks.append(&mut inner.clocks);
        let touched = tracks.get_touched();
        // One that is on no qubit holds nothing up.
        let is_on_none = touched.as_ref().is_some_and(Vec::is_empty);
        if is_on_none || inner.operations.is_empty() {
            return Ok(());
        }
        self.tracks
            .add(&mut self.schedule, touched.as_deref(), inner);
        Ok(())
    }

    /// Refuses a value that was given for an input the program does not have.
    pub(super) fn check_inputs(&self) -> Result<()> {
        let mut unused = self.options.inputs.keys();
        match unused.find(|name| !self.used_inputs.contains(*name)) {
            Some(name) => {
                let message = format!("the program has no input '{name}'");
                Err(Error::new(ErrorKind::InvalidInput, message))
            }
            None => Ok(()),
        }
    }
}
