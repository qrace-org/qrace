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

//! What depends on how long operations take and on what is done later: `durationof`, the
//! solving of `stretch`, and `get_phase`.
//!
//! How long a gate takes is what compiling it for the device says, so the statements in
//! question are converted apart, in a copy of the converter, and compiled. A box with a
//! stretch in it is first converted apart statement by statement, its stretches are solved,
//! and it is then converted with the lengths they come to.

mod boxes;
mod phases;

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use crate::error::{Error, ErrorKind, Result};
use crate::qasm::ast::{
    self, BinaryOperator, ClassicalType, ClassicalTypeKind, Expression, ExpressionKind, Identifier,
    Span, Statement, StatementKind, UnaryOperator,
};

use super::calibrations::add_all_statements;
use super::options::Trees;
use super::values::Value;
use super::{Converter, get_error};
use crate::schedule::compile::compile_to_time;
use crate::schedule::deferred::DeferredOperation;
use crate::schedule::device::{QuantumDevice, SchedulingStrategy};
use crate::schedule::linear::TOLERANCE_NS;
use crate::schedule::pulse::get_duration;
use crate::schedule::untimed::{Operation, Schedule};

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
        let in_subroutines = get_subroutine_statements(&all);
        all.extend(&in_subroutines);
        self.note_names(&all);
        self.is_stretchy_subroutine = in_subroutines.iter().any(|statement| {
            matches!(&statement.kind, StatementKind::DelayInstruction { duration, .. }
                if self.is_stretchy(duration))
        });
    }

    /// Notes whether `statements` declare a stretch, and every name that is a stretch or a
    /// duration with one in it.
    fn note_names(&mut self, statements: &[&Statement]) {
        // Of each duration, the names its value has: it is stretchy if one of them is.
        let mut uses: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let mut found = Vec::new();
        for statement in statements {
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
        let mut names = BTreeSet::new();
        while let Some(name) = found.pop() {
            if names.insert(name.to_owned()) {
                found.extend(uses.get(name).into_iter().flatten());
            }
        }
        self.stretchy_names = Rc::new(names);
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

/// The statements of every subroutine among `statements`, those in its blocks included.
// `'a`: what is returned borrows the statements of the program, not the list of them.
fn get_subroutine_statements<'a>(statements: &[&'a Statement]) -> Vec<&'a Statement> {
    let mut in_subroutines = Vec::new();
    for statement in statements {
        if let StatementKind::SubroutineDefinition { body, .. } = &statement.kind {
            add_all_statements(body, &mut in_subroutines);
        }
    }
    in_subroutines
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
    /// A duration with no stretch in it.
    fn new(constant: f64) -> Self {
        Self {
            constant,
            terms: BTreeMap::new(),
        }
    }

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

