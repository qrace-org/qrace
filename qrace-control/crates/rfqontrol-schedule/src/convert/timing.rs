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

//! What depends on how long operations take and on what is done later: `durationof`, the
//! solving of `stretch`, and `get_phase`.
//!
//! How long a gate takes is what compiling it for the device says, so the statements in
//! question are converted apart, in a copy of the converter, and compiled. A box with a
//! stretch in it is first converted apart statement by statement, its stretches are solved,
//! and it is then converted with the lengths they come to.

use std::collections::{BTreeMap, BTreeSet};

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_qasm::ast::{
    self, BinaryOperator, ClassicalType, ClassicalTypeKind, Expression, ExpressionKind, Identifier,
    Span, Statement, StatementKind, UnaryOperator,
};

use super::calibrations::add_all_statements;
use super::pulses::Frame;
use super::values::Value;
use super::{Converter, get_error};
use crate::compile::compile_to_device;
use crate::device::{QuantumDevice, SchedulingStrategy};
use crate::gate::GateOperation;
use crate::pulse::get_duration;
use crate::schedule::{Operation, Schedule};

/// Below this many nanoseconds a length is nothing.
const TOLERANCE_NS: f64 = 1e-5;

/// The stretches of a program.
#[derive(Clone, Default)]
pub(super) struct Stretches {
    /// Whether the program declares a stretch anywhere.
    is_used: bool,
    /// The number of the next `stretch` that is declared.
    next: usize,
    /// What each stretch that was solved is, in seconds, by its number.
    values: BTreeMap<usize, f64>,
    /// Whether a box whose stretches are solved is being converted.
    is_filling: bool,
}

impl Stretches {
    /// Notes whether statements of the program, or of a file it includes, declare a stretch.
    pub(super) fn note(&mut self, statements: &[Statement]) {
        let mut all = Vec::new();
        add_all_statements(statements, &mut all);
        let subroutines: Vec<&[Statement]> = all
            .iter()
            .filter_map(|statement| match &statement.kind {
                StatementKind::SubroutineDefinition { body, .. } => Some(body.as_slice()),
                _ => None,
            })
            .collect();
        for body in subroutines {
            add_all_statements(body, &mut all);
        }
        self.is_used |= all.iter().any(|statement| {
            matches!(
                &statement.kind,
                StatementKind::ClassicalDeclaration { classical_type, .. }
                    if matches!(classical_type.kind, ClassicalTypeKind::StretchType)
            )
        });
    }
}

/// A duration that may have stretches in it: `constant` seconds, and each stretch times its
/// factor.
#[derive(Debug, Clone, Default)]
pub(super) struct Linear {
    constant: f64,
    terms: BTreeMap<usize, f64>,
}

impl Linear {
    fn add(mut self, other: &Self, factor: f64) -> Self {
        self.constant += factor * other.constant;
        for (&stretch, coefficient) in &other.terms {
            *self.terms.entry(stretch).or_default() += factor * coefficient;
        }
        self.terms.retain(|_, coefficient| *coefficient != 0.0);
        self
    }

    fn get_scaled(&self, factor: f64) -> Self {
        Self::default().add(self, factor)
    }
}

/// A statement of a box with stretches: how long it holds what it is on.
#[derive(Clone)]
pub(super) struct Recorded {
    span: Span,
    /// The qubits it is on; none for every one.
    qubits: Option<Vec<String>>,
    /// The frames and bits it holds too.
    others: Vec<String>,
    length: Linear,
    /// Why its length is not known.
    fault: Option<Error>,
}

/// Whether an expression has a `durationof` in it.
pub(super) fn has_duration_of(expression: &Expression) -> bool {
    match &expression.kind {
        ExpressionKind::DurationOf { .. } => true,
        ExpressionKind::BinaryExpression { lhs, rhs, .. }
        | ExpressionKind::Concatenation { lhs, rhs } => {
            has_duration_of(lhs) || has_duration_of(rhs)
        }
        ExpressionKind::UnaryExpression { expression, .. } => has_duration_of(expression),
        ExpressionKind::Cast { argument, .. } => has_duration_of(argument),
        ExpressionKind::FunctionCall { arguments, .. } => arguments.iter().any(has_duration_of),
        ExpressionKind::ArrayLiteral { values } => values.iter().any(has_duration_of),
        _ => false,
    }
}

