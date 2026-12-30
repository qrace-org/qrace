// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! What a program declares of its calibrations: the grammar, `extern` and each `defcal`.

use std::collections::BTreeMap;

use crate::error::{Detail, ErrorKind, Result};
use crate::qasm::ast::{
    CalibrationArgument, ClassicalType, ExpressionKind, Identifier, Span, Statement,
};

use super::calls::get_builtin_counts;
use super::{HARDWARE_PREFIX, get_argument_count, get_qubit_number};
use crate::schedule::convert::pulses::{Argument, Calibration, Target};
use crate::schedule::convert::values::Variables;
use crate::schedule::convert::{Converter, get_error};

const GRAMMAR: &str = "openpulse";

impl Converter<'_> {
    /// Accepts `extern` of a function that is built in, which changes nothing, and
    /// refuses any other: a program cannot bring functions of its own.
    pub(in crate::schedule::convert) fn check_extern(
        &self,
        span: Span,
        name: &Identifier,
        argument_count: usize,
    ) -> Result<()> {
        let function = name.name.as_str();
        let unknown = Detail::UnknownExtern {
            name: function.to_owned(),
        };
        let (message, detail) = match get_builtin_counts(function) {
            [] => (
                format!(
                    "'extern {function}' is not of a built-in function: only those, such as the \
                 ones that make waveforms and captures, can be declared"
                ),
                unknown,
            ),
            counts if !counts.contains(&argument_count) => {
                let detail = get_argument_count(function, counts, argument_count);
                let counts: Vec<String> = counts.iter().map(ToString::to_string).collect();
                (
                    format!(
                        "'extern {function}' is declared with {argument_count} arguments, and the \
                     built-in one takes {}",
                        counts.join(" or ")
                    ),
                    detail,
                )
            }
            _ => return Ok(()),
        };
        Err(get_error(ErrorKind::Unsupported, span, &message).with_detail(detail))
    }

    pub(in crate::schedule::convert) fn check_grammar(&self, span: Span, name: &str) -> Result<()> {
        if name == GRAMMAR {
            return Ok(());
        }
        let message = format!("the grammar '{name}' is not known; only \"{GRAMMAR}\" is");
        let detail = Detail::UnknownGrammar {
            name: name.to_owned(),
        };
        Err(get_error(ErrorKind::Unsupported, span, &message).with_detail(detail))
    }

    /// `defcal`: kept until a gate, a `measure` or a `reset` it is for is converted.
    pub(in crate::schedule::convert) fn add_calibration_definition(
        &mut self,
        span: Span,
        name: &Identifier,
        arguments: &[CalibrationArgument],
        qubits: &[Identifier],
        body: &[Statement],
    ) -> Result<()> {
        if self.variables.is_in_block() {
            let message = "a 'defcal' is outside every block";
            return Err(get_error(ErrorKind::InvalidInput, span, message));
        }
        // What the 'defcal' calls its arguments and qubits so far.
        let mut names = Vec::new();
        let (values, types) = self.get_defcal_arguments(arguments, &mut names)?;
        let targets = self.get_defcal_qubits(qubits, &mut names)?;
        self.pulses.calibrations.push(Calibration {
            name: name.name.clone(),
            arguments: values,
            qubits: targets,
            types,
            body: body.to_vec(),
            file: self.file.clone(),
        });
        Ok(())
    }

    /// The arguments of a `defcal`, and the type of each that is a name.
    fn get_defcal_arguments(
        &self,
        arguments: &[CalibrationArgument],
        names: &mut Vec<String>,
    ) -> Result<(Vec<Argument>, BTreeMap<String, ClassicalType>)> {
        let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let mut values = Vec::new();
        let mut types = BTreeMap::new();
        for argument in arguments {
            values.push(match argument {
                CalibrationArgument::Classical(argument) => {
                    note_defcal_name(names, &argument.name)?;
                    let name = argument.name.name.clone();
                    types.insert(name.clone(), argument.classical_type.clone());
                    Argument::Name(name)
                }
                CalibrationArgument::Expression(value) => {
                    if let ExpressionKind::Identifier { name } = &value.kind
                        && matches!(name.as_str(), "true" | "false")
                    {
                        let message = format!(
                            "a value among the arguments of a 'defcal' is a number, and \
                             '{name}' is none; 'bool <name>' takes either"
                        );
                        return Err(invalid(value.span, &message));
                    }
                    Argument::Value(self.variables.get_angle(value)?)
                }
                CalibrationArgument::Quantum(argument) => {
                    let message = "a qubit of a 'defcal' is written after its arguments";
                    return Err(invalid(argument.span, message));
                }
            });
        }
        Ok((values, types))
    }

    /// The qubits a `defcal` is for.
    fn get_defcal_qubits(
        &mut self,
        qubits: &[Identifier],
        names: &mut Vec<String>,
    ) -> Result<Vec<Target>> {
        let mut targets = Vec::new();
        for qubit in qubits {
            note_defcal_name(names, qubit)?;
            targets.push(match qubit.name.strip_prefix(HARDWARE_PREFIX) {
                Some(number) => {
                    let number = get_qubit_number(qubit, number)?;
                    Target::Qubit(self.registers.get_element(number, qubit.span)?)
                }
                None => Target::Any(qubit.name.clone()),
            });
        }
        Ok(targets)
    }
}

/// Refuses a name that a `defcal` has twice or cannot have, and notes it.
fn note_defcal_name(names: &mut Vec<String>, identifier: &Identifier) -> Result<()> {
    if names.contains(&identifier.name) {
        let message = format!("the 'defcal' has '{}' twice", identifier.name);
        return Err(get_error(
            ErrorKind::InvalidInput,
            identifier.span,
            &message,
        ));
    }
    Variables::check_name(identifier)?;
    names.push(identifier.name.clone());
    Ok(())
}
