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

//! Converts `for`, `while`, `if` and `switch`: a loop is unrolled and a branch is taken while
//! the program is converted, so what they run over and depend on is known by then.

use crate::error::{ErrorKind, Result};
use crate::qasm::ast::{
    ClassicalType, CompoundStatement, Expression, ExpressionKind, Identifier, IndexElement,
    IndexItem, RangeDefinition, SetDeclaration, Span, Statement,
};

use super::sweeps::LOOPED;
use super::values::Value;
use super::{Converter, Place, get_error};
use crate::schedule::gate::GateOperation;
use crate::schedule::pulse::PulseOperation;
use crate::schedule::untimed::{LoopStrategy, Operation, Schedule};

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
        self.prepare_set(set)?;
        if self.has_ended {
            return Ok(());
        }
        let values = self.get_loop_values(span, set)?;
        // The list of them takes its time, also where the loop leaves off before its end.
        self.work.spend(values.len() as u64, span)?;
        // Where each pass is in the schedule, of a loop that the instrument may run.
        let mut passes = if self.can_loop(set) {
            Some(Vec::new())
        } else {
            None
        };
        for value in values {
            let start = self.schedule.operations.len();
            self.count_run(span)?;
            self.open_block();
            // An error leaves the block closed all the same.
            let goes_on = match self.declare_loop_variable(classical_type, identifier, value) {
                Ok(()) => self.run_body(block),
                Err(error) => Err(error),
            };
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

    /// Runs the body of a `while` for as long as its condition holds.
    pub(super) fn add_while(
        &mut self,
        span: Span,
        condition: &Expression,
        block: &[Statement],
    ) -> Result<()> {
        loop {
            self.prepare(condition)?;
            self.check_loop_condition_is_known(condition)?;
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
        if let Some(
            Operation::Gate(GateOperation::Measure {
                feedback_trigger_label,
                ..
            })
            | Operation::Pulse(PulseOperation::ThresholdedIqIntegration {
                feedback_trigger_label,
                ..
            }),
        ) = get_operation_at(&mut self.schedule, &path)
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
        for (values, _) in cases {
            for expression in values {
                self.prepare(expression)?;
            }
        }
        if self.has_ended {
            return Ok(());
        }
        if self.get_measured(target).is_some() {
            return self.add_conditional_switch(target, cases, default);
        }
        let chosen = self.get_chosen_case(target, cases)?;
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

    /// Does the subroutines that what a `for` runs over calls.
    fn prepare_set(&mut self, set: &SetDeclaration) -> Result<()> {
        match set {
            SetDeclaration::RangeDefinition(range) => self.prepare_range(range),
            SetDeclaration::DiscreteSet(set) => {
                for value in &set.values {
                    self.prepare(value)?;
                }
                Ok(())
            }
            SetDeclaration::Expression(expression) => self.prepare(expression),
        }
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

    /// Declares the variable of a `for` with its value of one pass.
    fn declare_loop_variable(
        &mut self,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        value: Value,
    ) -> Result<()> {
        self.check_is_new(identifier)?;
        self.variables
            .add_loop_value(classical_type, identifier, value)
    }

    /// Refuses a `while` on what is measured.
    fn check_loop_condition_is_known(&self, condition: &Expression) -> Result<()> {
        let Some((span, name)) = self.get_measured(condition) else {
            return Ok(());
        };
        let message = format!(
            "a 'while' on '{name}' is not converted: what is measured is not known before the \
             program is run, and a cluster does not loop on a result. Write each pass out, in \
             an 'if' on what the pass before it measured"
        );
        Err(get_error(ErrorKind::Unsupported, span, &message))
    }

    /// The case of a `switch` that has the value of its target, if one has.
    // `'a`: what is returned is borrowed from the cases rather than copied.
    fn get_chosen_case<'a>(
        &self,
        target: &Expression,
        cases: &'a [(Vec<Expression>, CompoundStatement)],
    ) -> Result<Option<&'a CompoundStatement>> {
        let value = self.variables.get_integer(target)?;
        let mut seen = Vec::new();
        let mut chosen = None;
        for (values, block) in cases {
            for expression in values {
                let case = self.variables.get_integer(expression)?;
                check_case_is_new(&seen, case, expression.span)?;
                seen.push(case);
                if case == value {
                    chosen = Some(block);
                }
            }
        }
        Ok(chosen)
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
            Some(step) => i128::from(self.get_loop_step(step)?),
            None => 1,
        };
        let count = ((end - start) / step + 1).max(0);
        if count > i128::from(MAX_RUNS) {
            let message = format!("a 'for' runs its body at most {MAX_RUNS} times, not {count}");
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        let mut values = Vec::new();
        for index in 0..count {
            // Each is between the start and the end, which are whole numbers of 64 bits.
            if let Ok(value) = i64::try_from(start + index * step) {
                values.push(Value::Integer(value));
            }
        }
        Ok(values)
    }

    /// The step of the range of a `for`, which is not 0.
    fn get_loop_step(&self, step: &Expression) -> Result<i64> {
        let value = self.variables.get_integer(step)?;
        if value == 0 {
            let message = "the step of a range is not 0";
            return Err(get_error(ErrorKind::InvalidInput, step.span, message));
        }
        Ok(value)
    }

    /// The first name in an expression that is a bit, with where it is.
    pub(super) fn get_measured<'a>(&self, expression: &'a Expression) -> Option<(Span, &'a str)> {
        // Bits that were given a value are known; what indexes them may not be.
        let is_known = match self.get_bits_operand(expression) {
            Some(operand) => matches!(self.get_known_bits(&operand), Ok(Some(_))),
            None => false,
        };
        match &expression.kind {
            ExpressionKind::Identifier { .. } if is_known => None,
            ExpressionKind::Identifier { name } => {
                let is_measured =
                    self.registers.has_bits(name) || self.variables.get_computed(name).is_some();
                is_measured.then_some((expression.span, name.as_str()))
            }
            ExpressionKind::UnaryExpression { expression, .. } => self.get_measured(expression),
            ExpressionKind::BinaryExpression { lhs, rhs, .. }
            | ExpressionKind::Concatenation { lhs, rhs } => {
                if let Some(found) = self.get_measured(lhs) {
                    return Some(found);
                }
                self.get_measured(rhs)
            }
            ExpressionKind::IndexExpression { collection, index } => {
                if self.variables.get_computed_element(expression).is_some()
                    && let ExpressionKind::Identifier { name } = &collection.kind
                {
                    return Some((expression.span, name.as_str()));
                }
                if !is_known && let Some(found) = self.get_measured(collection) {
                    return Some(found);
                }
                self.get_measured_in_index(index)
            }
            ExpressionKind::Cast { argument, .. } => self.get_measured(argument),
            ExpressionKind::FunctionCall { arguments, .. } => self.get_first_measured(arguments),
            _ => None,
        }
    }

    /// The first name that is a bit in what indexes, with where it is.
    fn get_measured_in_index<'a>(&self, index: &'a IndexElement) -> Option<(Span, &'a str)> {
        match index {
            IndexElement::DiscreteSet(set) => self.get_first_measured(&set.values),
            IndexElement::Items(items) => {
                for item in items {
                    if let IndexItem::Expression(value) = item
                        && let Some(found) = self.get_measured(value)
                    {
                        return Some(found);
                    }
                }
                None
            }
        }
    }

    /// The first name that is a bit in the first expression that has one, with where it is.
    fn get_first_measured<'a>(&self, expressions: &'a [Expression]) -> Option<(Span, &'a str)> {
        for expression in expressions {
            if let Some(found) = self.get_measured(expression) {
                return Some(found);
            }
        }
        None
    }
}

/// Refuses a case that a `switch` has already among those `seen`.
pub(super) fn check_case_is_new(seen: &[i64], case: i64, span: Span) -> Result<()> {
    if !seen.contains(&case) {
        return Ok(());
    }
    let message = format!("the case {case} is in the 'switch' twice");
    Err(get_error(ErrorKind::InvalidInput, span, &message))
}

/// The operation at the first place of a path, which the others lead to from `schedule`.
// `'a`: what is returned is a part of `schedule`, borrowed so that it can be changed.
fn get_operation_at<'a>(schedule: &'a mut Schedule, path: &[Place]) -> Option<&'a mut Operation> {
    let (place, parents) = path.split_first()?;
    let mut schedule = schedule;
    for step in parents.iter().rev() {
        let inner = schedule.operations.get_mut(step.position)?;
        let Operation::Schedule(inner) = &mut inner.operation else {
            return None;
        };
        schedule = &mut **inner;
    }
    let schedulable = schedule.operations.get_mut(place.position)?;
    match (&mut schedulable.operation, place.inner) {
        (Operation::Schedule(together), Some(inner)) => {
            let schedulable = together.operations.get_mut(inner)?;
            Some(&mut schedulable.operation)
        }
        (operation, _) => Some(operation),
    }
}