impl Converter<'_> {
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
        let is_duration = matches!(classical_type.kind, ClassicalTypeKind::DurationType);
        let length = match value {
            Some(value) if is_stretch || is_duration => self.get_linear(value)?,
            _ => None,
        };
        if !is_stretch && length.is_none() {
            return Ok(false);
        }
        self.check_is_new(identifier)?;
        let length = match (length, value) {
            (Some(length), _) => length,
            (None, Some(value)) => Linear::new(self.variables.get_duration(value)?),
            (None, None) => self.add_new_stretch(identifier)?,
        };
        self.variables.add_stretchy(&identifier.name, length);
        Ok(true)
    }

    /// Numbers a `stretch` that is declared, and gives it a name of its own.
    fn add_new_stretch(&mut self, identifier: &Identifier) -> Result<Linear> {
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
        Ok(Linear {
            constant: 0.0,
            terms: BTreeMap::from([(stretch, 1.0)]),
        })
    }

    /// What an expression with a stretch in it comes to; none for one without.
    fn get_linear(&self, expression: &Expression) -> Result<Option<Linear>> {
        if !self.mentions_stretch(expression) {
            return Ok(None);
        }
        let span = expression.span;
        let length = match &expression.kind {
            ExpressionKind::Identifier { name } => self
                .variables
                .get_stretchy(name)
                .cloned()
                .ok_or_else(|| get_not_linear(span))?,
            ExpressionKind::UnaryExpression {
                op: UnaryOperator::Negate,
                expression,
            } => self.get_term(span, expression)?.get_scaled(-1.0),
            ExpressionKind::BinaryExpression { op, lhs, rhs } => {
                self.get_linear_of_two(span, *op, lhs, rhs)?
            }
            _ => return Err(get_not_linear(span)),
        };
        Ok(Some(length))
    }

    /// What `lhs op rhs` comes to, one of which has a stretch in it.
    fn get_linear_of_two(
        &self,
        span: Span,
        op: BinaryOperator,
        lhs: &Expression,
        rhs: &Expression,
    ) -> Result<Linear> {
        Ok(match op {
            BinaryOperator::Add => self
                .get_term(span, lhs)?
                .add(&self.get_term(span, rhs)?, 1.0),
            BinaryOperator::Subtract => self
                .get_term(span, lhs)?
                .add(&self.get_term(span, rhs)?, -1.0),
            BinaryOperator::Multiply if self.mentions_stretch(lhs) => self
                .get_term(span, lhs)?
                .get_scaled(self.get_factor(span, rhs)?),
            BinaryOperator::Multiply => self
                .get_term(span, rhs)?
                .get_scaled(self.get_factor(span, lhs)?),
            BinaryOperator::Divide => {
                let divisor = self.get_factor(span, rhs)?;
                if divisor == 0.0 {
                    let message = "a duration is not divided by zero";
                    return Err(get_error(ErrorKind::InvalidInput, span, message));
                }
                self.get_term(span, lhs)?.get_scaled(1.0 / divisor)
            }
            _ => return Err(get_not_linear(span)),
        })
    }

    /// A duration in a sum of stretches and durations. `span` is where the sum is.
    fn get_term(&self, span: Span, expression: &Expression) -> Result<Linear> {
        if let Some(length) = self.get_linear(expression)? {
            return Ok(length);
        }
        match self.variables.get_value(expression)? {
            Value::Duration(constant) => Ok(Linear::new(constant)),
            _ => Err(get_not_linear(span)),
        }
    }

    /// A number that a duration with a stretch is multiplied or divided by.
    fn get_factor(&self, span: Span, expression: &Expression) -> Result<f64> {
        if self.mentions_stretch(expression) {
            return Err(get_not_linear(span));
        }
        match self.variables.get_value(expression)? {
            Value::Integer(number) => Ok(number as f64),
            Value::Float(number) if number.is_finite() => Ok(number),
            _ => Err(get_not_linear(span)),
        }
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
        if self.stretches.is_filling {
            self.get_solved_delay(span, &length)
        } else {
            self.get_unsolved_delay(span, length)
        }
    }

    /// A `delay` with a stretch in a box whose stretches are solved.
    fn get_solved_delay(&self, span: Span, length: &Linear) -> Result<Delay> {
        let mut seconds = length.constant;
        for (stretch, coefficient) in &length.terms {
            let Some(value) = self.stretches.values.get(stretch) else {
                let message = "a stretch of this 'delay' is not solved by the 'box' it is in";
                return Err(get_error(ErrorKind::Unsupported, span, message));
            };
            seconds += coefficient * value;
        }
        Ok(Delay::Waited(get_waited(span, seconds)?))
    }

    /// A `delay` with a stretch where no box has solved it: one that is left for compiling to
    /// solve, unless its stretches cancel.
    fn get_unsolved_delay(&mut self, span: Span, length: Linear) -> Result<Delay> {
        if length.terms.is_empty() {
            return Ok(Delay::Waited(get_waited(span, length.constant)?));
        }
        let unsupported = |message: &str| get_error(ErrorKind::Unsupported, span, message);
        if self.stretches.is_measuring {
            return Err(unsupported(
                "how long a 'delay' with a stretch outside a 'box' takes is not known apart \
                 from the program it is in",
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
        Ok(Delay::Stretched(DeferredOperation::StretchDelay {
            duration: length.constant,
            stretches,
        }))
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
            fill_in_stretches(duration, stretches, &solved)?;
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
                    None => Linear::new(self.variables.get_duration(duration)?),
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
            } => self.record_timed(statement)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Records how long a statement takes and what it is on, and converts it.
    fn record_timed(&mut self, statement: &Statement) -> Result<()> {
        let span = statement.span;
        let measured = self.measure_statements(span, std::slice::from_ref(statement));
        // Why it is not timed is kept: it matters only if the box has a stretch to solve.
        let (length, touched, fault) = match measured {
            Ok((length, touched)) => (length, touched, None),
            Err(error) => (0.0, Some(Vec::new()), Some(error)),
        };
        let (qubits, others) = split_held(touched);
        let is_on_nothing = qubits.as_ref().is_some_and(Vec::is_empty) && others.is_empty();
        if let Some(recorder) = &mut self.recorder
            && !(is_on_nothing && fault.is_none())
        {
            recorder.push(Recorded {
                span,
                qubits,
                others,
                length: Linear::new(length),
                fault,
            });
        }
        // What it declares and measures is there for what follows.
        let recorder = self.recorder.take();
        let result = self.add_prepared(statement);
        self.recorder = recorder;
        result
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

    /// How long statements take, and what they are on: converted apart, and compiled for
    /// the device.
    fn measure_statements(
        &mut self,
        span: Span,
        statements: &[Statement],
    ) -> Result<(f64, Option<Vec<String>>)> {
        self.work.spend(self.get_fork_work(), span)?;
        let mut fork = self.fork_to_measure();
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
        let end = self.get_compiled_length(span, &fork.schedule)?;
        Ok((end, touched))
    }

    /// The steps a copy takes, which are more as what is copied grows.
    fn get_fork_work(&self) -> u64 {
        let copied = self.stretches.names.len() + self.measured.len() + self.bit_values.len();
        16 + copied as u64
    }

    /// A copy in which statements are converted to know how long they take.
    // A converter is large and timed statements nest: `Box` keeps the copy on the heap, and
    // `inline(never)` keeps the room to make it off the caller's stack.
    #[inline(never)]
    fn fork_to_measure(&mut self) -> Box<Self> {
        let mut fork = Box::new(self.fork());
        fork.recorder = None;
        fork.stretches.is_filling = false;
        fork.stretches.is_measuring = true;
        fork.conditional_frames = None;
        fork.conditions.clear();
        fork.segment = None;
        fork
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

    /// How long a schedule takes once it is compiled, in seconds: for the device of the
    /// options, or for none, where that says it already.
    fn get_compiled_length(&self, span: Span, schedule: &Schedule) -> Result<f64> {
        let timed = match &self.options.device {
            Some(device) => compile_to_time(schedule, device).map_err(|error| {
                let mut placed = get_error(error.kind, span, &error.message);
                placed.detail = error.detail;
                placed
            })?,
            None => compile_to_time(schedule, &get_empty_device()).map_err(|error| {
                let message = format!(
                    "how long this takes is not known without the device configuration \
                     (compile the program, or set 'ConversionOptions::device'): {}",
                    error.message
                );
                get_error(ErrorKind::Unsupported, span, &message)
            })?,
        };
        let mut end = 0.0_f64;
        for timed in &timed.operations {
            end = end.max(timed.time + get_duration(&timed.operation));
        }
        Ok(get_rounded(end))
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

/// The qubits of what a statement is on, and the frames and bits it is on besides.
fn split_held(touched: Option<Vec<String>>) -> (Option<Vec<String>>, Vec<String>) {
    let Some(touched) = touched else {
        return (None, Vec::new());
    };
    // No qubit has a space in its name; bits and frames do.
    let (others, qubits): (Vec<_>, Vec<_>) =
        touched.into_iter().partition(|name| name.contains(' '));
    (Some(qubits), others)
}

/// Takes the stretches that are solved out of a delay outside a box, into its duration.
fn fill_in_stretches(
    duration: &mut f64,
    stretches: &mut BTreeMap<String, f64>,
    solved: &BTreeMap<String, f64>,
) -> Result<()> {
    for (name, factor) in stretches.iter() {
        let added = match solved.get(name) {
            Some(value) => factor * value,
            None => 0.0,
        };
        *duration += added;
    }
    stretches.retain(|name, _| !solved.contains_key(name));
    if !stretches.is_empty() {
        return Ok(());
    }
    if *duration * 1e9 < -TOLERANCE_NS {
        let message = format!(
            "a delay with a stretch comes to {} ns, and a duration cannot be negative",
            *duration * 1e9
        );
        return Err(Error::new(ErrorKind::InvalidInput, message));
    }
    *duration = get_rounded(duration.max(0.0));
    Ok(())
}

/// The error of a sum with a stretch in it that is not one of stretches times numbers.
fn get_not_linear(span: Span) -> Error {
    let message = "a stretch is added to, taken from, and multiplied and divided by known numbers";
    get_error(ErrorKind::Unsupported, span, message)
}

/// A device with nothing on it, to time what needs none.
fn get_empty_device() -> QuantumDevice {
    QuantumDevice {
        name: String::new(),
        elements: BTreeMap::new(),
        edges: BTreeMap::new(),
        cfg_sched_repetitions: None,
        keep_original_schedule: None,
        program_rules: None,
        hardware_config: None,
        scheduling_strategy: SchedulingStrategy::default(),
    }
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
