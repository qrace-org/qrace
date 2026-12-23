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

use rfqontrol_error::{Detail, ErrorKind, Result};
use rfqontrol_qasm::ast::{
    self, BinaryOperator, ClassicalType, ClassicalTypeKind, Expression, ExpressionKind, Identifier,
    IndexElement, IndexItem, Measurement, Operand, QuantumGateModifier, RangeDefinition, Span,
    Statement, StatementKind, SubroutineArgument,
};

use super::bits::{BitState, get_flags_value};
use super::flow::Jump;
use super::registers::{MAX_SIZE, Registers};
use super::values::{Value, Variables};
use super::{Converter, MAX_DEPTH, get_count, get_error};

/// `def name(arguments) -> return_type { body }`
pub(super) struct Subroutine {
    arguments: Vec<SubroutineArgument>,
    return_type: Option<ClassicalType>,
    body: Vec<Statement>,
    /// The file it is written in; none for the program itself.
    file: Option<Rc<str>>,
}

/// A call of a subroutine that is being done.
#[derive(Clone)]
pub(super) struct Frame {
    name: String,
    return_type: Option<ClassicalType>,
    /// The labels of the bits that a measurement the subroutine returns is kept in.
    bits: Option<Vec<String>>,
    value: Option<Value>,
    /// The bits it returned that are not a measurement.
    states: Option<Vec<BitState>>,
    has_measured: bool,
}

/// What a call of a subroutine came to.
pub(super) struct Returned {
    pub(super) value: Option<Value>,
    /// The bits it returned that are not a measurement: what each was.
    pub(super) bits: Option<Vec<BitState>>,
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
            file: self.file.clone(),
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

    /// Whether an expression is a call of a subroutine that returns a bit, and nothing more.
    pub(super) fn is_measuring_call(&self, expression: &Expression) -> bool {
        let Some((name, _)) = self.get_call(expression) else {
            return false;
        };
        let return_type = self.subroutines[&name.name].return_type.as_ref();
        return_type.is_some_and(is_bit)
    }

    /// What an expression comes to, after the subroutines it calls are done.
    pub(super) fn get_given(&mut self, expression: &Expression) -> Result<Value> {
        self.prepare(expression)?;
        self.check_is_known(expression, "a value from")?;
        self.variables.get_value(expression)
    }

