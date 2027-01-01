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

//! The statements that a calibration has, or has in its own way: declarations, captures and
//! waits.

use crate::error::{Detail, Error, ErrorKind, Result};
use crate::qasm::ast::{
    self, Annotation, AssignmentOperator, ClassicalType, ClassicalTypeKind, Expression,
    ExpressionKind, Identifier, Operand, Span, Statement, StatementKind,
};

use super::captures::{get_capture_target, is_capture, of_capture};
use super::frames::get_unknown_frame;
use super::{HARDWARE_PREFIX, NEW_FRAME, get_list, get_qubit_number};
use crate::schedule::convert::flow::Jump;
use crate::schedule::convert::{Converter, get_error, get_statement_name, rules};
use crate::schedule::pulse::PulseOperation;

/// What a calibration does to a frame, which measures nothing.
const FRAME_INSTRUCTIONS: &[&str] = &[
    "play",
    "set_scale",
    "shift_scale",
    "set_phase",
    "shift_phase",
    "set_frequency",
    "shift_frequency",
];

/// The annotations that say what a port and the clock of a frame are called in qblox-scheduler.
const ANNOTATIONS: &str = "qrace";

const PORT_ANNOTATION: &str = "qrace.port";

const CLOCK_ANNOTATION: &str = "qrace.clock";

