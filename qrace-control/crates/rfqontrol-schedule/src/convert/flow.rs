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
    BinaryOperator, ClassicalType, CompoundStatement, Expression, ExpressionKind, Identifier,
    IndexElement, IndexItem, IndexedIdentifier, Operand, RangeDefinition, SetDeclaration, Span,
    Statement, UnaryOperator,
};

use super::tracks::{self, Tracks};
use super::values::Value;
use super::{Converter, Place, get_error};
use crate::gate::GateOperation;
use crate::pulse::TRIGGER_DELAY;
use crate::schedule::{ConditionalOperation, Operation, Schedule};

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
        for value in values {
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
                break;
            }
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
            self.check_is_known(condition, "a 'while' on")?;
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

    /// Does the statements of an `if` on a measured bit as a `ConditionalOperation`: the
    /// cluster plays them only if the bit came to 1.
    ///
    /// The result is sent under the name of the qubit that was measured, and what is played on
    /// it starts [`TRIGGER_DELAY`] after everything it waits for, the measurement among it.
    fn add_conditional(
        &mut self,
        condition: &Expression,
        if_block: &[Statement],
        else_block: &[Statement],
    ) -> Result<()> {
        let span = condition.span;
        let unsupported = |message: &str| get_error(ErrorKind::Unsupported, span, message);
        let bit = self.get_tested_bit(condition)?;
        if !else_block.is_empty() {
            let message = "the 'else' of an 'if' on what is measured is not converted yet";
            return Err(unsupported(message));
        }
        self.check_is_unconditional(span, "an 'if' on what is measured")?;
        let Some(measured) = self.measured.get(&bit).cloned() else {
            let message = format!(
                "an 'if' on '{bit}', which was given no value and nothing was measured into"
            );
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        };
        let qubit = &measured.qubit;
        let Some(place) = measured.place else {
            let message =
                format!("an 'if' on '{bit}', which a 'defcal' measured into, is not converted yet");
            return Err(unsupported(&message));
        };
        if place.schedule_id != self.schedule_id {
            let message = format!(
                "an 'if' on '{bit}', which was measured in a box or in a gate with a duration \
                 that the 'if' is not in, is not converted yet"
            );
            return Err(unsupported(&message));
        }
        if self.last_measurements.get(qubit) != Some(&measured.number) {
            let message = format!(
                "an 'if' on '{bit}', which '{qubit}' was measured into, after '{qubit}' was \
                 measured again is not converted yet: the cluster plays on the last result of \
                 a qubit"
            );
            return Err(unsupported(&message));
        }

        let name = format!(
            "if at line {}, column {}",
            span.start_line,
            span.start_column + 1
        );
        let inner = Schedule::new(&name, 1);
        let outer = std::mem::replace(&mut self.schedule, inner);
        let outer_tracks = std::mem::take(&mut self.tracks);
        let outer_id = self.enter_schedule();
        self.conditional_frames = Some(self.frames.len());
        let result = self.add_block(if_block);
        self.conditional_frames = None;
        self.schedule_id = outer_id;
        let mut inner = std::mem::replace(&mut self.schedule, outer);
        let tracks: Tracks = std::mem::replace(&mut self.tracks, outer_tracks);
        result?;
        if self.has_ended || self.jump.is_some() {
            let message = "an 'end', a 'break', a 'continue' or a 'return' that leaves an 'if' \
                           on what is measured is not converted yet: whether it is done is not \
                           known before the program is run";
            return Err(unsupported(message));
        }
        self.schedule.clocks.append(&mut inner.clocks);
        if inner.operations.is_empty() {
            return Ok(());
        }

        self.set_feedback_trigger_label(place, qubit);
        let mut busy = tracks.get_touched();
        if let Some(busy) = &mut busy {
            busy.push(tracks::get_bit_name(&bit));
        }
        let conditional = ConditionalOperation::new(inner, qubit);
        self.tracks
            .add(&mut self.schedule, busy.as_deref(), conditional);
        if let Some(added) = self.schedule.operations.last_mut() {
            added.rel_time = TRIGGER_DELAY;
            for constraint in &mut added.timing_constraints {
                constraint.rel_time = TRIGGER_DELAY;
            }
        }
        Ok(())
    }

    /// The label of the bit that the condition of an `if` is on, when the condition is that
    /// one measured bit is 1.
    fn get_tested_bit(&self, condition: &Expression) -> Result<String> {
        let span = condition.span;
        let unsupported = |message: &str| get_error(ErrorKind::Unsupported, span, message);
        // What is tested, the value it is tested against, and whether it is to differ from it.
        let (tested, value, differs) = match &condition.kind {
            ExpressionKind::BinaryExpression { op, lhs, rhs }
                if matches!(op, BinaryOperator::Equal | BinaryOperator::NotEqual) =>
            {
                let (tested, value) = match self.get_measured(lhs) {
                    Some(_) => (lhs, rhs),
                    None => (rhs, lhs),
                };
                if self.get_measured(value).is_some() {
                    let message = "an 'if' on two measured bits is not converted yet";
                    return Err(unsupported(message));
                }
                (&**tested, Some(&**value), *op == BinaryOperator::NotEqual)
            }
            ExpressionKind::UnaryExpression {
                op: UnaryOperator::Not,
                expression,
            } => (&**expression, None, true),
            _ => (condition, None, false),
        };
        let operand = match &tested.kind {
            ExpressionKind::Identifier { name } => Some(Operand::Identifier(Identifier {
                span: tested.span,
                name: name.clone(),
            })),
            ExpressionKind::IndexExpression { collection, index } => match &collection.kind {
                ExpressionKind::Identifier { name } => {
                    Some(Operand::IndexedIdentifier(IndexedIdentifier {
                        span: tested.span,
                        name: Identifier {
                            span: collection.span,
                            name: name.clone(),
                        },
                        indices: vec![index.clone()],
                    }))
                }
                _ => None,
            },
            _ => None,
        };
        let Some(operand) = operand else {
            let message = "an 'if' on what is measured is converted when it is on one bit, as \
                           'if (c[0])' and 'if (c[0] == 1)' are: any other is not converted yet";
            return Err(unsupported(message));
        };
        let mut bits = self.registers.get_bits(&operand, &self.variables)?;
        if bits.len() != 1 {
            let message = format!(
                "an 'if' on {} bits is not converted yet: it is on one bit, as 'if (c[0])' is",
                bits.len()
            );
            return Err(unsupported(&message));
        }
        let number = match value.map(|value| &value.kind) {
            None => 1,
            Some(ExpressionKind::BooleanLiteral { value }) => i64::from(*value),
            Some(_) => match self.variables.get_value(value.unwrap_or(condition))? {
                Value::Bit(flag) => i64::from(flag),
                _ => self.variables.get_integer(value.unwrap_or(condition))?,
            },
        };
        if !(0..=1).contains(&number) {
            let message = format!("a bit is 0 or 1, and never {number}");
            let span = value.map_or(span, |value| value.span);
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        let is_one = (number == 1) != differs;
        if !is_one {
            let message = "an 'if' on a bit that is 0 is not converted yet: it is on a bit \
                           that is 1, as 'if (c[0])' is";
            return Err(unsupported(message));
        }
        Ok(bits.remove(0))
    }

    /// Makes the `Measure` at a place send its result under a label.
    fn set_feedback_trigger_label(&mut self, place: Place, label: &str) {
        let Some(schedulable) = self.schedule.operations.get_mut(place.position) else {
            return;
        };
        let operation = match (&mut schedulable.operation, place.inner) {
            (Operation::Schedule(together), Some(inner)) => together
                .operations
                .get_mut(inner)
                .map(|schedulable| &mut schedulable.operation),
            (operation, _) => Some(operation),
        };
        if let Some(Operation::Gate(GateOperation::Measure {
            feedback_trigger_label,
            ..
        })) = operation
        {
            *feedback_trigger_label = Some(label.to_owned());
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
        self.check_is_known(target, "a 'switch' on")?;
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
        let result = self.add_statements(block);
        self.close_block();
        result
    }

    /// Runs the body of a loop once, and says whether the loop goes on.
    fn run_body(&mut self, block: &[Statement]) -> Result<bool> {
        let result = self.add_statements(block);
        let jump = self.jump;
        if jump != Some(Jump::Return) {
            self.jump = None;
        }
        result?;
        Ok(!self.has_ended && !matches!(jump, Some(Jump::Break | Jump::Return)))
    }

    /// Counts one more run of the body of a loop or of a subroutine.
    pub(super) fn count_run(&mut self, span: Span) -> Result<()> {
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
    fn get_measured<'a>(&self, expression: &'a Expression) -> Option<(Span, &'a str)> {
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
            ExpressionKind::Identifier { name } => self
                .registers
                .has_bits(name)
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