    /// Does the subroutines that an expression calls, in the order they are written, and
    /// keeps what each returns for when the expression is worked out.
    pub(super) fn prepare(&mut self, expression: &Expression) -> Result<()> {
        let has_calls = !self.subroutines.is_empty() || !self.pulses.bodies.is_empty();
        let is_timed = super::timing::has_duration_of(expression);
        if (!has_calls && !self.has_bit_values && !is_timed) || self.has_ended {
            return Ok(());
        }
        if self.prepare_bits(expression)? {
            return Ok(());
        }
        match &expression.kind {
            ExpressionKind::DurationOf { target } => {
                let seconds = self.get_duration_of(expression.span, target)?;
                self.variables
                    .set_result(expression.span, Value::Duration(seconds));
                Ok(())
            }
            ExpressionKind::FunctionCall { name, arguments } => {
                if !self.subroutines.contains_key(&name.name) {
                    // What a frame is at is read as a call is done: before the expression.
                    let read = self.get_frame_read(expression.span, &name.name, arguments)?;
                    if let Some(value) = read {
                        self.variables.set_result(expression.span, value);
                        return Ok(());
                    }
                    return self.prepare_all(arguments);
                }
                let return_type = self.subroutines[&name.name].return_type.clone();
                // A call does the calls among its own arguments.
                let returned = self.call(expression.span, name, arguments, None)?;
                if self.has_ended {
                    return Ok(());
                }
                if let Some(ClassicalTypeKind::BitType { size }) =
                    return_type.as_ref().map(|kind| &kind.kind)
                {
                    let flags = returned.bits.as_ref().and_then(|states| {
                        let flags = states.iter().map(|state| match state {
                            BitState::Known(flag) => Some(*flag),
                            _ => None,
                        });
                        flags.collect::<Option<Vec<bool>>>()
                    });
                    let value = flags.and_then(|flags| get_flags_value(&flags, size.is_some()));
                    let Some(value) = value else {
                        if returned.has_measured {
                            let message = format!(
                                "a value from what '{}' measures is not converted yet: what \
                                 is measured is not known before the program is run",
                                name.name
                            );
                            let detail = Detail::MeasuredValue {
                                name: name.name.clone(),
                                gate: None,
                            };
                            let error =
                                get_error(ErrorKind::Unsupported, expression.span, &message);
                            return Err(error.with_detail(detail));
                        }
                        let message = format!(
                            "a value from the bits that '{called}' returns is not converted \
                             yet when they are measured, or more than a whole number holds. \
                             Give them to bits first, as 'c = {called}(...);' does",
                            called = name.name
                        );
                        return Err(get_error(ErrorKind::Unsupported, expression.span, &message));
                    };
                    self.variables.set_result(expression.span, value);
                    return Ok(());
                }
                let Some(value) = returned.value else {
                    let message = format!("the subroutine '{}' returns no value", name.name);
                    return Err(get_error(
                        ErrorKind::InvalidInput,
                        expression.span,
                        &message,
                    ));
                };
                self.variables.set_result(expression.span, value);
                Ok(())
            }
            ExpressionKind::BinaryExpression { op, lhs, rhs } => {
                self.prepare(lhs)?;
                // As the right side of '&&' and '||' is not looked at when the left side
                // decides, what it calls is not done then.
                let decides = match op {
                    BinaryOperator::And => Some(false),
                    BinaryOperator::Or => Some(true),
                    _ => None,
                };
                // What is measured decides nothing here.
                if let Some(decides) = decides
                    && !self.has_ended
                    && self.get_measured(lhs).is_none()
                    && self.variables.get_value(lhs)?.get_flag() == Some(decides)
                {
                    return Ok(());
                }
                self.prepare(rhs)
            }
            ExpressionKind::Concatenation { lhs, rhs } => {
                self.prepare(lhs)?;
                self.prepare(rhs)
            }
            ExpressionKind::UnaryExpression { expression, .. } => self.prepare(expression),
            ExpressionKind::Cast {
                classical_type,
                argument,
            } => {
                self.prepare_type(classical_type)?;
                self.prepare(argument)
            }
            ExpressionKind::IndexExpression { collection, index } => {
                self.prepare(collection)?;
                self.prepare_index(index)
            }
            ExpressionKind::ArrayLiteral { values } => self.prepare_all(values),
            _ => Ok(()),
        }
    }

    fn prepare_all(&mut self, expressions: &[Expression]) -> Result<()> {
        expressions
            .iter()
            .try_for_each(|expression| self.prepare(expression))
    }

    fn prepare_index(&mut self, index: &IndexElement) -> Result<()> {
        match index {
            IndexElement::DiscreteSet(set) => self.prepare_all(&set.values),
            IndexElement::Items(items) => items.iter().try_for_each(|item| match item {
                IndexItem::Expression(expression) => self.prepare(expression),
                IndexItem::RangeDefinition(range) => self.prepare_range(range),
            }),
        }
    }

    pub(super) fn prepare_range(&mut self, range: &RangeDefinition) -> Result<()> {
        let parts = [&range.start, &range.step, &range.end];
        parts
            .into_iter()
            .flatten()
            .try_for_each(|part| self.prepare(part))
    }

    pub(super) fn prepare_operand(&mut self, operand: &Operand) -> Result<()> {
        match operand {
            Operand::Identifier(_) => Ok(()),
            Operand::IndexedIdentifier(indexed) => indexed
                .indices
                .iter()
                .try_for_each(|index| self.prepare_index(index)),
        }
    }

    fn prepare_operands(&mut self, operands: &[Operand]) -> Result<()> {
        operands
            .iter()
            .try_for_each(|operand| self.prepare_operand(operand))
    }