impl Converter<'_> {
    /// Adds a statement that only a calibration has, or that it has in its own way, and says
    /// whether it did: one that it did not is added as it is anywhere in a program.
    // Kept apart, as what every nested statement goes through: it keeps a small frame.
    #[inline(never)]
    pub(in crate::schedule::convert) fn add_in_calibration(
        &mut self,
        statement: &Statement,
    ) -> Result<bool> {
        let Some(body) = self.pulses.bodies.last().cloned() else {
            return Ok(false);
        };
        let label = body.label.as_deref();
        let span = statement.span;
        let unsupported = |message: &str| get_error(ErrorKind::Unsupported, span, message);
        check_annotations(statement)?;
        match &statement.kind {
            StatementKind::Pragma { .. } => {}
            // A bit that is declared with what is captured into it.
            StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                init_expression:
                    Some(ast::Value::Expression(Expression {
                        kind: ExpressionKind::FunctionCall { name, arguments },
                        ..
                    })),
            } if is_capture(&name.name)
                && matches!(classical_type.kind, ClassicalTypeKind::BitType { .. }) =>
            {
                self.add_captured_declaration(span, classical_type, identifier, name, arguments)?;
            }
            StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                ..
            }
            | StatementKind::ConstantDeclaration {
                classical_type,
                identifier,
                ..
            } if !is_type_of_calibration(classical_type) => {
                self.check_is_not_declared(identifier)?;
                return Ok(false);
            }
            StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => {
                let value = init_expression.as_ref();
                self.add_calibration_variable(statement, classical_type, identifier, value)?;
            }
            StatementKind::ConstantDeclaration {
                classical_type,
                identifier,
                init_expression: ast::Value::Expression(value),
            } => self.add_declaration(span, classical_type, identifier, Some(value), None)?,
            StatementKind::ExpressionStatement {
                expression:
                    Expression {
                        kind: ExpressionKind::FunctionCall { name, arguments },
                        ..
                    },
            } if !self.subroutines.contains_key(&name.name) => {
                self.add_call(span, name, arguments)?
            }
            // A `return` in a subroutine that the calibration calls is the subroutine's.
            StatementKind::ReturnStatement { .. } if self.frames.len() > body.calls => {
                return Ok(false);
            }
            StatementKind::ReturnStatement { expression: None } => {
                self.jump = Some(Jump::Return);
            }
            StatementKind::ReturnStatement {
                expression:
                    Some(ast::Value::Expression(Expression {
                        kind: ExpressionKind::FunctionCall { name, arguments },
                        ..
                    })),
            } if is_capture(&name.name) => {
                self.add_returned_capture(span, name, arguments, label)?;
            }
            StatementKind::ReturnStatement { .. } => {
                let message = "a 'defcal' that returns what is not a capture is not converted yet";
                return Err(unsupported(message));
            }
            StatementKind::ClassicalAssignment {
                lvalue,
                op: AssignmentOperator::Assign,
                rvalue:
                    Expression {
                        kind: ExpressionKind::FunctionCall { name, arguments },
                        ..
                    },
            } if is_capture(&name.name) => {
                self.add_assigned_capture(span, lvalue, name, arguments)?;
            }
            StatementKind::ClassicalAssignment {
                rvalue:
                    Expression {
                        kind: ExpressionKind::FunctionCall { name, .. },
                        ..
                    },
                ..
            } if FRAME_INSTRUCTIONS.contains(&name.name.as_str()) => {
                return Err(get_not_a_capture(span, &name.name));
            }
            StatementKind::DelayInstruction { duration, qubits } => {
                self.add_calibration_delay(duration, qubits)?;
            }
            StatementKind::QuantumBarrier { qubits } => self.add_calibration_barrier(qubits)?,
            // What is declared once for a program, and not in a calibration.
            other @ (StatementKind::QuantumGateDefinition { .. }
            | StatementKind::SubroutineDefinition { .. }
            | StatementKind::CalibrationStatement { .. }
            | StatementKind::CalibrationDefinition { .. }
            | StatementKind::CalibrationGrammarDeclaration { .. }
            | StatementKind::QubitDeclaration { .. }
            | StatementKind::IODeclaration { .. }
            | StatementKind::Include { .. }) => {
                let name = get_statement_name(other);
                let message = format!("{name} in a calibration is not converted yet");
                return Err(unsupported(&message));
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Declares a port, a frame or a waveform, which a statement of a calibration does.
    fn add_calibration_variable(
        &mut self,
        statement: &Statement,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        init_expression: Option<&ast::Value>,
    ) -> Result<()> {
        let span = statement.span;
        let value = match init_expression {
            None => None,
            Some(ast::Value::Expression(value)) => Some(value),
            Some(ast::Value::Measurement(_)) => {
                let message = "a measurement in a calibration is not converted yet";
                return Err(get_error(ErrorKind::Unsupported, span, message));
            }
        };
        let given = get_given_name(statement, classical_type)?;
        self.add_declaration(span, classical_type, identifier, value, given)
    }

    /// `barrier frames;`
    fn add_calibration_barrier(&mut self, qubits: &[Operand]) -> Result<()> {
        let busy = self.get_busy(qubits)?;
        self.add_block_barrier(busy.as_deref());
        self.tracks.align(busy.as_deref());
        Ok(())
    }

    /// `bit b = capture_v2(...);`: the bit is declared, and then captured into.
    fn add_captured_declaration(
        &mut self,
        span: Span,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        name: &Identifier,
        arguments: &[Expression],
    ) -> Result<()> {
        let declaration = Statement {
            span,
            annotations: Vec::new(),
            kind: StatementKind::ClassicalDeclaration {
                classical_type: classical_type.clone(),
                identifier: identifier.clone(),
                init_expression: None,
            },
        };
        self.add_prepared_statement(&declaration)?;
        let lvalue = Operand::Identifier(identifier.clone());
        self.add_assigned_capture(span, &lvalue, name, arguments)
    }

    /// `b = capture_v2(...);`
    fn add_assigned_capture(
        &mut self,
        span: Span,
        lvalue: &Operand,
        name: &Identifier,
        arguments: &[Expression],
    ) -> Result<()> {
        let bits = self.registers.get_bits(lvalue, &self.variables);
        let bits = bits.map_err(of_capture)?;
        let [bit] = bits.as_slice() else {
            let target = match lvalue {
                Operand::Identifier(identifier) => &identifier.name,
                Operand::IndexedIdentifier(indexed) => &indexed.name.name,
            };
            return Err(get_capture_target(span, target, bits.len()));
        };
        self.add_capture(span, name, arguments, Some(bit), Some(bit), false)
    }

    /// `return capture_v2(...);`, what a `defcal measure` measures.
    fn add_returned_capture(
        &mut self,
        span: Span,
        name: &Identifier,
        arguments: &[Expression],
        label: Option<&str>,
    ) -> Result<()> {
        let is_averaged = self.pulses.is_averaged;
        self.add_capture(span, name, arguments, label, None, is_averaged)?;
        self.pulses.is_returned = true;
        self.jump = Some(Jump::Return);
        Ok(())
    }

    /// A constant, a variable, an array or bits are not named as a port, a frame or a
    /// waveform is.
    fn check_is_not_declared(&self, identifier: &Identifier) -> Result<()> {
        if !self.pulses.has(&identifier.name) {
            return Ok(());
        }
        let message = format!("'{}' is declared twice", identifier.name);
        Err(get_error(
            ErrorKind::InvalidInput,
            identifier.span,
            &message,
        ))
    }

    /// `delay[duration] frames;`
    fn add_calibration_delay(&mut self, duration: &Expression, qubits: &[Operand]) -> Result<()> {
        let duration = self.variables.get_duration(duration)?;
        let busy = self.get_busy(qubits)?;
        if duration <= 0.0 {
            return Ok(());
        }
        let idle = PulseOperation::IdlePulse { duration };
        for track in busy.iter().flatten() {
            if track.starts_with(rules::FRAME_PREFIX) {
                self.add_block_time(track, duration);
            }
        }
        // A published frame waits on its own, whatever is delayed with it.
        match busy {
            Some(busy) if busy.iter().all(|one| self.is_published_track(one)) => {
                let idle = PulseOperation::IdlePulse {
                    duration: self.get_frame_delay(duration),
                };
                for track in busy {
                    let idle = idle.clone();
                    self.tracks.add(&mut self.schedule, Some(&[track]), idle);
                }
            }
            busy => self.tracks.add(&mut self.schedule, busy.as_deref(), idle),
        }
        Ok(())
    }

    /// A port, a frame, a waveform or a constant of a calibration. `given` is what an
    /// annotation says the port or the clock of the frame is called.
    fn add_declaration(
        &mut self,
        span: Span,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        value: Option<&Expression>,
        given: Option<&str>,
    ) -> Result<()> {
        let name = identifier.name.as_str();
        let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
        self.check_is_new(identifier)?;
        self.check_is_not_declared(identifier)?;
        self.check_may_declare(span, classical_type, name)?;
        match (&classical_type.kind, value) {
            (ClassicalTypeKind::PortType, None) => {
                self.pulses.add_port(name, given);
                Ok(())
            }
            (ClassicalTypeKind::PortType, Some(_)) => Err(invalid(
                "a port is declared with its name alone: 'port q0_mw;'",
            )),
            (
                ClassicalTypeKind::FrameType,
                Some(Expression {
                    kind:
                        ExpressionKind::FunctionCall {
                            name: function,
                            arguments,
                        },
                    ..
                }),
            ) if function.name == NEW_FRAME => self.add_frame(span, name, arguments, given),
            (ClassicalTypeKind::FrameType, _) => Err(invalid(
                "a frame is made with newframe(port, frequency, phase)",
            )),
            (ClassicalTypeKind::WaveformType, Some(value)) => {
                let waveform = self.pulses.get_waveform(value, &self.variables)?;
                self.pulses.add_waveform(name, waveform);
                Ok(())
            }
            (ClassicalTypeKind::WaveformType, None) => {
                Err(invalid("a waveform is declared with what it is"))
            }
            _ => Err(invalid("expected a port, a frame or a waveform")),
        }
    }

    /// Refuses a port or a frame on a device that publishes the frames to play on.
    fn check_may_declare(
        &self,
        span: Span,
        classical_type: &ClassicalType,
        name: &str,
    ) -> Result<()> {
        if !matches!(
            classical_type.kind,
            ClassicalTypeKind::PortType | ClassicalTypeKind::FrameType
        ) {
            return Ok(());
        }
        let rules = self.get_rules();
        let Some(rules) = rules.filter(|rules| !rules.frames.is_empty()) else {
            return Ok(());
        };
        let frames: Vec<String> = rules.frames.keys().cloned().collect();
        let message = format!(
            "a program on this device declares no ports or frames; it plays on {}",
            get_list(&frames)
        );
        let detail = Detail::FrameDeclaration {
            name: name.to_owned(),
        };
        Err(get_error(ErrorKind::Unsupported, span, &message).with_detail(detail))
    }

    /// What a `delay` or a `barrier` of a calibration is on: frames, and qubits as well.
    /// With no operands, everything.
    fn get_busy(&mut self, operands: &[Operand]) -> Result<Option<Vec<String>>> {
        if operands.is_empty() {
            let held = &self.pulses.held;
            return Ok((!held.is_empty()).then(|| held.clone()));
        }
        let mut busy = Vec::new();
        for operand in operands {
            let Operand::Identifier(identifier) = operand else {
                busy.extend(self.registers.get_qubits(operand, &self.variables)?);
                continue;
            };
            let name = identifier.name.as_str();
            if let Some(frame) = self.pulses.get_frame(name) {
                let track = frame.track.clone();
                self.pulses.used.push(track.clone());
                busy.push(track);
            } else if let Some(qubit) = self.pulses.qubits.get(name) {
                busy.push(qubit.clone());
            } else if let Some(number) = name.strip_prefix(HARDWARE_PREFIX) {
                let number = get_qubit_number(identifier, number)?;
                busy.push(self.registers.get_element(number, identifier.span)?);
            } else {
                let qubits = self.registers.get_qubits(operand, &self.variables);
                busy.extend(qubits.map_err(|error| name_unknown_frame(error, identifier))?);
            }
        }
        Ok(Some(busy))
    }
}

