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

//! Converts subroutines: `def name(arguments) -> type { body }`, and calls of them. The body
//! of a subroutine is done where it is called, while the program is converted.

use std::collections::BTreeMap;
use std::rc::Rc;

use rfqontrol_error::{ErrorKind, Result};
use rfqontrol_qasm::ast::{
    self, ClassicalType, ClassicalTypeKind, Expression, ExpressionKind, Identifier, Span,
    Statement, SubroutineArgument,
};

use super::flow::Jump;
use super::registers::{MAX_SIZE, Registers};
use super::values::{Value, Variables};
use super::{Converter, MAX_DEPTH, get_count, get_error};

/// `def name(arguments) -> return_type { body }`
pub(super) struct Subroutine {
    arguments: Vec<SubroutineArgument>,
    return_type: Option<ClassicalType>,
    body: Vec<Statement>,
}

/// A call of a subroutine that is being done.
pub(super) struct Frame {
    name: String,
    return_type: Option<ClassicalType>,
    /// The labels of the bits that a measurement the subroutine returns is kept in.
    bits: Option<Vec<String>>,
    value: Option<Value>,
    has_measured: bool,
}

/// What a call of a subroutine came to.
pub(super) struct Returned {
    pub(super) value: Option<Value>,
    /// Whether it returned a measurement, which is in the bits the call was given.
    pub(super) has_measured: bool,
}

