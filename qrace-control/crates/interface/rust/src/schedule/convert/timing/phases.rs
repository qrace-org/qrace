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

//! The phases of frames: noted, read at run time, and summed into the phases that depend on
//! readings.

use std::collections::{BTreeMap, BTreeSet};

use crate::error::{Error, ErrorKind, Result};
use crate::qasm::ast::{
    BinaryOperator, ClassicalType, ClassicalTypeKind, Expression, ExpressionKind, Identifier, Span,
    UnaryOperator,
};

use crate::schedule::convert::pulses::Frame;
use crate::schedule::convert::values::{PhaseSum, Value};
use crate::schedule::convert::{Converter, get_error};
use crate::schedule::deferred::DeferredOperation;
use crate::schedule::gate::GateOperation;
use crate::schedule::untimed::{Operation, Schedule};

impl Converter<'_> {
    /// `get_phase(frame)`, in radians, from 0 to a turn.
    pub(crate) fn get_phase(&mut self, span: Span, frame: &Frame) -> Result<f64> {
        self.phase_reads.entry(frame.clock.clone()).or_insert(span);
        let degrees = self.pulses.current_phases.get(&frame.clock).copied();
        Ok(degrees.unwrap_or(0.0).rem_euclid(360.0).to_radians())
    }

    /// Notes a change of the phase of the clock of a frame.
    pub(crate) fn note_phase(&mut self, frame: &Frame) {
        self.pulses
            .phase_frames
            .entry(frame.clock.clone())
            .or_default()
            .insert(frame.track.clone());
        if self.conditional_frames.is_some() {
            self.pulses.conditional_phases.insert(frame.clock.clone());
        }
    }

    /// Reads the phase of the clock of a frame as the schedule is compiled: where the
    /// frame is by now.
    pub(crate) fn read_phase(&mut self, span: Span, frame: &Frame) -> Result<()> {
        if self.conditional_frames.is_some() {
            let message = "a 'get_phase' that is read when the schedule is compiled is not \
                           converted in an 'if' on what is measured: read it before the 'if'";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        }
        self.phase_reads.entry(frame.clock.clone()).or_insert(span);
        let reading = format!("{}#{}", frame.clock, self.readings);
        self.readings += 1;
        let read = DeferredOperation::ReadClockPhase {
            clock: frame.clock.clone(),
            reading: reading.clone(),
        };
        self.add_on_frame(frame, None, read);
        self.variables.set_reading(span, reading);
        Ok(())
    }

    /// What an expression with a phase that is read later comes to; none for one without.
    pub(crate) fn get_phase_sum(&self, expression: &Expression) -> Result<Option<PhaseSum>> {
        if !self.variables.mentions_phase(expression) {
            return Ok(None);
        }
        let span = expression.span;
        let sum = match &expression.kind {
            ExpressionKind::Identifier { name } => self
                .variables
                .get_phase_variable(name)
                .cloned()
                .ok_or_else(|| get_not_a_phase_sum(span))?,
            ExpressionKind::FunctionCall { .. } => {
                let reading = self.variables.get_reading(span);
                let reading = reading.ok_or_else(|| get_not_a_phase_sum(span))?;
                PhaseSum {
                    radians: 0.0,
                    readings: BTreeMap::from([(reading.to_owned(), 1.0)]),
                }
            }
            ExpressionKind::UnaryExpression {
                op: UnaryOperator::Negate,
                expression,
            } => self.get_phase_term(expression)?.get_scaled(-1.0),
            ExpressionKind::BinaryExpression { op, lhs, rhs } => {
                self.get_phase_sum_of_two(span, *op, lhs, rhs)?
            }
            _ => return Err(get_not_a_phase_sum(span)),
        };
        Ok(Some(sum))
    }

    /// What `lhs op rhs` comes to, one of which has a phase that is read later in it.
    fn get_phase_sum_of_two(
        &self,
        span: Span,
        op: BinaryOperator,
        lhs: &Expression,
        rhs: &Expression,
    ) -> Result<PhaseSum> {
        Ok(match op {
            BinaryOperator::Add => self
                .get_phase_term(lhs)?
                .add(&self.get_phase_term(rhs)?, 1.0),
            BinaryOperator::Subtract => self
                .get_phase_term(lhs)?
                .add(&self.get_phase_term(rhs)?, -1.0),
            BinaryOperator::Multiply if self.variables.mentions_phase(lhs) => self
                .get_phase_term(lhs)?
                .get_scaled(self.get_phase_factor(span, rhs)?),
            BinaryOperator::Multiply => self
                .get_phase_term(rhs)?
                .get_scaled(self.get_phase_factor(span, lhs)?),
            BinaryOperator::Divide => {
                let divisor = self.get_phase_factor(span, rhs)?;
                if divisor == 0.0 {
                    let message = "a phase is not divided by zero";
                    return Err(get_error(ErrorKind::InvalidInput, span, message));
                }
                self.get_phase_term(lhs)?.get_scaled(1.0 / divisor)
            }
            _ => return Err(get_not_a_phase_sum(span)),
        })
    }

    /// An angle in a sum of phases and angles.
    fn get_phase_term(&self, expression: &Expression) -> Result<PhaseSum> {
        if let Some(sum) = self.get_phase_sum(expression)? {
            return Ok(sum);
        }
        Ok(PhaseSum {
            radians: self.variables.get_angle(expression)?,
            readings: BTreeMap::new(),
        })
    }

    /// A number that a phase that is read later is multiplied or divided by.
    fn get_phase_factor(&self, span: Span, expression: &Expression) -> Result<f64> {
        if self.variables.mentions_phase(expression) {
            return Err(get_not_a_phase_sum(span));
        }
        match self.variables.get_value(expression)? {
            Value::Integer(number) => Ok(number as f64),
            Value::Float(number) if number.is_finite() => Ok(number),
            _ => Err(get_not_a_phase_sum(span)),
        }
    }

    /// Declares a `float` or an `angle` of a phase that is read later, and says whether the
    /// declaration was one.
    pub(crate) fn add_read_phase(
        &mut self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        value: Option<&Expression>,
    ) -> Result<bool> {
        let Some(value) = value.filter(|value| self.variables.mentions_phase(value)) else {
            return Ok(false);
        };
        if !matches!(
            classical_type.kind,
            ClassicalTypeKind::FloatType { .. } | ClassicalTypeKind::AngleType { .. }
        ) {
            return Ok(false);
        }
        let Some(sum) = self.get_phase_sum(value)? else {
            return Ok(false);
        };
        self.check_is_new(identifier)?;
        self.variables.add_phase_variable(&identifier.name, sum);
        Ok(true)
    }

    /// Shifts or sets the phase of the clock of a frame by what is read later.
    pub(crate) fn add_phase_of_reads(
        &mut self,
        span: Span,
        frame: &Frame,
        sum: PhaseSum,
        is_set: bool,
    ) -> Result<()> {
        if self.conditional_frames.is_some() {
            let message = "a phase that is read when the schedule is compiled is not put on a \
                           frame in an 'if' on what is measured";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        }
        let clock = frame.clock.clone();
        let readings = sum.readings;
        let degrees = sum.radians.to_degrees();
        let operation = match is_set {
            true => DeferredOperation::SetClockPhaseByReadings {
                clock,
                phase: degrees,
                readings,
            },
            false => DeferredOperation::ShiftClockPhaseByReadings {
                clock,
                phase_shift: degrees,
                readings,
            },
        };
        self.note_phase(frame);
        self.add_on_frame(frame, None, operation);
        Ok(())
    }

    /// Refuses a `get_phase` of a clock that an `if` on what is measured changes, and gives
    /// the clocks whose phase is known only when the schedule is timed and is not read then
    /// yet: what a gate of the device shifts or resets, or more than one frame changes.
    pub(crate) fn check_phase_reads(&self) -> Result<BTreeSet<String>> {
        let mut deferred = BTreeSet::new();
        if self.phase_reads.is_empty() {
            return Ok(deferred);
        }
        let mut by_device = BTreeSet::new();
        add_device_shifts(&self.schedule, &mut by_device);
        for (clock, &span) in &self.phase_reads {
            if self.pulses.conditional_phases.contains(clock) {
                let message = format!(
                    "'get_phase' of a frame on the clock '{clock}' is not converted: it is \
                     changed in an 'if' on what is measured"
                );
                return Err(get_error(ErrorKind::Unsupported, span, &message));
            }
            let is_shared = self.pulses.phase_frames.get(clock).map_or(0, BTreeSet::len) > 1;
            if (by_device.contains(clock) || is_shared) && !self.deferred_clocks.contains(clock) {
                deferred.insert(clock.clone());
            }
        }
        Ok(deferred)
    }
}

