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
use std::rc::Rc;

use rfqontrol_error::{Detail, Error, ErrorKind, Result};
use rfqontrol_qasm::ast::{
    self, BinaryOperator, ClassicalType, ClassicalTypeKind, Expression, ExpressionKind, Identifier,
    Span, Statement, StatementKind, UnaryOperator,
};

use super::calibrations::add_all_statements;
use super::options::Trees;
use super::pulses::Frame;
use super::values::{PhaseSum, Value};
use super::{Converter, get_error};
use crate::compile::compile_to_time;
use crate::deferred::DeferredOperation;
use crate::device::{QuantumDevice, SchedulingStrategy};
use crate::gate::GateOperation;
use crate::linear::{TOLERANCE_NS, solve_shared};
use crate::pulse::get_duration;
use crate::schedule::{Operation, Schedule};

/// How many boxes that have stretches to solve may be inside one another.
const MAX_SOLVING: usize = 3;

/// The stretches of a program.
#[derive(Clone, Default)]
pub(super) struct Stretches {
    /// Whether the program declares a stretch anywhere.
    is_used: bool,
    /// The names that are a stretch, or a duration with one in it, anywhere in the program.
    stretchy_names: Rc<BTreeSet<String>>,
    /// Whether a subroutine delays by one of these.
    is_stretchy_subroutine: bool,
    /// The number of the next `stretch` that is declared.
    next: usize,
    /// What each stretch that was solved is, in seconds, by its number.
    values: BTreeMap<usize, f64>,
    /// Whether a box whose stretches are solved is being converted.
    is_filling: bool,
    /// Whether statements are converted apart to know how long they take.
    is_measuring: bool,
    /// What each stretch is called in the schedule, by its number.
    names: BTreeMap<usize, String>,
}

/// How long a `delay` is.
pub(super) enum Delay {
    /// Seconds.
    Waited(f64),
    /// One with a stretch outside a box, which is solved as the schedule is compiled.
    Stretched(DeferredOperation),
}

impl Stretches {
    /// Notes, before anything is converted, what of the program and of the files it includes
    /// is a stretch or may delay by one.
    pub(super) fn note(&mut self, program: &[Statement], trees: &Trees) {
        let mut all = Vec::new();
        add_all_statements(program, &mut all);
        for tree in trees.values().flatten() {
            add_all_statements(&tree.statements, &mut all);
        }
        let subroutines: Vec<&[Statement]> = all
            .iter()
            .filter_map(|statement| match &statement.kind {
                StatementKind::SubroutineDefinition { body, .. } => Some(body.as_slice()),
                _ => None,
            })
            .collect();
        let mut in_subroutines = Vec::new();
        for body in subroutines {
            add_all_statements(body, &mut in_subroutines);
        }
        all.extend(&in_subroutines);
        let mut names = BTreeSet::new();
        // Of each duration, the names its value has: it is stretchy if one of them is.
        let mut uses: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let mut found = Vec::new();
        for statement in &all {
            let StatementKind::ClassicalDeclaration {
                classical_type,
                identifier,
                init_expression,
            } = &statement.kind
            else {
                continue;
            };
            let name = identifier.name.as_str();
            match (&classical_type.kind, init_expression) {
                (ClassicalTypeKind::StretchType, _) => {
                    self.is_used = true;
                    found.push(name);
                }
                (ClassicalTypeKind::DurationType, Some(ast::Value::Expression(value))) => {
                    let mut used = Vec::new();
                    add_names(value, &mut used);
                    for used in used {
                        uses.entry(used).or_default().push(name);
                    }
                }
                _ => {}
            }
        }
        while let Some(name) = found.pop() {
            if names.insert(name.to_owned()) {
                found.extend(uses.get(name).into_iter().flatten());
            }
        }
        self.stretchy_names = Rc::new(names);
        self.is_stretchy_subroutine = in_subroutines.iter().any(|statement| {
            matches!(&statement.kind, StatementKind::DelayInstruction { duration, .. }
                if self.is_stretchy(duration))
        });
    }