impl Converter<'_> {
    /// Defines `def name(arguments) -> return_type { body }`.
    pub(super) fn add_subroutine(
        &mut self,
        name: &Identifier,
        arguments: &[SubroutineArgument],
        return_type: Option<&ClassicalType>,
        body: &[Statement],
    ) -> Result<()> {
        let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
        if self.variables.is_in_block() {
            let message = "subroutines are defined outside every block";
            return Err(invalid(name.span, message));
        }
        self.check_is_new(name)?;
        let mut names: Vec<&str> = Vec::new();
        for argument in arguments {
            let identifier = get_argument_name(argument);
            Variables::check_name(identifier)?;
            if names.contains(&identifier.name.as_str()) {
                let message = format!(
                    "the subroutine '{}' has '{}' twice",
                    name.name, identifier.name
                );
                return Err(invalid(identifier.span, &message));
            }
            names.push(&identifier.name);
        }
        let subroutine = Subroutine {
            arguments: arguments.to_vec(),
            return_type: return_type.cloned(),
            body: body.to_vec(),
        };
        self.subroutines
            .insert(name.name.clone(), Rc::new(subroutine));
        self.variables.add_subroutine(&name.name);
        Ok(())
    }

    /// The name and the arguments of an expression that is a call of a subroutine and nothing
    /// more.
    pub(super) fn get_call<'a>(
        &self,
        expression: &'a Expression,
    ) -> Option<(&'a Identifier, &'a [Expression])> {
        match &expression.kind {
            ExpressionKind::FunctionCall { name, arguments }
                if self.subroutines.contains_key(&name.name) =>
            {
                Some((name, arguments))
            }
            _ => None,
        }
    }

    /// What an expression comes to: it may be a call of a subroutine, which is then done.
    pub(super) fn get_given(&mut self, expression: &Expression) -> Result<Value> {
        let Some((name, arguments)) = self.get_call(expression) else {
            self.check_is_known(expression, "a value from")?;
            return self.variables.get_value(expression);
        };
        let returned = self.call(expression.span, name, arguments, None)?;
        returned.value.ok_or_else(|| {
            let message = format!("the subroutine '{}' returns no value", name.name);
            get_error(ErrorKind::InvalidInput, expression.span, &message)
        })
    }

    /// Does the body of a subroutine with the arguments it is given. `bits` are the labels of
    /// the bits that a measurement it returns is kept in.
    pub(super) fn call(
        &mut self,
        span: Span,
        name: &Identifier,
        arguments: &[Expression],
        bits: Option<Vec<String>>,
    ) -> Result<Returned> {
        let called = name.name.as_str();
        let invalid = |span: Span, message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let Some(subroutine) = self.subroutines.get(called).map(Rc::clone) else {
            let message = format!("there is no subroutine named '{called}'");
            return Err(invalid(name.span, &message));
        };
        if arguments.len() != subroutine.arguments.len() {
            let message = format!(
                "'{called}' takes {}, not {}",
                get_count(subroutine.arguments.len(), "argument", "arguments"),
                arguments.len()
            );
            return Err(invalid(name.span, &message));
        }
        if self.frames.len() >= MAX_DEPTH {
            let message = format!("subroutines that call one another more than {MAX_DEPTH} deep");
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
        self.count_run(span)?;

        // The arguments are worked out where the call is, and seen where the body is.
        let mut inside = self.variables.get_for_gate(BTreeMap::new());
        let mut qubits = Vec::new();
        for (argument, given) in subroutine.arguments.iter().zip(arguments) {
            match argument {
                SubroutineArgument::Classical(argument) => {
                    self.check_is_known(given, "a value from")?;
                    let value = self.variables.get_value(given)?;
                    let identifier = Identifier {
                        span: given.span,
                        name: argument.name.name.clone(),
                    };
                    let what = "argument";
                    inside.add_given(&argument.classical_type, &identifier, value, what, false)?;
                }
                SubroutineArgument::Quantum(argument) => {
                    let size = match &argument.size {
                        None => None,
                        Some(size) => {
                            let count = inside.get_integer(size)?;
                            let count = u32::try_from(count).ok();
                            Some(
                                count
                                    .filter(|count| (1..=MAX_SIZE).contains(count))
                                    .ok_or_else(|| {
                                        let message = format!("a size is between 1 and {MAX_SIZE}");
                                        invalid(size.span, &message)
                                    })?,
                            )
                        }
                    };
                    let name = &argument.name.name;
                    let value = self
                        .registers
                        .get_argument(name, size, given, &self.variables)?;
                    qubits.push((name.clone(), value));
                }
            }
        }
        let given: Vec<_> = qubits.iter().map(|(_, value)| value.clone()).collect();
        let mut seen = Registers::get_argument_qubits(&given);
        seen.sort_unstable();
        if seen.windows(2).any(|pair| pair[0] == pair[1]) {
            let message = format!("'{called}' is given one qubit twice");
            return Err(invalid(span, &message));
        }

        let outside = std::mem::replace(&mut self.variables, inside);
        let outer = self.registers.enter_subroutine();
        for (name, value) in qubits {
            self.registers.add_argument(&name, value);
        }
        self.frames.push(Frame {
            name: called.to_owned(),
            return_type: subroutine.return_type.clone(),
            bits,
            value: None,
            has_measured: false,
        });
        let result = self.add_statements(&subroutine.body);
        let frame = self.frames.pop();
        self.registers.leave_subroutine(outer);
        self.variables = outside;
        self.jump = None;
        result?;

        let (value, has_measured) =
            frame.map_or((None, false), |frame| (frame.value, frame.has_measured));
        let returns_value = subroutine
            .return_type
            .as_ref()
            .is_some_and(|kind| !is_bit(kind));
        if returns_value && value.is_none() && !self.has_ended {
            let message = format!("the subroutine '{called}' ended without the value it returns");
            return Err(invalid(span, &message));
        }
        Ok(Returned {
            value,
            has_measured,
        })
    }

    /// `return;`, `return value;` or `return measure qubits;` in a subroutine.
    pub(super) fn add_return(&mut self, span: Span, returned: Option<&ast::Value>) -> Result<()> {
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        let Some(frame) = self.frames.last() else {
            return Err(invalid("'return' outside a subroutine"));
        };
        let name = frame.name.clone();
        let return_type = frame.return_type.clone();
        let bits = frame.bits.clone();
        match (returned, return_type) {
            (None, None) => {}
            (None, Some(_)) => {
                let message = format!("the subroutine '{name}' returns a value");
                return Err(invalid(&message));
            }
            (Some(_), None) => {
                let message = format!("the subroutine '{name}' returns nothing");
                return Err(invalid(&message));
            }
            (Some(ast::Value::Measurement(measure)), Some(kind)) => {
                if !is_bit(&kind) {
                    return Err(invalid("a measurement is returned as a bit"));
                }
                let qubits = self.get_measured_qubits(span, measure)?;
                self.add_measurement_into(span, qubits, bits)?;
                if let Some(frame) = self.frames.last_mut() {
                    frame.has_measured = true;
                }
            }
            (Some(ast::Value::Expression(expression)), Some(kind)) => {
                if is_bit(&kind) {
                    let message = "a subroutine that returns a bit that is not 'measure' of \
                                   qubits is not converted yet";
                    return Err(get_error(ErrorKind::Unsupported, expression.span, message));
                }
                let value = self.get_given(expression)?;
                let what = format!("what '{name}' returns");
                let value = self
                    .variables
                    .get_as(&kind, value, expression.span, &what)?;
                if let Some(frame) = self.frames.last_mut() {
                    frame.value = Some(value);
                }
            }
        }
        self.jump = Some(Jump::Return);
        Ok(())
    }
}

fn is_bit(classical_type: &ClassicalType) -> bool {
    matches!(classical_type.kind, ClassicalTypeKind::BitType { .. })
}

fn get_argument_name(argument: &SubroutineArgument) -> &Identifier {
    match argument {
        SubroutineArgument::Classical(argument) => &argument.name,
        SubroutineArgument::Quantum(argument) => &argument.name,
    }
}