/// Has the error of a name that no qubit has say that no frame has it either.
fn name_unknown_frame(error: Error, identifier: &Identifier) -> Error {
    match error.detail.as_deref() {
        Some(Detail::UndeclaredQubit { name }) => {
            let message = format!("'{name}' is neither a frame nor a qubit");
            get_unknown_frame(name, identifier.span, &message)
        }
        _ => error,
    }
}

/// The error of assigning what an instruction of a frame gives, which is nothing.
fn get_not_a_capture(span: Span, function: &str) -> Error {
    let message = format!("'{function}' measures nothing to be assigned");
    let detail = Detail::NotACapture {
        function: function.to_owned(),
    };
    get_error(ErrorKind::InvalidInput, span, &message).with_detail(detail)
}

/// Whether a type is one that only a calibration has.
fn is_type_of_calibration(classical_type: &ClassicalType) -> bool {
    matches!(
        classical_type.kind,
        ClassicalTypeKind::PortType
            | ClassicalTypeKind::FrameType
            | ClassicalTypeKind::WaveformType
    )
}

/// What an annotation of a declaration says its port or its clock is called.
fn get_given_name<'a>(
    statement: &'a Statement,
    classical_type: &ClassicalType,
) -> Result<Option<&'a str>> {
    let (keyword, example) = match classical_type.kind {
        ClassicalTypeKind::PortType => (PORT_ANNOTATION, "q0:res"),
        ClassicalTypeKind::FrameType => (CLOCK_ANNOTATION, "q0.ro"),
        _ => return Ok(None),
    };
    // The last one written counts.
    let mut ours = statement
        .annotations
        .iter()
        .rev()
        .filter_map(get_annotation);
    let Some((annotation, _, name)) = ours.find(|(_, found, _)| found == keyword) else {
        return Ok(None);
    };
    if name.is_empty() || name.contains(char::is_whitespace) {
        let message =
            format!("'@{keyword}' is followed by one name, such as '@{keyword} {example}'");
        return Err(get_error(
            ErrorKind::InvalidInput,
            annotation.span,
            &message,
        ));
    }
    Ok(Some(name))
}