    fn is_stretchy(&self, expression: &Expression) -> bool {
        let mut names = Vec::new();
        add_names(expression, &mut names);
        names.iter().any(|name| self.stretchy_names.contains(*name))
    }

    /// Whether the statements of a box may have a delay by a stretch for the box to solve:
    /// one of their own, or of a block, a loop, a branch or a box without a duration among
    /// them. A box with a duration solves its own. This says so of more boxes than have one,
    /// and of none less.
    fn needs_solving(&self, body: &[Statement]) -> bool {
        if self.is_stretchy_subroutine {
            return true;
        }
        body.iter().any(|statement| match &statement.kind {
            StatementKind::DelayInstruction { duration, .. } => self.is_stretchy(duration),
            StatementKind::CompoundStatement { statements: body }
            | StatementKind::CalibrationStatement { body }
            | StatementKind::Box {
                duration: None,
                body,
                ..
            }
            | StatementKind::WhileLoop { block: body, .. }
            | StatementKind::ForInLoop { block: body, .. } => self.needs_solving(body),
            StatementKind::BranchingStatement {
                if_block,
                else_block,
                ..
            } => self.needs_solving(if_block) || self.needs_solving(else_block),
            StatementKind::SwitchStatement { cases, default, .. } => {
                let blocks = cases.iter().map(|(_, block)| block).chain(default);
                blocks
                    .into_iter()
                    .any(|block| self.needs_solving(&block.statements))
            }
            _ => false,
        })
    }
}

