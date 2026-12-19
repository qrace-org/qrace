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

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_qasm::ast::{ClassicalType, ClassicalTypeKind, IOKeyword, Identifier, Span};
use rfqontrol_qasm::parse;
use serde::{Deserialize, Serialize};

use super::{Converter, MAX_DEPTH, get_error};

/// What a program is given when it is converted.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ConversionOptions {
    /// The value of each `input` of the program, by its name.
    pub inputs: BTreeMap<String, Input>,
    /// The text of each file the program includes, by the name it is included as. The gate
    /// libraries `stdgates.inc` and `qelib1.inc` are known without being given.
    pub includes: BTreeMap<String, String>,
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
        self.used_inputs.push(name.clone());
        self.variables.add_input(classical_type, identifier, input)
    }

    /// Does the statements of a file the program includes, where it includes it.
    pub(super) fn add_include(&mut self, span: Span, filename: &str) -> Result<()> {
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let Some(text) = self.options.includes.get(filename) else {
            let message = format!(
                "the file '{filename}' is included and was not given: the files of a program \
                 are given with it, by name"
            );
            return Err(invalid(&message));
        };
        if self.include_depth >= MAX_DEPTH {
            let message = format!("files that include one another more than {MAX_DEPTH} deep");
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
        // The error of a file is at the place that includes it, and says where in the file.
        let wrap = |error: Error| {
            let place = error.position.map_or_else(String::new, |position| {
                format!(", line {}, column {}", position.line, position.column)
            });
            let message = format!("in '{filename}'{place}: {}", error.message);
            get_error(error.kind, span, &message)
        };
        let tree = parse(text).map_err(wrap)?;
        self.include_depth += 1;
        let result = self.add_statements(&tree.statements);
        self.include_depth -= 1;
        result.map_err(wrap)
    }

    /// Refuses a value that was given for an input the program does not have.
    pub(super) fn check_inputs(&self) -> Result<()> {
        let mut unused = self.options.inputs.keys();
        match unused.find(|name| !self.used_inputs.contains(name)) {
            Some(name) => {
                let message = format!("the program has no input '{name}'");
                Err(Error::new(ErrorKind::InvalidInput, message))
            }
            None => Ok(()),
        }
    }
}