/// An annotation of this library: itself, its keyword in full, and what follows the keyword.
///
/// In a calibration the keyword of an annotation ends at its first dot, so that
/// `@qrace.port q0:res` has the keyword `qrace` and the command `.port q0:res`.
fn get_annotation(annotation: &Annotation) -> Option<(&Annotation, String, &str)> {
    let command = annotation.command.as_deref().unwrap_or_default();
    if annotation.keyword == ANNOTATIONS && command.starts_with('.') {
        let (rest, name) = match command.split_once(char::is_whitespace) {
            Some((rest, name)) => (rest, name.trim()),
            None => (command, ""),
        };
        return Some((annotation, format!("{ANNOTATIONS}{rest}"), name));
    }
    let is_ours = annotation
        .keyword
        .strip_prefix(ANNOTATIONS)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'));
    is_ours.then(|| (annotation, annotation.keyword.clone(), command.trim()))
}

/// Refuses an annotation of this library where it says nothing: `@qrace.port` is on the
/// declaration of a port, and `@qrace.clock` on that of a frame.
fn check_annotations(statement: &Statement) -> Result<()> {
    let declared = match &statement.kind {
        StatementKind::ClassicalDeclaration { classical_type, .. } => Some(&classical_type.kind),
        _ => None,
    };
    for (annotation, keyword, _) in statement.annotations.iter().filter_map(get_annotation) {
        let message = match (keyword.as_str(), declared) {
            (PORT_ANNOTATION, Some(ClassicalTypeKind::PortType))
            | (CLOCK_ANNOTATION, Some(ClassicalTypeKind::FrameType)) => continue,
            (PORT_ANNOTATION, _) => {
                format!("'@{PORT_ANNOTATION}' is before the declaration of a port")
            }
            (CLOCK_ANNOTATION, _) => {
                format!("'@{CLOCK_ANNOTATION}' is before the declaration of a frame")
            }
            _ => format!(
                "there is no '@{keyword}'; there are '@{PORT_ANNOTATION}', before the \
                 declaration of a port, and '@{CLOCK_ANNOTATION}', before that of a frame"
            ),
        };
        return Err(get_error(
            ErrorKind::InvalidInput,
            annotation.span,
            &message,
        ));
    }
    Ok(())
}
