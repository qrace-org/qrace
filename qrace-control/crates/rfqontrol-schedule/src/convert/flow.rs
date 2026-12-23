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

//! Converts `for`, `while`, `if` and `switch`: a loop is unrolled and a branch is taken while
//! the program is converted, so what they run over and depend on is known by then.

use rfqontrol_error::{ErrorKind, Result};
use rfqontrol_qasm::ast::{
    ClassicalType, CompoundStatement, Expression, ExpressionKind, Identifier, IndexElement,
    IndexItem, RangeDefinition, SetDeclaration, Span, Statement,
};

use super::sweeps::LOOPED;
use super::values::Value;
use super::{Converter, Place, get_error};
use crate::gate::GateOperation;
use crate::pulse::PulseOperation;
use crate::schedule::{LoopStrategy, Operation};

/// The most times the bodies of the loops of a program are run, all loops together.
const MAX_RUNS: u64 = 1_000_000;

/// How a statement leaves the body of the loop it is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Jump {
    Break,
    Continue,
    /// Out of the subroutine, through every loop of it.
    Return,
}

impl Converter<'_> {
    /// Runs the body of a `for` once for each value, with the loop variable as a constant.
    pub(super) fn add_loop(
        &mut self,
        span: Span,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        set: &SetDeclaration,
        block: &[Statement],
    ) -> Result<()> {
        match set {
            SetDeclaration::RangeDefinition(range) => self.prepare_range(range)?,
            SetDeclaration::DiscreteSet(set) => {
                for value in &set.values {
                    self.prepare(value)?;
                }
            }
            SetDeclaration::Expression(expression) => self.prepare(expression)?,
        }
        if self.has_ended {
            return Ok(());
        }
        let values = self.get_loop_values(span, set)?;
        // The list of them takes its time, also where the loop leaves off before its end.
        self.work.spend(values.len() as u64, span)?;
        // Where each pass is in the schedule, of a loop that the instrument may run.
        let mut passes = self.can_loop(set).then(Vec::new);
        for value in values {
            let start = self.schedule.operations.len();
            self.count_run(span)?;
            self.open_block();
            let variable = self.check_is_new(identifier);
            let variable = variable.and_then(|()| {
                self.variables
                    .add_loop_value(classical_type, identifier, value)
            });
            let goes_on = variable.and_then(|()| self.run_body(block));
            self.close_block();
            if !goes_on? {
                passes = None;
                break;
            }
            if let Some(passes) = &mut passes {
                passes.push(start..self.schedule.operations.len());
            }
        }
        if let Some(passes) = passes
            && !self.has_ended
        {
            self.make_loop(&passes);
        }
        Ok(())
    }

    /// Whether the passes of a `for` over a set, where the statements are converted, may be
    /// a loop that the instrument runs: one over a range, outside everything that is a
    /// schedule of its own or keeps the times of its operations.
    fn can_loop(&self, set: &SetDeclaration) -> bool {
        matches!(set, SetDeclaration::RangeDefinition(_))
            && self.options.loop_strategy != Some(LoopStrategy::Unrolled)
            && self.conditional_frames.is_none()
            && self.timed_depth == 0
            && self.pulses.bodies.is_empty()
            && !self.tracks.is_in_unit()
    }

    /// Runs the body of a `while` for as long as its condition holds.
    pub(super) fn add_while(
        &mut self,
        span: Span,
        condition: &Expression,
        block: &[Statement],
    ) -> Result<()> {
        loop {
            self.prepare(condition)?;
            if let Some((span, name)) = self.get_measured(condition) {
                let message = format!(
                    "a 'while' on '{name}' is not converted: what is measured is not known \
                     before the program is run, and a cluster does not loop on a result. Write \
                     each pass out, in an 'if' on what the pass before it measured"
                );
                return Err(get_error(ErrorKind::Unsupported, span, &message));
            }
            if self.has_ended || !self.variables.get_condition(condition)? {
                return Ok(());
            }
            self.count_run(span)?;
            self.open_block();
            let goes_on = self.run_body(block);
            self.close_block();
            if !goes_on? {
                return Ok(());
            }
        }
    }

    /// Does the statements of the side of an `if` that its condition picks.
    pub(super) fn add_branch(
        &mut self,
        condition: &Expression,
        if_block: &[Statement],
        else_block: &[Statement],
    ) -> Result<()> {
        self.prepare(condition)?;
        if self.has_ended {
            return Ok(());
        }
        if self.get_measured(condition).is_some() {
            return self.add_conditional(condition, if_block, else_block);
        }
        let block = if self.variables.get_condition(condition)? {
            if_block
        } else {
            else_block
        };
        self.add_block(block)
    }

    /// The way to a place from the schedule that is added to: the place, then where the
    /// schedule it is in is in the one around it, and so on out. None if the place is not in
    /// the schedule that is added to, or in one that was added inside it.
    pub(super) fn get_path(&self, place: Place) -> Option<Vec<Place>> {
        let mut path = vec![place];
        let mut schedule_id = place.schedule_id;
        while schedule_id != self.schedule_id {
            let parent = *self.parents.get(&schedule_id)?;
            path.push(parent);
            schedule_id = parent.schedule_id;
        }
        Some(path)
    }

    /// Makes the `Measure` at a place send its result under a label. One in a box that what
    /// is added to is not in is left for [`Converter::set_late_labels`].
    pub(super) fn set_feedback_trigger_label(&mut self, place: Place, label: &str) {
        // A measurement in a loop cannot be played on outside it: the loop is written out.
        if place.schedule_id == LOOPED {
            self.has_to_write_out.set(true);
            return;
        }
        let Some(path) = self.get_path(place) else {
            self.late_labels.push((place, label.to_owned()));
            return;
        };
        let mut schedule = &mut self.schedule;
        for step in path.iter().skip(1).rev() {
            let inner = schedule.operations.get_mut(step.position);
            let Some(Operation::Schedule(inner)) = inner.map(|inner| &mut inner.operation) else {
                return;
            };
            schedule = &mut **inner;
        }
        let Some(schedulable) = schedule.operations.get_mut(place.position) else {
            return;
        };
        let operation = match (&mut schedulable.operation, place.inner) {
            (Operation::Schedule(together), Some(inner)) => together
                .operations
                .get_mut(inner)
                .map(|schedulable| &mut schedulable.operation),
            (operation, _) => Some(operation),
        };
        if let Some(
            Operation::Gate(GateOperation::Measure {
                feedback_trigger_label,
                ..
            })
            | Operation::Pulse(PulseOperation::ThresholdedIqIntegration {
                feedback_trigger_label,
                ..
            }),
        ) = operation
        {
            *feedback_trigger_label = Some(label.to_owned());
        }
    }

    /// Sends the results that are played on from outside the box they are measured in: once
    /// the program's schedule is added to again, every box is in it.
    pub(super) fn set_late_labels(&mut self) {
        for (place, label) in std::mem::take(&mut self.late_labels) {
            self.set_feedback_trigger_label(place, &label);
        }
    }

    /// Begins a schedule inside the one that is added to, and gives the number of that one,
    /// to go back to it with.
    pub(super) fn enter_schedule(&mut self) -> u64 {
        self.schedules += 1;
        std::mem::replace(&mut self.schedule_id, self.schedules)
    }

    /// Refuses `what` among the statements of an `if` on what is measured: it would be done
    /// whatever was measured.
    pub(super) fn check_is_unconditional(&self, span: Span, what: &str) -> Result<()> {
        if self.conditional_frames.is_none() {
            return Ok(());
        }
        let message = format!("{what} in an 'if' on what is measured is not converted yet");
        Err(get_error(ErrorKind::Unsupported, span, &message))
    }

    /// Does the statements of the case of a `switch` that has the value of its target, or
    /// those of its default.
    pub(super) fn add_switch(
        &mut self,
        target: &Expression,
        cases: &[(Vec<Expression>, CompoundStatement)],
        default: Option<&CompoundStatement>,
    ) -> Result<()> {
        self.prepare(target)?;
        let values = cases.iter().flat_map(|(values, _)| values);
        for expression in values {
            self.prepare(expression)?;
        }
        if self.has_ended {
            return Ok(());
        }
        if self.get_measured(target).is_some() {
            return self.add_conditional_switch(target, cases, default);
        }
        let value = self.variables.get_integer(target)?;
        let mut seen = Vec::new();
        let mut chosen = None;
        for (values, block) in cases {
            for expression in values {
                let case = self.variables.get_integer(expression)?;
                if seen.contains(&case) {
                    let message = format!("the case {case} is in the 'switch' twice");
                    return Err(get_error(
                        ErrorKind::InvalidInput,
                        expression.span,
                        &message,
                    ));
                }
                seen.push(case);
                if case == value {
                    chosen = Some(block);
                }
            }
        }
        match chosen.or(default) {
            Some(block) => self.add_block(&block.statements),
            None => Ok(()),
        }
    }

    /// `break` or `continue`: nothing more of the body of the loop is done. The parser
    /// refuses either outside a loop.
    pub(super) fn add_jump(&mut self, jump: Jump) {
        self.jump = Some(jump);
    }

    /// Refuses an expression that names a bit: `what` is what it is in, as in "an 'if' on".
    pub(super) fn check_is_known(&self, expression: &Expression, what: &str) -> Result<()> {
        let Some((span, name)) = self.get_measured(expression) else {
            return Ok(());
        };
        let message = format!(
            "{what} '{name}' is not converted yet: what is measured is not known before the \
             program is run"
        );
        Err(get_error(ErrorKind::Unsupported, span, &message))
    }

    /// Does the statements of a block, which has constants, variables and aliases of its own.
    pub(super) fn add_block(&mut self, block: &[Statement]) -> Result<()> {
        self.open_block();
        let result = self.add_body(block);
        self.close_block();
        result
    }

    /// Runs the body of a loop once, and says whether the loop goes on.
    fn run_body(&mut self, block: &[Statement]) -> Result<bool> {
        let result = self.add_body(block);
        let jump = self.jump;
        if jump != Some(Jump::Return) {
            self.jump = None;
        }
        result?;
        Ok(!self.has_ended && !matches!(jump, Some(Jump::Break | Jump::Return)))
    }

    /// Counts one more run of the body of a loop or of a subroutine.
    pub(super) fn count_run(&mut self, span: Span) -> Result<()> {
        self.work.spend(1, span)?;
        self.runs += 1;
        if self.runs > MAX_RUNS {
            let message = format!(
                "the bodies of the loops and subroutines of the program are run more than \
                 {MAX_RUNS} times"
            );
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        Ok(())
    }

    /// The values a loop variable takes, in order.
    fn get_loop_values(&self, span: Span, set: &SetDeclaration) -> Result<Vec<Value>> {
        match set {
            SetDeclaration::RangeDefinition(range) => self.get_range_values(span, range),
            SetDeclaration::DiscreteSet(set) => {
                let values = set.values.iter();
                values
                    .map(|value| self.variables.get_value(value))
                    .collect()
            }
            SetDeclaration::Expression(expression) => {
                self.check_is_known(expression, "a 'for' over")?;
                self.variables.get_array_values(expression)
            }
        }
    }

    /// The whole numbers of `[start:end]` or `[start:step:end]`, the end among them.
    fn get_range_values(&self, span: Span, range: &RangeDefinition) -> Result<Vec<Value>> {
        let (Some(start), Some(end)) = (&range.start, &range.end) else {
            let message = "the range of a 'for' has a start and an end";
            return Err(get_error(ErrorKind::InvalidInput, range.span, message));
        };
        let start = i128::from(self.variables.get_integer(start)?);
        let end = i128::from(self.variables.get_integer(end)?);
        let step = match &range.step {
            Some(step) => i128::from(self.variables.get_integer(step)?),
            None => 1,
        };
        if step == 0 {
            let span = range.step.as_ref().map_or(range.span, |step| step.span);
            let message = "the step of a range is not 0";
            return Err(get_error(ErrorKind::InvalidInput, span, message));
        }
        let count = ((end - start) / step + 1).max(0);
        if count > i128::from(MAX_RUNS) {
            let message = format!("a 'for' runs its body at most {MAX_RUNS} times, not {count}");
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        let values = (0..count).map(|index| start + index * step);
        // Each is between the start and the end, which are whole numbers of 64 bits.
        Ok(values
            .filter_map(|value| i64::try_from(value).ok())
            .map(Value::Integer)
            .collect())
    }

    /// The first name in an expression that is a bit, with where it is.
    pub(super) fn get_measured<'a>(&self, expression: &'a Expression) -> Option<(Span, &'a str)> {
        let both = |lhs: &'a Expression, rhs: &'a Expression| {
            self.get_measured(lhs).or_else(|| self.get_measured(rhs))
        };
        // Bits that were given a value are known; what indexes them may not be.
        let is_known = self.get_bits_operand(expression).is_some_and(|operand| {
            let known = self.get_known_bits(&operand);
            known.is_ok_and(|known| known.is_some())
        });
        match &expression.kind {
            ExpressionKind::Identifier { .. } if is_known => None,
            ExpressionKind::Identifier { name } => (self.registers.has_bits(name)
                || self.variables.get_computed(name).is_some())
            .then_some((expression.span, name.as_str())),
            ExpressionKind::UnaryExpression { expression, .. } => self.get_measured(expression),
            ExpressionKind::BinaryExpression { lhs, rhs, .. }
            | ExpressionKind::Concatenation { lhs, rhs } => both(lhs, rhs),
            ExpressionKind::IndexExpression { collection, index } => {
                let in_index = || match index {
                    IndexElement::DiscreteSet(set) => {
                        set.values.iter().find_map(|value| self.get_measured(value))
                    }
                    IndexElement::Items(items) => items.iter().find_map(|item| match item {
                        IndexItem::Expression(value) => self.get_measured(value),
                        IndexItem::RangeDefinition(_) => None,
                    }),
                };
                if self.variables.get_computed_element(expression).is_some()
                    && let ExpressionKind::Identifier { name } = &collection.kind
                {
                    return Some((expression.span, name.as_str()));
                }
                match is_known {
                    true => in_index(),
                    false => self.get_measured(collection).or_else(in_index),
                }
            }
            ExpressionKind::Cast { argument, .. } => self.get_measured(argument),
            ExpressionKind::FunctionCall { arguments, .. } => arguments
                .iter()
                .find_map(|argument| self.get_measured(argument)),
            _ => None,
        }
    }
}