/// Refuses in a `durationof` what is not quantum: what is computed there would be lost.
fn check_is_quantum(statements: &[Statement]) -> Result<()> {
    for statement in statements {
        match &statement.kind {
            StatementKind::QuantumGate { .. }
            | StatementKind::QuantumPhase { .. }
            | StatementKind::DelayInstruction { .. }
            | StatementKind::QuantumBarrier { .. }
            | StatementKind::QuantumNop { .. }
            | StatementKind::QuantumReset { .. }
            | StatementKind::QuantumMeasurementStatement { .. }
            | StatementKind::CalibrationStatement { .. }
            | StatementKind::ExpressionStatement { .. } => {}
            StatementKind::Box { body, .. }
            | StatementKind::CompoundStatement { statements: body }
            | StatementKind::ForInLoop { block: body, .. } => check_is_quantum(body)?,
            _ => {
                let message = "a 'durationof' has gates, delays, barriers, measurements, resets, \
                               boxes and loops of them";
                return Err(get_error(ErrorKind::Unsupported, statement.span, message));
            }
        }
    }
    Ok(())
}

impl Converter<'_> {
    /// A copy that what is converted in changes nothing of this one: its schedule and what
    /// is busy are empty.
    fn fork(&mut self) -> Self {
        let schedule = std::mem::replace(&mut self.schedule, Schedule::new("", 1));
        let tracks = std::mem::take(&mut self.tracks);
        let mut fork = self.clone();
        self.schedule = schedule;
        self.tracks = tracks;
        fork.schedule.clocks = fork.pulses.frequencies.clone();
        // No loop of the instrument is made of what is converted apart.
        fork.timed_depth += 1;
        fork
    }

    /// Keeps what was read in a copy, to be checked with what the program does.
    fn keep_reads(&mut self, fork: &Self) {
        for (clock, span) in &fork.phase_reads {
            self.phase_reads.entry(clock.clone()).or_insert(*span);
        }
    }

    /// How long statements take, and what they are on: converted apart, and compiled for
    /// the device.
    fn measure_statements(
        &mut self,
        span: Span,
        statements: &[Statement],
    ) -> Result<(f64, Option<Vec<String>>)> {
        let mut fork = self.fork();
        fork.recorder = None;
        fork.stretches.is_filling = false;
        fork.conditional_frames = None;
        fork.conditions.clear();
        fork.segment = None;
        fork.add_statements(statements)?;
        if fork.has_ended || fork.jump.is_some() {
            let message = "a statement that leaves what it is in is not timed";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        }
        self.keep_reads(&fork);
        let touched = fork.tracks.get_touched();
        if fork.schedule.operations.is_empty() {
            return Ok((0.0, touched));
        }
        let timed = match &self.options.device {
            Some(device) => compile_to_device(&fork.schedule, device)
                .map_err(|error| get_error(error.kind, span, &error.message))?,
            None => {
                let device = QuantumDevice {
                    name: String::new(),
                    elements: BTreeMap::new(),
                    edges: BTreeMap::new(),
                    cfg_sched_repetitions: None,
                    keep_original_schedule: None,
                    hardware_config: None,
                    scheduling_strategy: SchedulingStrategy::default(),
                };
                compile_to_device(&fork.schedule, &device).map_err(|error| {
                    let message = format!(
                        "how long this takes is not known without the device configuration \
                         (compile the program, or set 'ConversionOptions::device'): {}",
                        error.message
                    );
                    get_error(ErrorKind::Unsupported, span, &message)
                })?
            }
        };
        let end = timed
            .operations
            .iter()
            .map(|timed| timed.time + get_duration(&timed.operation))
            .fold(0.0, f64::max);
        Ok((get_rounded(end), touched))
    }

    /// `durationof({ statements })`, in seconds.
    pub(super) fn get_duration_of(&mut self, span: Span, statements: &[Statement]) -> Result<f64> {
        check_is_quantum(statements)?;
        let (seconds, _) = self.measure_statements(span, statements)?;
        Ok(seconds)
    }

    /// Declares a `stretch`, or a duration that has one in it, and says whether the
    /// declaration was one.
    pub(super) fn add_stretch(
        &mut self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        value: Option<&Expression>,
    ) -> Result<bool> {
        let is_stretch = matches!(classical_type.kind, ClassicalTypeKind::StretchType);
        let length = match value {
            Some(value)
                if is_stretch || matches!(classical_type.kind, ClassicalTypeKind::DurationType) =>
            {
                self.get_linear(value)?
            }
            _ => None,
        };
        if !is_stretch && length.is_none() {
            return Ok(false);
        }
        self.check_is_new(identifier)?;
        let length = match (length, value) {
            (Some(length), _) => length,
            (None, Some(value)) => Linear {
                constant: self.variables.get_duration(value)?,
                terms: BTreeMap::new(),
            },
            (None, None) => {
                let stretch = self.stretches.next;
                self.stretches.next += 1;
                Linear {
                    constant: 0.0,
                    terms: BTreeMap::from([(stretch, 1.0)]),
                }
            }
        };
        self.variables.add_stretchy(&identifier.name, length);
        Ok(true)
    }

    /// What an expression with a stretch in it comes to; none for one without.
    fn get_linear(&self, expression: &Expression) -> Result<Option<Linear>> {
        if !self.mentions_stretch(expression) {
            return Ok(None);
        }
        let span = expression.span;
        let unsupported = || {
            let message = "a stretch is added to, taken from, and multiplied and divided by \
                           known numbers";
            get_error(ErrorKind::Unsupported, span, message)
        };
        let get_duration = |expression: &Expression| -> Result<Linear> {
            if let Some(length) = self.get_linear(expression)? {
                return Ok(length);
            }
            match self.variables.get_value(expression)? {
                Value::Duration(constant) => Ok(Linear {
                    constant,
                    terms: BTreeMap::new(),
                }),
                _ => Err(unsupported()),
            }
        };
        let get_factor = |expression: &Expression| -> Result<f64> {
            if self.mentions_stretch(expression) {
                return Err(unsupported());
            }
            match self.variables.get_value(expression)? {
                Value::Integer(number) => Ok(number as f64),
                Value::Float(number) if number.is_finite() => Ok(number),
                _ => Err(unsupported()),
            }
        };
        let length = match &expression.kind {
            ExpressionKind::Identifier { name } => self
                .variables
                .get_stretchy(name)
                .cloned()
                .ok_or_else(unsupported)?,
            ExpressionKind::UnaryExpression {
                op: UnaryOperator::Negate,
                expression,
            } => get_duration(expression)?.get_scaled(-1.0),
            ExpressionKind::BinaryExpression { op, lhs, rhs } => match op {
                BinaryOperator::Add => get_duration(lhs)?.add(&get_duration(rhs)?, 1.0),
                BinaryOperator::Subtract => get_duration(lhs)?.add(&get_duration(rhs)?, -1.0),
                BinaryOperator::Multiply if self.mentions_stretch(lhs) => {
                    get_duration(lhs)?.get_scaled(get_factor(rhs)?)
                }
                BinaryOperator::Multiply => get_duration(rhs)?.get_scaled(get_factor(lhs)?),
                BinaryOperator::Divide => {
                    let divisor = get_factor(rhs)?;
                    if divisor == 0.0 {
                        let message = "a duration is not divided by zero";
                        return Err(get_error(ErrorKind::InvalidInput, span, message));
                    }
                    get_duration(lhs)?.get_scaled(1.0 / divisor)
                }
                _ => return Err(unsupported()),
            },
            _ => return Err(unsupported()),
        };
        Ok(Some(length))
    }

    fn mentions_stretch(&self, expression: &Expression) -> bool {
        match &expression.kind {
            ExpressionKind::Identifier { name } => self.variables.has_stretchy(name),
            ExpressionKind::BinaryExpression { lhs, rhs, .. }
            | ExpressionKind::Concatenation { lhs, rhs } => {
                self.mentions_stretch(lhs) || self.mentions_stretch(rhs)
            }
            ExpressionKind::UnaryExpression { expression, .. } => self.mentions_stretch(expression),
            ExpressionKind::Cast { argument, .. } => self.mentions_stretch(argument),
            ExpressionKind::FunctionCall { arguments, .. } => arguments
                .iter()
                .any(|argument| self.mentions_stretch(argument)),
            _ => false,
        }
    }

    /// How long a `delay` is, in seconds.
    pub(super) fn get_delay(&self, expression: &Expression) -> Result<f64> {
        let Some(length) = self.get_linear(expression)? else {
            return self.variables.get_duration(expression);
        };
        let span = expression.span;
        let unsupported = || {
            let message = "a 'delay' with a stretch in it is converted in a 'box', which says \
                           what the stretch fills";
            get_error(ErrorKind::Unsupported, span, message)
        };
        if !self.stretches.is_filling {
            return Err(unsupported());
        }
        let mut seconds = length.constant;
        for (stretch, coefficient) in &length.terms {
            seconds += coefficient * self.stretches.values.get(stretch).ok_or_else(unsupported)?;
        }
        if seconds * 1e9 < -TOLERANCE_NS {
            let message = format!(
                "the delay comes to {} ns, and a duration cannot be negative",
                seconds * 1e9
            );
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        Ok(get_rounded(seconds.max(0.0)))
    }

    /// Records a statement of a box whose stretches are being solved, and converts it if
    /// what follows depends on it; says whether it did all there is to do with it.
    pub(super) fn record(&mut self, statement: &Statement) -> Result<bool> {
        if self.recorder.is_none() {
            return Ok(false);
        }
        let span = statement.span;
        match &statement.kind {
            StatementKind::DelayInstruction { duration, qubits } => {
                let length = match self.get_linear(duration)? {
                    Some(length) => length,
                    None => Linear {
                        constant: self.variables.get_duration(duration)?,
                        terms: BTreeMap::new(),
                    },
                };
                let qubits = self.get_all_qubits(qubits)?;
                self.push_recorded(span, qubits, length);
            }
            StatementKind::QuantumBarrier { qubits } => {
                let qubits = self.get_all_qubits(qubits)?;
                self.push_recorded(span, qubits, Linear::default());
            }
            StatementKind::QuantumNop { operands } => {
                // No synchronization: each qubit is in the box, and is held no time.
                for qubit in self.get_all_qubits(operands)?.unwrap_or_default() {
                    self.push_recorded(span, Some(vec![qubit]), Linear::default());
                }
            }
            StatementKind::QuantumGate { .. }
            | StatementKind::QuantumPhase { .. }
            | StatementKind::QuantumMeasurementStatement { .. }
            | StatementKind::QuantumReset { .. }
            | StatementKind::Box {
                duration: Some(_), ..
            }
            | StatementKind::ClassicalDeclaration {
                init_expression: Some(ast::Value::Measurement(_)),
                ..
            } => {
                let measured = self.measure_statements(span, std::slice::from_ref(statement));
                let (length, touched, fault) = match measured {
                    Ok((length, touched)) => (length, touched, None),
                    Err(error) => (0.0, Some(Vec::new()), Some(error)),
                };
                let (qubits, others) = match touched {
                    Some(touched) => {
                        // No qubit has a space in its name; bits and frames do.
                        let (others, qubits): (Vec<_>, Vec<_>) =
                            touched.into_iter().partition(|name| name.contains(' '));
                        (Some(qubits), others)
                    }
                    None => (None, Vec::new()),
                };
                let is_on_nothing = qubits.as_ref().is_some_and(Vec::is_empty) && others.is_empty();
                if let Some(recorder) = &mut self.recorder
                    && !(is_on_nothing && fault.is_none())
                {
                    recorder.push(Recorded {
                        span,
                        qubits,
                        others,
                        length: Linear {
                            constant: length,
                            terms: BTreeMap::new(),
                        },
                        fault,
                    });
                }
                // What it declares and measures is there for what follows.
                let recorder = self.recorder.take();
                let result = self.add_prepared(statement);
                self.recorder = recorder;
                result?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn push_recorded(&mut self, span: Span, qubits: Option<Vec<String>>, length: Linear) {
        if let Some(recorder) = &mut self.recorder {
            recorder.push(Recorded {
                span,
                qubits,
                others: Vec::new(),
                length,
                fault: None,
            });
        }
    }

    /// Converts a box, which lasts `seconds` if it is given a length.
    pub(super) fn add_box(
        &mut self,
        span: Span,
        seconds: Option<f64>,
        body: &[Statement],
    ) -> Result<()> {
        let add_plain = |converter: &mut Self| match seconds {
            Some(seconds) => {
                converter.add_timed(span, "box", seconds, |converter| converter.add_block(body))
            }
            None => converter.add_block(body),
        };
        if !self.stretches.is_used {
            return add_plain(self);
        }
        let mut trial = self.fork();
        trial.recorder = Some(Vec::new());
        trial.stretches.is_filling = false;
        let conditional_frames = trial.conditional_frames;
        trial.add_block(body)?;
        self.keep_reads(&trial);
        let entries = trial.recorder.take().unwrap_or_default();
        if entries.iter().all(|entry| entry.length.terms.is_empty()) {
            return add_plain(self);
        }
        if trial.conditional_frames != conditional_frames || trial.segment.is_some() {
            let message = "an 'if' on what is measured in a box with a stretch is not converted";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        }
        let (total, values) = solve(span, seconds, entries, &self.stretches.values)?;
        self.stretches.values.extend(values);
        // In a box whose stretches are solved, this one is one statement of the outer one.
        if self.recorder.is_some() {
            let message = "a box without a duration that has a stretch, in another box with one, \
                           is not converted: give it a duration";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        }
        let was_filling = std::mem::replace(&mut self.stretches.is_filling, true);
        let result = self.add_timed(span, "box", total, |converter| converter.add_block(body));
        self.stretches.is_filling = was_filling;
        result
    }

    /// `get_phase(frame)`, in radians, from 0 to a turn.
    pub(super) fn get_phase(&mut self, span: Span, frame: &Frame) -> Result<f64> {
        self.phase_reads.entry(frame.clock.clone()).or_insert(span);
        let degrees = self.pulses.current_phases.get(&frame.clock);
        Ok(degrees
            .copied()
            .unwrap_or(0.0)
            .rem_euclid(360.0)
            .to_radians())
    }

    /// Notes a change of the phase of the clock of a frame.
    pub(super) fn note_phase(&mut self, frame: &Frame) {
        self.pulses
            .phase_frames
            .entry(frame.clock.clone())
            .or_default()
            .insert(frame.track.clone());
        if self.conditional_frames.is_some() {
            self.pulses.conditional_phases.insert(frame.clock.clone());
        }
    }

    /// Refuses a `get_phase` whose clock has a phase that is not only what the frame it was
    /// read of did to it: when that is done is then not known here.
    pub(super) fn check_phase_reads(&self) -> Result<()> {
        if self.phase_reads.is_empty() {
            return Ok(());
        }
        let mut by_device = BTreeSet::new();
        add_device_shifts(&self.schedule, &mut by_device);
        for (clock, &span) in &self.phase_reads {
            let reason = if by_device.contains(clock) {
                "a gate that is done as the device configuration says shifts or resets it: a \
                 virtual Z, a 'cz' or a measurement, wherever it is in the program"
            } else if self.pulses.conditional_phases.contains(clock) {
                "it is changed in an 'if' on what is measured"
            } else if self.pulses.phase_frames.get(clock).map_or(0, BTreeSet::len) > 1 {
                "more than one frame changes it, and which does so first is known when the \
                 schedule is timed"
            } else {
                continue;
            };
            let message =
                format!("'get_phase' of a frame on the clock '{clock}' is not converted: {reason}");
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
        Ok(())
    }
}

/// The clocks that the gates of a schedule that are left to the device may shift or reset.
fn add_device_shifts(schedule: &Schedule, clocks: &mut BTreeSet<String>) {
    for schedulable in &schedule.operations {
        add_operation_shifts(&schedulable.operation, clocks);
    }
}

fn add_operation_shifts(operation: &Operation, clocks: &mut BTreeSet<String>) {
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
        Operation::Pulse(_) => {}
    }
}

/// A number of seconds to the attosecond, as a duration in `dt` is.
fn get_rounded(seconds: f64) -> f64 {
    (seconds * 1e18).round() / 1e18
}

/// The qubits that are held together between two synchronizations, and how long what is on
/// them takes, in ns.
struct Line {
    qubits: BTreeSet<String>,
    length: Linear,
    span: Span,
}

/// How long a box with stretches lasts, in seconds, and what each of its stretches is.
///
/// The box is cut where all its qubits are synchronized. In each cut, the qubits that are on
/// statements together make a line, and each line with a stretch fills the cut: it lasts as
/// long as the longest, or, in a box with a duration, what that leaves. Stretches that the
/// equations leave open are the same length where they are in one line.
fn solve(
    span: Span,
    seconds: Option<f64>,
    entries: Vec<Recorded>,
    known: &BTreeMap<usize, f64>,
) -> Result<(f64, BTreeMap<usize, f64>)> {
    let unsupported = |span: Span, message: &str| get_error(ErrorKind::Unsupported, span, message);
    let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
    if let Some(fault) = entries.iter().find_map(|entry| entry.fault.clone()) {
        return Err(fault);
    }
    let all: BTreeSet<String> = entries
        .iter()
        .filter_map(|entry| entry.qubits.as_ref())
        .flatten()
        .cloned()
        .collect();
    let is_on_all = |entry: &Recorded| {
        entry
            .qubits
            .as_ref()
            .is_none_or(|qubits| all.iter().all(|qubit| qubits.contains(qubit)))
    };
    // Where nothing is on part of the qubits alone, there is nothing to synchronize.
    let has_parts = entries.iter().any(|entry| !is_on_all(entry));
    let mut cuts: Vec<Vec<Line>> = vec![Vec::new()];
    let mut held: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for entry in &entries {
        let qubits = match &entry.qubits {
            Some(qubits) if !is_on_all(entry) => qubits.iter().cloned().collect(),
            _ => all.clone(),
        };
        if qubits.is_empty() && !all.is_empty() {
            return Err(unsupported(
                entry.span,
                "what plays on frames alone in a box with a stretch is not converted",
            ));
        }
        for other in &entry.others {
            if held.entry(other.clone()).or_insert_with(|| qubits.clone()) != &qubits {
                return Err(unsupported(
                    entry.span,
                    "a frame or a bit that different qubits of a box with a stretch use is not \
                     converted",
                ));
            }
        }
        let length = Linear {
            constant: entry.length.constant * 1e9,
            terms: entry.length.terms.clone(),
        };
        let line = Line {
            qubits,
            length,
            span: entry.span,
        };
        if has_parts && is_on_all(entry) {
            cuts.push(vec![line]);
            cuts.push(Vec::new());
            continue;
        }
        let Some(cut) = cuts.last_mut() else {
            continue;
        };
        let same = cut.iter().position(|other| other.qubits == line.qubits);
        match same {
            Some(index) => {
                let other = &mut cut[index].length;
                *other = std::mem::take(other).add(&line.length, 1.0);
            }
            None if cut
                .iter()
                .any(|other| !other.qubits.is_disjoint(&line.qubits)) =>
            {
                return Err(unsupported(
                    line.span,
                    "a box with a stretch is converted where the statements between two \
                     synchronizations of all its qubits are on the same qubits or on none in \
                     common",
                ));
            }
            None => cut.push(line),
        }
    }

    // The unknowns: the stretches, then how long each cut with a stretch is.
    let stretches: Vec<usize> = entries
        .iter()
        .flat_map(|entry| entry.length.terms.keys().copied())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let is_stretchy = |cut: &Vec<Line>| cut.iter().any(|line| !line.length.terms.is_empty());
    let get_longest = |cut: &Vec<Line>| {
        cut.iter()
            .map(|line| line.length.constant)
            .fold(0.0, f64::max)
    };
    let free_cuts = match seconds {
        Some(_) => cuts.iter().filter(|cut| is_stretchy(cut)).count(),
        None => 0,
    };
    let unknowns = stretches.len() + free_cuts;
    let get_column = |stretch: &usize| stretches.binary_search(stretch).unwrap_or(0);
    let mut equations: Vec<Vec<f64>> = Vec::new();
    let mut shared: Vec<Vec<usize>> = Vec::new();
    let mut fixed = 0.0;
    let mut cut_column = stretches.len();
    for cut in &cuts {
        if !is_stretchy(cut) {
            fixed += get_longest(cut);
            continue;
        }
        for line in cut.iter().filter(|line| !line.length.terms.is_empty()) {
            let mut equation = vec![0.0; unknowns + 1];
            for (stretch, coefficient) in &line.length.terms {
                equation[get_column(stretch)] = *coefficient;
            }
            equation[unknowns] = -line.length.constant;
            match seconds {
                Some(_) => equation[cut_column] = -1.0,
                None => equation[unknowns] += get_longest(cut),
            }
            equations.push(equation);
            shared.push(line.length.terms.keys().map(get_column).collect());
        }
        if seconds.is_some() {
            cut_column += 1;
        }
    }
    if let Some(seconds) = seconds {
        let mut equation = vec![0.0; unknowns + 1];
        equation[stretches.len()..unknowns].fill(1.0);
        equation[unknowns] = seconds * 1e9 - fixed;
        equations.push(equation);
    }
    for (column, stretch) in stretches.iter().enumerate() {
        if let Some(value) = known.get(stretch) {
            let mut equation = vec![0.0; unknowns + 1];
            equation[column] = 1.0;
            equation[unknowns] = value * 1e9;
            equations.push(equation);
        }
    }

    let none = "no lengths of the stretches fill the box: what is on its qubits cannot all be \
                made to end together";
    let mut solution = reduce(&equations, unknowns).ok_or_else(|| invalid(none))?;
    if solution.iter().any(Option::is_none) {
        // What is open is shared equally by the stretches of a line.
        for columns in &shared {
            let open: Vec<usize> = columns
                .iter()
                .copied()
                .filter(|&column| solution[column].is_none())
                .collect();
            for pair in open.windows(2) {
                let mut equation = vec![0.0; unknowns + 1];
                equation[pair[0]] = 1.0;
                equation[pair[1]] = -1.0;
                equations.push(equation);
            }
        }
        solution = reduce(&equations, unknowns).ok_or_else(|| invalid(none))?;
    }
    let Some(solution) = solution.into_iter().collect::<Option<Vec<f64>>>() else {
        return Err(unsupported(
            span,
            "the stretches of this box are not determined: more than one choice of lengths \
             fills it, such as stretches on both sides of a synchronization",
        ));
    };
    let mut values = BTreeMap::new();
    for (column, &stretch) in stretches.iter().enumerate() {
        if solution[column] < -TOLERANCE_NS {
            return Err(invalid(&format!(
                "a stretch of the box would be {} ns: what is on its qubits takes longer than \
                 the box",
                (solution[column] * 1e3).round() / 1e3
            )));
        }
        values.insert(stretch, get_rounded(solution[column].max(0.0) * 1e-9));
    }
    // Each cut is as long as its lines with a stretch, and none of the others is longer.
    let mut total = 0.0;
    let mut cut_column = stretches.len();
    for cut in &cuts {
        if !is_stretchy(cut) {
            total += get_longest(cut);
            continue;
        }
        let length = match seconds {
            Some(_) => {
                cut_column += 1;
                solution[cut_column - 1]
            }
            None => get_longest(cut),
        };
        let too_long = cut.iter().any(|line| {
            line.length.terms.is_empty() && line.length.constant > length + TOLERANCE_NS
        });
        if too_long {
            return Err(invalid(none));
        }
        total += length;
    }
    let total = seconds.unwrap_or_else(|| get_rounded(total * 1e-9));
    Ok((total, values))
}

/// What the linear equations, each the factors of the unknowns and then what they add up to,
/// make of each unknown: none of one they leave open. None at all if they contradict.
fn reduce(equations: &[Vec<f64>], unknowns: usize) -> Option<Vec<Option<f64>>> {
    let mut rows = equations.to_vec();
    let mut pivots = Vec::new();
    for column in 0..unknowns {
        let rank = pivots.len();
        let largest = (rank..rows.len())
            .max_by(|&a, &b| rows[a][column].abs().total_cmp(&rows[b][column].abs()));
        let Some(largest) = largest.filter(|&row| rows[row][column].abs() > 1e-9) else {
            continue;
        };
        rows.swap(rank, largest);
        let factor = rows[rank][column];
        rows[rank].iter_mut().for_each(|value| *value /= factor);
        let pivot = rows[rank].clone();
        for (index, row) in rows.iter_mut().enumerate() {
            let times = row[column];
            if index != rank && times != 0.0 {
                for (value, of_pivot) in row.iter_mut().zip(&pivot) {
                    *value -= times * of_pivot;
                }
            }
        }
        pivots.push(column);
    }
    if rows[pivots.len()..]
        .iter()
        .any(|row| row[unknowns].abs() > TOLERANCE_NS)
    {
        return None;
    }
    let mut solution = vec![None; unknowns];
    for (row, &column) in rows.iter().zip(&pivots) {
        let is_open = (0..unknowns).any(|other| other != column && row[other].abs() > 1e-9);
        if !is_open {
            solution[column] = Some(row[unknowns]);
        }
    }
    Some(solution)
}