    /// Does the subroutines that the expressions of a statement call. A statement with a
    /// body has them done when each of its expressions is worked out, which may be many
    /// times, and one that is a call or is given a call does it itself.
    pub(super) fn prepare_statement(&mut self, statement: &Statement) -> Result<()> {
        // A statement of a calibration, and not of a subroutine that it calls.
        let is_of_calibration = self
            .pulses
            .bodies
            .last()
            .is_some_and(|body| body.calls == self.frames.len());
        let prepare_given = |converter: &mut Self, value: &Expression| {
            if converter.get_call(value).is_some() {
                return Ok(());
            }
            converter.prepare(value)
        };
        if let StatementKind::ClassicalDeclaration { classical_type, .. }
        | StatementKind::ConstantDeclaration { classical_type, .. }
        | StatementKind::IODeclaration { classical_type, .. } = &statement.kind
        {
            self.prepare_type(classical_type)?;
        }
        match &statement.kind {
            StatementKind::QubitDeclaration {
                size: Some(size), ..
            } => self.prepare(size),
            StatementKind::QuantumGate {
                modifiers,
                arguments,
                qubits,
                duration,
                ..
            } => {
                self.prepare_modifiers(modifiers)?;
                self.prepare_all(arguments)?;
                self.prepare_operands(qubits)?;
                duration
                    .iter()
                    .try_for_each(|duration| self.prepare(duration))
            }
            StatementKind::QuantumPhase {
                modifiers,
                argument,
                qubits,
            } => {
                self.prepare_modifiers(modifiers)?;
                self.prepare(argument)?;
                self.prepare_operands(qubits)
            }
            StatementKind::QuantumMeasurementStatement { measure, target } => {
                self.prepare_measurement(measure)?;
                target
                    .iter()
                    .try_for_each(|target| self.prepare_operand(target))
            }
            StatementKind::QuantumBarrier { qubits }
            | StatementKind::QuantumNop { operands: qubits } => self.prepare_operands(qubits),
            StatementKind::QuantumReset { qubits } => self.prepare_operand(qubits),
            StatementKind::DelayInstruction { duration, qubits } => {
                self.prepare(duration)?;
                self.prepare_operands(qubits)
            }
            StatementKind::ClassicalDeclaration {
                init_expression: Some(ast::Value::Expression(value)),
                ..
            }
            | StatementKind::ConstantDeclaration {
                init_expression: ast::Value::Expression(value),
                ..
            } => prepare_given(self, value),
            StatementKind::ClassicalDeclaration {
                init_expression: Some(ast::Value::Measurement(measure)),
                ..
            } => self.prepare_measurement(measure),
            StatementKind::ClassicalAssignment { lvalue, rvalue, .. } => {
                self.prepare_operand(lvalue)?;
                prepare_given(self, rvalue)
            }
            StatementKind::AliasStatement { value, .. }
            | StatementKind::Box {
                duration: Some(value),
                ..
            } => self.prepare(value),
            // 'play' and the like, and a capture that a 'defcal' returns.
            StatementKind::ExpressionStatement { expression: value }
            | StatementKind::ReturnStatement {
                expression: Some(ast::Value::Expression(value)),
            } if is_of_calibration => prepare_given(self, value),
            _ => Ok(()),
        }
    }

    /// Does the subroutines that the sizes of a type call.
    fn prepare_type(&mut self, classical_type: &ClassicalType) -> Result<()> {
        match &classical_type.kind {
            ClassicalTypeKind::IntType { size }
            | ClassicalTypeKind::UintType { size }
            | ClassicalTypeKind::FloatType { size }
            | ClassicalTypeKind::AngleType { size }
            | ClassicalTypeKind::BitType { size } => {
                size.iter().try_for_each(|size| self.prepare(size))
            }
            ClassicalTypeKind::ArrayType {
                base_type,
                dimensions,
            } => {
                self.prepare_type(base_type)?;
                self.prepare_all(dimensions)
            }
            _ => Ok(()),
        }
    }

    fn prepare_measurement(&mut self, measure: &Measurement) -> Result<()> {
        match measure {
            Measurement::QuantumMeasurement(measure) => self.prepare_operand(&measure.qubit),
            Measurement::QuantumCallExpression(_) => Ok(()),
        }
    }

