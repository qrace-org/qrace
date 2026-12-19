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

//! From an OpenQASM 3 syntax tree to a schedule.

mod gates;
mod registers;
mod values;

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_qasm::Program;
use rfqontrol_qasm::ast::{
    self, ClassicalTypeKind, Expression, ExpressionKind, Identifier, Measurement, Operand,
    QuantumGateModifier, Span, Statement, StatementKind,
};

use crate::gate::{DeviceOverrides, GateOperation, QubitsGate};
use crate::pulse::PulseOperation;
use crate::schedule::{ReferencePoint, Schedule};
use registers::Registers;
use values::Constants;

/// The gate libraries a program may include. Their gates are known without them too.
const GATE_LIBRARIES: &[&str] = &["stdgates.inc", "qelib1.inc"];
const HADAMARD: &str = "h";
/// A bit is what a measurement is on one side of a threshold or the other, in each repetition.
const BIT_PROTOCOL: &str = "ThresholdedIQIntegration";
/// The label, inside a schedule of operations done together, of the one the others start with.
const FIRST_LABEL: &str = "0";

/// Converts the syntax tree of an OpenQASM 3 program to a schedule that is run once.
///
/// Qubits are numbered in the order they are declared, and qubit `n` is the device element
/// `q<n>`, as the hardware qubit `$n` is. Statements are done one after the other; a statement
/// on several qubits is done on all of them at once. A measurement into a bit is kept for each
/// repetition, under the bit's name: `c`, or `c[0]` in a register.
///
/// Fails with `InvalidInput` if the program does not make sense, and with `Unsupported` if it
/// has what is not converted yet. Either names the line and the column.
pub fn convert_to_schedule(program: &Program) -> Result<Schedule> {
    let mut converter = Converter {
        schedule: Schedule::new("", 1),
        registers: Registers::default(),
        constants: Constants::default(),
        has_ended: false,
    };
    converter.add_statements(&program.statements)?;
    Ok(converter.schedule)
}

/// An error that says where in the program it is, as the parser's do.
pub(crate) fn get_error(kind: ErrorKind, span: Span, message: &str) -> Error {
    let (line, column) = (span.start_line, span.start_column + 1);
    Error::new(kind, format!("line {line}, column {column}: {message}"))
}

struct Converter {
    schedule: Schedule,
    registers: Registers,
    constants: Constants,
    /// Whether an `end` statement was met: nothing after it is done.
    has_ended: bool,
}

impl Converter {
    fn add_statements(&mut self, statements: &[Statement]) -> Result<()> {
        for statement in statements {
            if self.has_ended {
                break;
            }
            self.add_statement(statement)?;
        }
        Ok(())
    }