/// The names that an expression has.
fn add_names<'a>(expression: &'a Expression, names: &mut Vec<&'a str>) {
    match &expression.kind {
        ExpressionKind::Identifier { name } => names.push(name),
        ExpressionKind::BinaryExpression { lhs, rhs, .. }
        | ExpressionKind::Concatenation { lhs, rhs } => {
            add_names(lhs, names);
            add_names(rhs, names);
        }
        ExpressionKind::UnaryExpression { expression, .. } => add_names(expression, names),
        ExpressionKind::Cast { argument, .. } => add_names(argument, names),
        ExpressionKind::FunctionCall { arguments, .. } => {
            for argument in arguments {
                add_names(argument, names);
            }
        }
        _ => {}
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
    /// The steps a copy takes, which are more as what is copied grows.
    fn get_fork_work(&self) -> u64 {
        let copied = self.stretches.names.len() + self.measured.len() + self.bit_values.len();
        16 + copied as u64
    }

    /// A copy that what is converted in changes nothing of this one: its schedule and what
    /// is busy are empty.
    fn fork(&mut self) -> Self {
        let schedule = std::mem::replace(&mut self.schedule, Schedule::new("", 1));
        let tracks = std::mem::take(&mut self.tracks);
        // What is only added to, and grows with the program as it is unrolled, is not copied:
        // what the copy adds is dropped with it.
        let parents = std::mem::take(&mut self.parents);
        let late_labels = std::mem::take(&mut self.late_labels);
        let acquisitions = std::mem::take(&mut self.ruled.acquisitions);
        let blocks = std::mem::take(&mut self.ruled.blocks);
        let mut fork = self.clone();
        self.parents = parents;
        self.late_labels = late_labels;
        self.ruled.acquisitions = acquisitions;
        self.ruled.blocks = blocks;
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
        self.work.spend(self.get_fork_work(), span)?;
        let mut fork = Box::new(self.fork());
        fork.recorder = None;
        fork.stretches.is_filling = false;
        fork.stretches.is_measuring = true;
        fork.conditional_frames = None;
        fork.conditions.clear();
        fork.segment = None;
        fork.add_body(statements)?;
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
            Some(device) => compile_to_time(&fork.schedule, device).map_err(|error| {
                let mut placed = get_error(error.kind, span, &error.message);
                placed.detail = error.detail;
                placed
            })?,
            None => {
                let device = QuantumDevice {
                    name: String::new(),
                    elements: BTreeMap::new(),
                    edges: BTreeMap::new(),
                    cfg_sched_repetitions: None,
                    keep_original_schedule: None,
                    program_rules: None,
                    hardware_config: None,
                    scheduling_strategy: SchedulingStrategy::default(),
                };
                compile_to_time(&fork.schedule, &device).map_err(|error| {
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
                let name = &identifier.name;
                // They are all gone through for the name.
                let count = self.stretches.names.len() as u64;
                self.work.spend(count, identifier.span)?;
                let is_taken = self.stretches.names.values().any(|taken| taken == name);
                let name = match is_taken {
                    true => format!("{name}.{stretch}"),
                    false => name.clone(),
                };
                self.stretches.names.insert(stretch, name);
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

    /// How long a `delay` is, or what it waits if that is solved later.
    pub(super) fn get_delay(&mut self, expression: &Expression) -> Result<Delay> {
        let Some(length) = self.get_linear(expression)? else {
            return Ok(Delay::Waited(self.variables.get_duration(expression)?));
        };
        let span = expression.span;
        let unsupported = |message: &str| get_error(ErrorKind::Unsupported, span, message);
        if !self.stretches.is_filling {
            if length.terms.is_empty() {
                return Ok(Delay::Waited(get_waited(span, length.constant)?));
            }
            if self.stretches.is_measuring {
                return Err(unsupported(
                    "how long a 'delay' with a stretch outside a 'box' takes is not known \
                     apart from the program it is in",
                ));
            }
            if self.conditional_frames.is_some() {
                return Err(unsupported(
                    "a 'delay' with a stretch in an 'if' on what is measured is not converted",
                ));
            }
            self.needs_syncs.set(true);
            let stretches = length
                .terms
                .iter()
                .map(|(stretch, factor)| (self.get_stretch_name(*stretch), *factor))
                .collect();
            return Ok(Delay::Stretched(DeferredOperation::StretchDelay {
                duration: length.constant,
                stretches,
            }));
        }
        let mut seconds = length.constant;
        for (stretch, coefficient) in &length.terms {
            let value = self.stretches.values.get(stretch).ok_or_else(|| {
                unsupported("a stretch of this 'delay' is not solved by the 'box' it is in")
            })?;
            seconds += coefficient * value;
        }
        Ok(Delay::Waited(get_waited(span, seconds)?))
    }

    fn get_stretch_name(&self, stretch: usize) -> String {
        self.stretches
            .names
            .get(&stretch)
            .cloned()
            .unwrap_or_else(|| format!(".{stretch}"))
    }

    /// Puts into each delay outside a box what a box solved its stretches to: a stretch has
    /// one value in the whole program.
    pub(super) fn set_solved_stretches(&mut self) -> Result<()> {
        if !self.needs_syncs.get() {
            return Ok(());
        }
        let solved: BTreeMap<String, f64> = self
            .stretches
            .values
            .iter()
            .map(|(&stretch, &value)| (self.get_stretch_name(stretch), value))
            .collect();
        for schedulable in &mut self.schedule.operations {
            let Operation::Deferred(DeferredOperation::StretchDelay {
                duration,
                stretches,
            }) = &mut schedulable.operation
            else {
                continue;
            };
            stretches.retain(|name, factor| {
                let value = solved.get(name);
                *duration += value.map_or(0.0, |value| *factor * value);
                value.is_none()
            });
            if stretches.is_empty() {
                if *duration * 1e9 < -TOLERANCE_NS {
                    let message = format!(
                        "a delay with a stretch comes to {} ns, and a duration cannot be \
                         negative",
                        *duration * 1e9
                    );
                    return Err(Error::new(ErrorKind::InvalidInput, message));
                }
                *duration = get_rounded(duration.max(0.0));
            }
        }
        Ok(())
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
        // A box that has no stretch to solve is converted once, whatever is in it.
        if self.stretches.is_used && self.stretches.needs_solving(body) {
            return self.add_solved_box(span, seconds, body);
        }
        self.add_plain_box(span, seconds, body)
    }

    /// A box whose stretches, if it has any, need no solving.
    fn add_plain_box(
        &mut self,
        span: Span,
        seconds: Option<f64>,
        body: &[Statement],
    ) -> Result<()> {
        match seconds {
            Some(seconds) => {
                self.add_timed(span, "box", seconds, |converter| converter.add_block(body))
            }
            None => self.add_block(body),
        }
    }

    /// A box that may have stretches to solve. It is converted twice, and what is in it
    /// more often where one such box is in another, so they nest only so deep.
    fn add_solved_box(
        &mut self,
        span: Span,
        seconds: Option<f64>,
        body: &[Statement],
    ) -> Result<()> {
        if self.solving >= MAX_SOLVING {
            return Err(get_too_deep_to_solve(span));
        }
        self.solving += 1;
        let result = self.add_stretched_box(span, seconds, body);
        self.solving -= 1;
        result
    }

    /// The stretches of a box are solved, and it is converted with what they are.
    fn add_stretched_box(
        &mut self,
        span: Span,
        seconds: Option<f64>,
        body: &[Statement],
    ) -> Result<()> {
        // A body that has a box in it comes back here, so the copy it is tried in is not on
        // the stack.
        self.work.spend(self.get_fork_work(), span)?;
        let mut trial = self.fork_to_solve();
        let conditional_frames = trial.conditional_frames;
        trial.add_block(body)?;
        self.keep_reads(&trial);
        let entries = trial.recorder.take().unwrap_or_default();
        if entries.iter().all(|entry| entry.length.terms.is_empty()) {
            return self.add_plain_box(span, seconds, body);
        }
        if trial.conditional_frames != conditional_frames || trial.segment.is_some() {
            let message = "an 'if' on what is measured in a box with a stretch is not converted";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        }
        drop(trial);
        let total = self.solve_box(span, seconds, entries)?;
        let was_filling = std::mem::replace(&mut self.stretches.is_filling, true);
        let result = self.add_timed(span, "box", total, |converter| converter.add_block(body));
        self.stretches.is_filling = was_filling;
        result
    }

    /// A copy in which the statements of a box are recorded, and nothing of them filled in.
    #[inline(never)]
    fn fork_to_solve(&mut self) -> Box<Self> {
        let mut trial = Box::new(self.fork());
        trial.recorder = Some(Vec::new());
        trial.stretches.is_filling = false;
        trial
    }

    /// Solves the stretches of a box from its statements, and gives how long it takes.
    #[inline(never)]
    fn solve_box(
        &mut self,
        span: Span,
        seconds: Option<f64>,
        entries: Vec<Recorded>,
    ) -> Result<f64> {
        // The equations take the time of their number and that of the stretches, squared.
        let count = entries
            .iter()
            .filter(|entry| !entry.length.terms.is_empty())
            .count() as u64;
        let work = count.saturating_mul(count).saturating_mul(count) / 64;
        self.work.spend(work.max(entries.len() as u64), span)?;
        let (total, values) = solve(span, seconds, entries, &self.stretches.values)?;
        self.stretches.values.extend(values);
        // In a box whose stretches are solved, this one is one statement of the outer one.
        if self.recorder.is_some() {
            let message = "a box without a duration that has a stretch, in another box with one, \
                           is not converted: give it a duration";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        }
        Ok(total)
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

    /// Reads the phase of the clock of a frame as the schedule is compiled: where the
    /// frame is by now.
    pub(super) fn read_phase(&mut self, span: Span, frame: &Frame) -> Result<()> {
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
    pub(super) fn get_phase_sum(&self, expression: &Expression) -> Result<Option<PhaseSum>> {
        if !self.variables.mentions_phase(expression) {
            return Ok(None);
        }
        let span = expression.span;
        let unsupported = || {
            let message = "a 'get_phase' that is read when the schedule is compiled is added \
                           to, taken from, and multiplied and divided by known numbers";
            get_error(ErrorKind::Unsupported, span, message)
        };
        let get_sum = |expression: &Expression| -> Result<PhaseSum> {
            if let Some(sum) = self.get_phase_sum(expression)? {
                return Ok(sum);
            }
            Ok(PhaseSum {
                radians: self.variables.get_angle(expression)?,
                readings: BTreeMap::new(),
            })
        };
        let get_factor = |expression: &Expression| -> Result<f64> {
            if self.variables.mentions_phase(expression) {
                return Err(unsupported());
            }
            match self.variables.get_value(expression)? {
                Value::Integer(number) => Ok(number as f64),
                Value::Float(number) if number.is_finite() => Ok(number),
                _ => Err(unsupported()),
            }
        };
        let sum = match &expression.kind {
            ExpressionKind::Identifier { name } => self
                .variables
                .get_phase_variable(name)
                .cloned()
                .ok_or_else(unsupported)?,
            ExpressionKind::FunctionCall { .. } => PhaseSum {
                radians: 0.0,
                readings: BTreeMap::from([(
                    self.variables
                        .get_reading(span)
                        .ok_or_else(unsupported)?
                        .to_owned(),
                    1.0,
                )]),
            },
            ExpressionKind::UnaryExpression {
                op: UnaryOperator::Negate,
                expression,
            } => get_sum(expression)?.get_scaled(-1.0),
            ExpressionKind::BinaryExpression { op, lhs, rhs } => match op {
                BinaryOperator::Add => get_sum(lhs)?.add(&get_sum(rhs)?, 1.0),
                BinaryOperator::Subtract => get_sum(lhs)?.add(&get_sum(rhs)?, -1.0),
                BinaryOperator::Multiply if self.variables.mentions_phase(lhs) => {
                    get_sum(lhs)?.get_scaled(get_factor(rhs)?)
                }
                BinaryOperator::Multiply => get_sum(rhs)?.get_scaled(get_factor(lhs)?),
                BinaryOperator::Divide => {
                    let divisor = get_factor(rhs)?;
                    if divisor == 0.0 {
                        let message = "a phase is not divided by zero";
                        return Err(get_error(ErrorKind::InvalidInput, span, message));
                    }
                    get_sum(lhs)?.get_scaled(1.0 / divisor)
                }
                _ => return Err(unsupported()),
            },
            _ => return Err(unsupported()),
        };
        Ok(Some(sum))
    }

    /// Declares a `float` or an `angle` of a phase that is read later, and says whether the
    /// declaration was one.
    pub(super) fn add_read_phase(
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
    pub(super) fn add_phase_of_reads(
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
    pub(super) fn check_phase_reads(&self) -> Result<BTreeSet<String>> {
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
        Operation::Pulse(_) | Operation::Deferred(_) => {}
    }
}

/// The error of a box with stretches inside too many others.
#[inline(never)]
fn get_too_deep_to_solve(span: Span) -> Error {
    let message = format!(
        "boxes whose stretches are solved are inside one another more than {MAX_SOLVING} deep"
    );
    get_error(ErrorKind::Unsupported, span, &message).with_detail(Detail::TooDeep {
        max: MAX_SOLVING as u64,
    })
}

/// What a `delay` waits, whose stretches come to `seconds`.
fn get_waited(span: Span, seconds: f64) -> Result<f64> {
    if seconds * 1e9 < -TOLERANCE_NS {
        let message = format!(
            "the delay comes to {} ns, and a duration cannot be negative",
            seconds * 1e9
        );
        return Err(get_error(ErrorKind::InvalidInput, span, &message));
    }
    Ok(get_rounded(seconds.max(0.0)))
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
        entry.qubits.as_ref().is_none_or(|qubits| {
            let own: BTreeSet<&String> = qubits.iter().collect();
            all.iter().all(|qubit| own.contains(qubit))
        })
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
    let solution = solve_shared(equations, unknowns, &shared).ok_or_else(|| invalid(none))?;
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