/// The error of a sum with a phase that is read later in it that is not one of phases times
/// numbers.
fn get_not_a_phase_sum(span: Span) -> Error {
    let message = "a 'get_phase' that is read when the schedule is compiled is added to, taken \
                   from, and multiplied and divided by known numbers";
    get_error(ErrorKind::Unsupported, span, message)
}

/// The clocks that the gates of a schedule that are left to the device may shift or reset.
pub(super) fn add_device_shifts(schedule: &Schedule, clocks: &mut BTreeSet<String>) {
    for schedulable in &schedule.operations {
        add_operation_shifts(&schedulable.operation, clocks);
    }
}

pub(super) fn add_operation_shifts(operation: &Operation, clocks: &mut BTreeSet<String>) {
    let mut add = |qubit: &str, level: &str| {
        clocks.insert(format!("{qubit}.{level}"));
    };
    match operation {
        Operation::Gate(gate) => match gate {
            GateOperation::Rz { qubit, .. } => add(qubit, "01"),
            GateOperation::Z(gate)
            | GateOperation::Z90(gate)
            | GateOperation::S(gate)
            | GateOperation::SDagger(gate)
            | GateOperation::T(gate)
            | GateOperation::TDagger(gate) => add(&gate.qubit, "01"),
            GateOperation::H(gate) => gate.qubits.iter().for_each(|qubit| add(qubit, "01")),
            GateOperation::Cz(gate) | GateOperation::Cnot(gate) => {
                add(&gate.control, "01");
                add(&gate.target, "01");
            }
            GateOperation::Measure { qubits, .. } => {
                qubits.iter().for_each(|qubit| add(qubit, "ro"));
            }
            GateOperation::ConditionalReset { qubit, .. } => add(qubit, "ro"),
            GateOperation::Rxy { .. }
            | GateOperation::X(_)
            | GateOperation::Y(_)
            | GateOperation::X90(_)
            | GateOperation::Y90(_)
            | GateOperation::Reset(_) => {}
        },
        Operation::Schedule(schedule) => add_device_shifts(schedule, clocks),
        Operation::Loop(operation) => add_operation_shifts(&operation.body, clocks),
        Operation::Conditional(operation) => add_operation_shifts(&operation.body, clocks),
        Operation::Pulse(_) | Operation::Deferred(_) => {}
    }
}