    fn add_statement(&mut self, statement: &Statement) -> Result<()> {
        let span = statement.span;
        match &statement.kind {
            StatementKind::Pragma { .. } => Ok(()),
            StatementKind::Include { filename } => {
                if GATE_LIBRARIES.contains(&filename.as_str()) {
                    return Ok(());
                }
                let message = format!("'{filename}' is not read; only \"stdgates.inc\" is known");
                Err(get_error(ErrorKind::Unsupported, span, &message))
            }
            StatementKind::CompoundStatement { statements }
            | StatementKind::Box {
                duration: None,
                body: statements,
            } => {
                self.constants.open_block();
                let result = self.add_statements(statements);
                self.constants.close_block();
                result
            }
            StatementKind::EndStatement => {
                self.has_ended = true;
                Ok(())
            }
            StatementKind::QubitDeclaration { qubit, size } => {
                if self.constants.is_in_block() {
                    let message = "qubits are declared outside every block";
                    return Err(get_error(ErrorKind::InvalidInput, span, message));
                }
                self.check_is_new(qubit)?;
                self.registers
                    .add_qubits(qubit, size.as_ref(), &self.constants)
            }
            StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => {
                let ClassicalTypeKind::BitType { size } = &classical_type.kind else {
                    let message = "a variable that is not a bit is not converted yet";
                    return Err(get_error(ErrorKind::Unsupported, span, message));
                };
                if self.constants.is_in_block() {
                    let message = "a bit that is declared in a block is not converted yet";
                    return Err(get_error(ErrorKind::Unsupported, span, message));
                }
                self.check_is_new(identifier)?;
                self.registers
                    .add_bits(identifier, size.as_deref(), &self.constants)?;
                match init_expression {
                    None => Ok(()),
                    Some(ast::Value::Measurement(measure)) => {
                        let target = Operand::Identifier(identifier.clone());
                        self.add_measurement(span, measure, Some(&target))
                    }
                    Some(ast::Value::Expression(value)) => {
                        let message = "a bit that is given a value is not converted yet";
                        Err(get_error(ErrorKind::Unsupported, value.span, message))
                    }
                }
            }
            StatementKind::ConstantDeclaration {
                classical_type,
                identifier,
                init_expression,
            } => {
                let ast::Value::Expression(value) = init_expression else {
                    let message = "a constant is not a measurement";
                    return Err(get_error(ErrorKind::InvalidInput, span, message));
                };
                self.check_is_new(identifier)?;
                self.constants.add(classical_type, identifier, value)
            }
            StatementKind::QuantumGate {
                modifiers,
                name,
                arguments,
                qubits,
                duration,
            } => {
                if let Some(duration) = duration {
                    let message = "a gate that is given a duration is not converted yet";
                    return Err(get_error(ErrorKind::Unsupported, duration.span, message));
                }
                check_modifiers(modifiers)?;
                self.add_gate(span, name, arguments, qubits)
            }
            StatementKind::QuantumPhase {
                modifiers,
                argument,
                ..
            } => {
                // A global phase changes nothing that is measured.
                check_modifiers(modifiers)?;
                self.constants.get_angle(argument).map(|_| ())
            }
            StatementKind::QuantumMeasurementStatement { measure, target } => {
                self.add_measurement(span, measure, target.as_ref())
            }
            StatementKind::QuantumReset { qubits } => {
                let qubits = self.registers.get_qubits(qubits, &self.constants)?;
                self.schedule.add(GateOperation::Reset(QubitsGate {
                    qubits,
                    device_overrides: DeviceOverrides::new(),
                }));
                Ok(())
            }
            StatementKind::DelayInstruction { duration, qubits } => {
                let duration = self.constants.get_duration(duration)?;
                self.check_qubits(qubits)?;
                if duration > 0.0 {
                    self.schedule.add(PulseOperation::IdlePulse { duration });
                }
                Ok(())
            }
            // Statements are done one after the other as it is, so a barrier adds nothing.
            StatementKind::QuantumBarrier { qubits }
            | StatementKind::QuantumNop { operands: qubits } => self.check_qubits(qubits),
            StatementKind::ExpressionStatement { expression }
                if get_gate_name(expression).is_some() =>
            {
                let name = get_gate_name(expression).unwrap_or_default();
                let message = format!("the gate '{name}' is on no qubit");
                Err(get_error(ErrorKind::InvalidInput, span, &message))
            }
            other => {
                let message = format!("{} is not converted yet", get_statement_name(other));
                Err(get_error(ErrorKind::Unsupported, span, &message))
            }
        }
    }

    fn check_is_new(&self, identifier: &Identifier) -> Result<()> {
        let name = &identifier.name;
        if self.registers.has(name) && self.constants.is_in_block() {
            let message = format!("'{name}' hides a qubit or a bit, which is not converted yet");
            return Err(get_error(ErrorKind::Unsupported, identifier.span, &message));
        }
        if self.registers.has(name) || self.constants.has(name) {
            let message = format!("'{name}' is declared twice");
            return Err(get_error(
                ErrorKind::InvalidInput,
                identifier.span,
                &message,
            ));
        }
        Ok(())
    }

    fn check_qubits(&mut self, operands: &[Operand]) -> Result<()> {
        for operand in operands {
            self.registers.get_qubits(operand, &self.constants)?;
        }
        Ok(())
    }

    fn add_gate(
        &mut self,
        span: Span,
        name: &Identifier,
        arguments: &[Expression],
        operands: &[Operand],
    ) -> Result<()> {
        let gate = name.name.as_str();
        let Some(angle_count) = gates::get_angle_count(gate) else {
            if gates::is_on_several_qubits(gate) {
                let message = format!("'{gate}' is on several qubits, which is not converted yet");
                return Err(get_error(ErrorKind::Unsupported, name.span, &message));
            }
            let message = format!("there is no gate named '{gate}'");
            return Err(get_error(ErrorKind::InvalidInput, name.span, &message));
        };
        if arguments.len() != angle_count {
            let message = format!(
                "'{gate}' takes {angle_count} angles, not {}",
                arguments.len()
            );
            return Err(get_error(ErrorKind::InvalidInput, name.span, &message));
        }
        let [operand] = operands else {
            let message = format!(
                "'{gate}' is on one qubit, or on each qubit of one register, not on {} operands",
                operands.len()
            );
            return Err(get_error(ErrorKind::InvalidInput, name.span, &message));
        };
        let mut angles = Vec::with_capacity(arguments.len());
        for argument in arguments {
            let angle = self.constants.get_angle(argument)?;
            // A schedule has angles in degrees, which are some 57 times the radians.
            if !angle.to_degrees().is_finite() {
                let message = "the angle is too large";
                return Err(get_error(ErrorKind::InvalidInput, argument.span, message));
            }
            angles.push(angle);
        }
        let qubits = self.registers.get_qubits(operand, &self.constants)?;
        if gate == HADAMARD {
            self.schedule.add(GateOperation::H(QubitsGate {
                qubits,
                device_overrides: DeviceOverrides::new(),
            }));
            return Ok(());
        }
        // Each qubit gets the same gates, with the same angles, so the lists are as long.
        let gates_of_qubits: Vec<Vec<GateOperation>> = qubits
            .iter()
            .map(|qubit| gates::get_gates(gate, &angles, qubit))
            .collect();
        let step_count = gates_of_qubits.first().map_or(0, Vec::len);
        for step in 0..step_count {
            let together = gates_of_qubits.iter().map(|gates| gates[step].clone());
            self.add_together(span, together.collect());
        }
        Ok(())
    }