    fn prepare_modifiers(&mut self, modifiers: &[QuantumGateModifier]) -> Result<()> {
        modifiers
            .iter()
            .filter_map(|modifier| modifier.argument.as_ref())
            .try_for_each(|argument| self.prepare(argument))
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
        let mut inside = self
            .variables
            .get_for_gate(BTreeMap::new(), !self.pulses.bodies.is_empty());
        let mut qubits = Vec::new();
        let mut bits_given = Vec::new();
        // The arrays that the body may change, by their name there and where the call is.
        let mut changed = Vec::new();
        for (argument, given) in subroutine.arguments.iter().zip(arguments) {
            match argument {
                SubroutineArgument::Classical(argument) => {
                    let name = &argument.name.name;
                    if let ClassicalTypeKind::BitType { size } = &argument.classical_type.kind {
                        let size = match size {
                            None => None,
                            Some(size) => Some(get_size(&inside, size)?),
                        };
                        let what = format!("the argument '{name}' of '{called}'");
                        let count = size.map(|size| size as usize);
                        let states = self.get_bit_states(&what, count, given, false)?;
                        bits_given.push((name.clone(), size, states));
                        continue;
                    }
                    if let Some((array, outer)) =
                        self.variables.get_argument_array(argument, given)?
                    {
                        if let Some(outer) = outer {
                            if changed.iter().any(|(_, other)| *other == outer) {
                                let message =
                                    format!("'{called}' is given '{outer}' to change twice");
                                return Err(invalid(given.span, &message));
                            }
                            changed.push((name.clone(), outer));
                        }
                        inside.add_given_array(name, array);
                        continue;
                    }
                    let value = self.get_given(given)?;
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
                        Some(size) => Some(get_size(&inside, size)?),
                    };
                    let name = &argument.name.name;
                    let is_named = matches!(
                        given.kind,
                        ExpressionKind::Identifier { .. }
                            | ExpressionKind::IndexExpression { .. }
                            | ExpressionKind::Concatenation { .. }
                    );
                    if !is_named {
                        let message = format!(
                            "the argument '{name}' of '{called}' is a qubit or a register of qubits"
                        );
                        return Err(invalid(given.span, &message));
                    }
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
        // Bits are given as every other value is: the body has bits of its own, which are
        // what those it was given were.
        for (name, size, states) in bits_given {
            let labels = self.registers.add_bits_here(&name, size);
            self.variables.add_bits(&name);
            self.set_bit_states(&labels, states);
        }
        self.frames.push(Frame {
            name: called.to_owned(),
            return_type: subroutine.return_type.clone(),
            bits,
            value: None,
            states: None,
            has_measured: false,
        });
        let result = self.add_from_file(Some(span), subroutine.file.as_ref(), |converter| {
            converter.add_statements(&subroutine.body)
        });
        let frame = self.frames.pop();
        self.registers.leave_subroutine(outer);
        let inside = std::mem::replace(&mut self.variables, outside);
        for (name, outer) in &changed {
            self.variables.set_from_argument(outer, &inside, name);
        }
        self.jump = None;
        result?;

        let (value, states, has_measured) = frame.map_or((None, None, false), |frame| {
            (frame.value, frame.states, frame.has_measured)
        });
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
            bits: states,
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
                if let ClassicalTypeKind::BitType { size } = &kind.kind {
                    let size = match size {
                        None => None,
                        Some(size) => Some(get_size(&self.variables, size)? as usize),
                    };
                    let what = format!("what '{name}' returns");
                    let states = self.get_bit_states(&what, size, expression, false)?;
                    if let Some(frame) = self.frames.last_mut() {
                        frame.states = Some(states);
                    }
                    self.jump = Some(Jump::Return);
                    return Ok(());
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

/// How many qubits or bits an argument or what is returned has, by its size.
fn get_size(variables: &Variables, size: &Expression) -> Result<u32> {
    let count = u32::try_from(variables.get_integer(size)?).ok();
    count
        .filter(|count| (1..=MAX_SIZE).contains(count))
        .ok_or_else(|| {
            let message = format!("a size is between 1 and {MAX_SIZE}");
            get_error(ErrorKind::InvalidInput, size.span, &message)
        })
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