    fn add_measurement(
        &mut self,
        span: Span,
        measure: &Measurement,
        target: Option<&Operand>,
    ) -> Result<()> {
        let Measurement::QuantumMeasurement(measure) = measure else {
            let message = "a measurement that is a call is not converted yet";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        };
        let qubits = self.registers.get_qubits(&measure.qubit, &self.constants)?;
        let Some(target) = target else {
            self.schedule.add(GateOperation::Measure {
                qubits,
                acq_label: None,
                acq_protocol: None,
                average_segment_repetitions: true,
                device_overrides: DeviceOverrides::new(),
            });
            return Ok(());
        };
        let bits = self.registers.get_bits(target, &self.constants)?;
        if bits.len() != qubits.len() {
            let message = format!(
                "{} measured into {}",
                get_count(qubits.len(), "qubit is", "qubits are"),
                get_count(bits.len(), "bit", "bits")
            );
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        let measurements =
            qubits
                .into_iter()
                .zip(bits)
                .map(|(qubit, bit)| GateOperation::Measure {
                    qubits: vec![qubit],
                    acq_label: Some(bit),
                    acq_protocol: Some(BIT_PROTOCOL.to_owned()),
                    average_segment_repetitions: false,
                    device_overrides: DeviceOverrides::new(),
                });
        self.add_together(span, measurements.collect());
        Ok(())
    }

    /// Adds gates that start at the same time; what is added next starts when all have ended.
    fn add_together(&mut self, span: Span, mut gates: Vec<GateOperation>) {
        if gates.len() == 1 {
            self.schedule.add(gates.remove(0));
            return;
        }
        let name = format!("line {}, column {}", span.start_line, span.start_column + 1);
        let mut together = Schedule::new(&name, 1);
        for (index, gate) in gates.into_iter().enumerate() {
            let schedulable = together.add(gate);
            if index == 0 {
                schedulable.label = Some(FIRST_LABEL.to_owned());
            } else {
                schedulable.ref_op = Some(FIRST_LABEL.to_owned());
                schedulable.ref_pt = Some(ReferencePoint::Start);
            }
        }
        self.schedule.add(together);
    }
}

/// "1 qubit" or "2 qubits".
fn get_count(count: usize, one: &str, several: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { several })
}

/// The gate that an expression names, alone or as if it were called: a gate statement that
/// lacks its qubits parses as an expression.
fn get_gate_name(expression: &Expression) -> Option<&str> {
    let name = match &expression.kind {
        ExpressionKind::Identifier { name } => name,
        ExpressionKind::FunctionCall { name, .. } => &name.name,
        _ => return None,
    };
    (gates::get_angle_count(name).is_some() || gates::is_on_several_qubits(name))
        .then_some(name.as_str())
}

fn check_modifiers(modifiers: &[QuantumGateModifier]) -> Result<()> {
    match modifiers.first() {
        Some(modifier) => {
            let message = "'inv', 'pow', 'ctrl' and 'negctrl' are not converted yet";
            Err(get_error(ErrorKind::Unsupported, modifier.span, message))
        }
        None => Ok(()),
    }
}

/// What a statement that is not converted is called in the error that says so.
fn get_statement_name(kind: &StatementKind) -> &'static str {
    match kind {
        StatementKind::QuantumGateDefinition { .. } => "a gate definition",
        StatementKind::ExternDeclaration { .. } => "'extern'",
        StatementKind::IODeclaration { .. } => "'input' and 'output'",
        StatementKind::CalibrationGrammarDeclaration { .. } => "'defcalgrammar'",
        StatementKind::CalibrationStatement { .. } => "'cal'",
        StatementKind::CalibrationDefinition { .. } => "'defcal'",
        StatementKind::SubroutineDefinition { .. } => "a subroutine",
        StatementKind::ReturnStatement { .. } => "'return'",
        StatementKind::BreakStatement => "'break'",
        StatementKind::ContinueStatement => "'continue'",
        StatementKind::BranchingStatement { .. } => "'if'",
        StatementKind::WhileLoop { .. } => "'while'",
        StatementKind::ForInLoop { .. } => "'for'",
        StatementKind::SwitchStatement { .. } => "'switch'",
        StatementKind::Box { .. } => "a 'box' with a duration",
        StatementKind::AliasStatement { .. } => "'let'",
        StatementKind::ClassicalAssignment { .. } => "an assignment",
        StatementKind::ExpressionStatement { .. } => "an expression on its own",
        _ => "this statement",
    }
}
