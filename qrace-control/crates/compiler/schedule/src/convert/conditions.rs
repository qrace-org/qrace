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

//! An `if` and a `switch` on what is measured, which a cluster plays: what is measured is not
//! known while the program is converted.
//!
//! A cluster plays on one thing at a time of the results it has: that any of them came to 1,
//! that none did, that all did, that not all did, or that two of them differ or are the same.
//! A condition that is none of these is not played.

use qrace_control_error::{Detail, ErrorKind, Result};
use qrace_control_qasm::ast::{
    BinaryOperator, ClassicalTypeKind, CompoundStatement, Expression, ExpressionKind, Span,
    Statement, UnaryOperator,
};

use super::flow::check_case_is_new;
use super::sweeps::LOOPED;
use super::tracks::{self, Tracks};
use super::values::{self, Value};
use super::{Converter, get_error};
use crate::pulse::{TRIGGER_DELAY, TriggerOperator};
use crate::schedule::{ConditionalOperation, Schedule};

/// What a condition comes to.
#[derive(Debug, Clone, PartialEq)]
enum Condition {
    /// It holds or it does not, whatever is measured.
    Known(bool),
    Played(Played),
}

/// What a bit of a condition holds: what is measured under a label, or a value it was given.
#[derive(Clone, PartialEq)]
enum Held {
    Measured(String),
    Known(bool),
}

/// A condition that a cluster plays on: an operator on the bits of those labels, each of them
/// once.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Played {
    operator: TriggerOperator,
    bits: Vec<String>,
}

/// The schedule that the statements of an `if` on what is measured are added to, with what
/// to go back to when it is closed.
#[derive(Clone)]
pub(super) struct Segment {
    outer: Schedule,
    outer_tracks: Tracks,
    outer_id: u64,
    /// The number of the schedule that is added to.
    id: u64,
}

/// The cases of a `switch`, each as what it is played on and the statements it has.
// `'a`: the statements are borrowed from the program rather than copied.
type PlayedCases<'a> = Vec<(Condition, &'a [Statement])>;

impl Played {
    /// What plays on `bits`, each of them once, written the one way there is to.
    fn new(operator: TriggerOperator, mut bits: Vec<String>) -> Self {
        bits.sort_unstable();
        bits.dedup();
        // On one bit, any and all are the same, and so are none and not all.
        let operator = match (operator, bits.len()) {
            (TriggerOperator::And, 1) => TriggerOperator::Or,
            (TriggerOperator::Nand, 1) => TriggerOperator::Nor,
            (operator, _) => operator,
        };
        Self { operator, bits }
    }

    /// What plays when this one does not.
    fn get_negated(&self) -> Self {
        Self::new(self.operator.get_complement(), self.bits.clone())
    }

    /// Whether it holds when `ones` of its bits are 1. Every operator is of how many are,
    /// whichever they are.
    fn holds(&self, ones: usize) -> bool {
        is_held(self.operator, ones, self.bits.len())
    }
}

impl Condition {
    /// The condition that holds when this one does not.
    fn get_negated(&self) -> Self {
        match self {
            Self::Known(flag) => Self::Known(!flag),
            Self::Played(played) => Self::Played(played.get_negated()),
        }
    }

    /// Both this and the other; none if a cluster does not play on that.
    fn get_both(&self, other: &Self) -> Option<Self> {
        match (self, other) {
            (Self::Known(false), _) | (_, Self::Known(false)) => Some(Self::Known(false)),
            (Self::Known(true), other) | (other, Self::Known(true)) => Some(other.clone()),
            (Self::Played(first), Self::Played(second)) => combine(first, second),
        }
    }

    /// This or the other, or both.
    fn get_either(&self, other: &Self) -> Option<Self> {
        let both = self.get_negated().get_both(&other.get_negated())?;
        Some(both.get_negated())
    }
}

impl Converter<'_> {
    /// Does the statements of an `if` on what is measured as `ConditionalOperation`s: the
    /// cluster plays those of the side that the condition picks.
    ///
    /// A result is sent under the name of the qubit that was measured, and what is played on
    /// it starts [`TRIGGER_DELAY`] after everything it waits for, the measurement among it.
    /// The statements after `else` are played after those before it would have been.
    pub(super) fn add_conditional(
        &mut self,
        condition: &Expression,
        if_block: &[Statement],
        else_block: &[Statement],
    ) -> Result<()> {
        let span = condition.span;
        match self.get_played(condition)? {
            Condition::Known(true) => self.add_block(if_block),
            Condition::Known(false) => self.add_block(else_block),
            Condition::Played(played) => {
                self.add_played(span, &played, if_block)?;
                if else_block.is_empty() {
                    return Ok(());
                }
                self.add_played(span, &played.get_negated(), else_block)
            }
        }
    }

    /// Does the statements of each case of a `switch` on what is measured as an `if` on the
    /// target being a value of the case, and those of its default as one on its being none.
    pub(super) fn add_conditional_switch(
        &mut self,
        target: &Expression,
        cases: &[(Vec<Expression>, CompoundStatement)],
        default: Option<&CompoundStatement>,
    ) -> Result<()> {
        let span = target.span;
        let (mut played, any) = self.get_played_cases(target, cases, default.is_some())?;
        if let Some(default) = default {
            played.push((any.get_negated(), &default.statements));
        }
        for (condition, block) in played {
            match condition {
                Condition::Known(true) => self.add_block(block)?,
                Condition::Known(false) => {}
                Condition::Played(played) => self.add_played(span, &played, block)?,
            }
        }
        Ok(())
    }

    /// What each case is played on, and whether the target is a value of any case, which is
    /// worked out only if the `switch` `has_default`.
    fn get_played_cases<'a>(
        &self,
        target: &Expression,
        cases: &'a [(Vec<Expression>, CompoundStatement)],
        has_default: bool,
    ) -> Result<(PlayedCases<'a>, Condition)> {
        let mut seen = Vec::new();
        let mut any = Condition::Known(false);
        let mut played: PlayedCases<'a> = Vec::new();
        for (values, block) in cases {
            let condition = self.get_case_condition(target, values, &mut seen)?;
            if has_default {
                any = any
                    .get_either(&condition)
                    .ok_or_else(|| get_unplayed(target.span))?;
            }
            played.push((condition, &block.statements));
        }
        Ok((played, any))
    }

    /// What one case is played on: the target being one of its values. The values are added
    /// to those `seen` in the cases before.
    fn get_case_condition(
        &self,
        target: &Expression,
        values: &[Expression],
        seen: &mut Vec<i64>,
    ) -> Result<Condition> {
        let mut condition = Condition::Known(false);
        for expression in values {
            self.check_is_known(expression, "a case that is")?;
            let case = self.variables.get_integer(expression)?;
            check_case_is_new(seen, case, expression.span)?;
            seen.push(case);
            let is_case = self.get_compared(target.span, target, Value::Integer(case))?;
            condition = condition
                .get_either(&is_case)
                .ok_or_else(|| get_unplayed(expression.span))?;
        }
        Ok(condition)
    }

    /// Does statements that a cluster plays on a condition, in an `if` on what is measured
    /// or outside one.
    fn add_played(&mut self, span: Span, played: &Played, block: &[Statement]) -> Result<()> {
        let combined = match self.get_with_outer(span, played)? {
            Condition::Played(combined) => combined,
            // In an `if` that is played when this one never is.
            Condition::Known(false) => return Ok(()),
            Condition::Known(true) => return self.add_block(block),
        };
        self.check_is_not_in_timed_box(span)?;
        // What the `if` around this one has so far is played before it.
        self.close_segment();
        self.check_is_played(span, &combined)?;
        self.begin_condition(span, combined);
        self.add_block(block)?;
        self.end_condition(span);
        self.check_is_not_left(span)
    }

    /// What a condition comes to together with that of the `if` it is in, if it is in one.
    fn get_with_outer(&self, span: Span, played: &Played) -> Result<Condition> {
        let condition = Condition::Played(played.clone());
        let Some(outer) = self.conditions.last().cloned() else {
            return Ok(condition);
        };
        if let Some(combined) = Condition::Played(outer).get_both(&condition) {
            return Ok(combined);
        }
        let message = "an 'if' on what is measured in another is converted when a cluster \
                       plays on both conditions as on one: this one, with the one it is in, is \
                       none that it plays on";
        Err(get_error(ErrorKind::Unsupported, span, message))
    }

    /// Refuses an `if` on what is measured that is in a schedule of its own, such as a box
    /// with a duration, inside another such `if`.
    fn check_is_not_in_timed_box(&self, span: Span) -> Result<()> {
        if let Some(segment) = &self.segment
            && segment.id != self.schedule_id
        {
            let message = "an 'if' on what is measured in a box with a duration, or in a gate \
                           with one, that is in another 'if' on what is measured is not \
                           converted yet";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        }
        Ok(())
    }

    /// Makes what is added from here on be played on `combined`.
    fn begin_condition(&mut self, span: Span, combined: Played) {
        if self.conditions.is_empty() {
            self.conditional_frames = Some(self.frames.len());
        }
        self.conditions.push(combined);
        self.open_segment(span);
    }

    /// Ends the innermost `if` on what is measured, and goes on with the one around it.
    fn end_condition(&mut self, span: Span) {
        self.close_segment();
        self.conditions.pop();
        if self.conditions.is_empty() {
            self.conditional_frames = None;
        } else {
            self.open_segment(span);
        }
    }

    /// Refuses statements of an `if` on what is measured that left it.
    fn check_is_not_left(&self, span: Span) -> Result<()> {
        if self.has_ended || self.jump.is_some() {
            let message = "an 'end', a 'break', a 'continue' or a 'return' that leaves an 'if' \
                           on what is measured is not converted yet: whether it is done is not \
                           known before the program is run";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        }
        Ok(())
    }

    /// Begins a schedule for what the innermost `if` on what is measured plays next.
    fn open_segment(&mut self, span: Span) {
        let name = format!(
            "if at line {}, column {}",
            span.start_line,
            span.start_column + 1
        );
        let outer = std::mem::replace(&mut self.schedule, Schedule::new(&name, 1));
        let outer_tracks = std::mem::take(&mut self.tracks);
        // What a calibration does in it is of the calibration too.
        if outer_tracks.is_in_unit() {
            self.tracks.open_unit(0);
        }
        let outer_id = self.enter_schedule();
        self.segment = Some(Segment {
            outer,
            outer_tracks,
            outer_id,
            id: self.schedule_id,
        });
    }

    /// Ends the schedule that an `if` on what is measured is adding to, if any, and adds it
    /// as a `ConditionalOperation` on what the innermost `if` plays on.
    fn close_segment(&mut self) {
        let Some(segment) = self.segment.take() else {
            return;
        };
        self.schedule_id = segment.outer_id;
        let mut inner = std::mem::replace(&mut self.schedule, segment.outer);
        let tracks = std::mem::replace(&mut self.tracks, segment.outer_tracks);
        self.schedule.clocks.append(&mut inner.clocks);
        let Some(played) = self.conditions.last().cloned() else {
            return;
        };
        if inner.operations.is_empty() {
            return;
        }
        self.add_conditional_operation(inner, &tracks, &played);
    }

    /// Adds a schedule to be played on a condition; `tracks` are of that schedule.
    fn add_conditional_operation(&mut self, inner: Schedule, tracks: &Tracks, played: &Played) {
        let labels = self.send_results(&played.bits);
        let waited_for = self.get_waited_for(tracks, &played.bits);
        let conditional = ConditionalOperation::on(inner, &labels, played.operator);
        self.tracks
            .add(&mut self.schedule, waited_for.as_deref(), conditional);
        self.delay_for_trigger();
    }

    /// Has the measurements into the bits send their results under the names of their qubits,
    /// and gives those names.
    fn send_results(&mut self, bits: &[String]) -> Vec<String> {
        let mut labels = Vec::new();
        for bit in bits {
            let Some(measured) = self.measured.get(bit).cloned() else {
                continue;
            };
            if let Some(place) = measured.place {
                self.set_feedback_trigger_label(place, &measured.qubit);
            }
            labels.push(measured.qubit);
        }
        labels
    }

    /// The qubits and bits that what is played on the bits waits for; none for all of them.
    fn get_waited_for(&self, tracks: &Tracks, bits: &[String]) -> Option<Vec<String>> {
        let mut waited_for = tracks.get_touched()?;
        for bit in bits {
            // A bit that was given another waits for the one that was measured into.
            if let Some(measured) = self.measured.get(bit) {
                waited_for.push(tracks::get_bit_name(&measured.label));
            }
        }
        Some(waited_for)
    }

    /// Makes the operation that was added last start the trigger delay after what it follows.
    fn delay_for_trigger(&mut self) {
        // Placed against what it follows by name, which says what the gap is from however the
        // schedule is compiled.
        let position = self.schedule.operations.len() - 1;
        if position > 0 && self.schedule.operations[position].ref_op.is_none() {
            let label = tracks::get_label(&mut self.schedule, position - 1);
            self.schedule.operations[position].ref_op = Some(label);
        }
        if let Some(added) = self.schedule.operations.last_mut() {
            added.rel_time = TRIGGER_DELAY;
            for constraint in &mut added.timing_constraints {
                constraint.rel_time = TRIGGER_DELAY;
            }
        }
    }

    /// Refuses a condition on a bit that a cluster has no result for where the `if` is.
    fn check_is_played(&self, span: Span, played: &Played) -> Result<()> {
        for bit in &played.bits {
            self.check_result_is_held(span, bit)?;
        }
        Ok(())
    }

    /// Refuses a bit that a cluster has no result for where the `if` at `span` is.
    fn check_result_is_held(&self, span: Span, bit: &str) -> Result<()> {
        let unsupported = |message: &str| get_error(ErrorKind::Unsupported, span, message);
        if self.computation.bits.contains_key(bit) {
            let message = format!(
                "an 'if' on '{bit}', which is worked out from what is measured, is not \
                 converted yet: a cluster plays on what is measured itself"
            );
            return Err(unsupported(&message));
        }
        let Some(measured) = self.measured.get(bit) else {
            let message = format!(
                "an 'if' on '{bit}', which was given no value and nothing was measured into"
            );
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        };
        let qubit = &measured.qubit;
        if measured.is_conditional {
            let message = format!(
                "an 'if' on '{bit}', which was measured into in an 'if' on what is measured, \
                 is not converted yet: in a repetition that leaves the measurement out, \
                 '{bit}' keeps the value it had, and a cluster does not play on that yet"
            );
            return Err(unsupported(&message));
        }
        if self.ruled.integrated.contains(&measured.number) {
            let message = format!(
                "an 'if' on '{bit}' needs the measurement to be thresholded into a 0 or a 1, \
                 and this device integrates every measurement: its \
                 'program_rules.acquisitions' is 'numbered'"
            );
            let detail = Detail::UnthresholdedCondition {
                bit: bit.to_owned(),
            };
            return Err(unsupported(&message).with_detail(detail));
        }
        if measured.place.is_none() {
            let message = format!(
                "an 'if' on '{bit}', which a calibration measured into, is converted when it \
                 was captured as a 0 or a 1, by 'capture_v2': a cluster plays on no other \
                 capture"
            );
            return Err(unsupported(&message));
        }
        // A measurement in a loop cannot be played on outside it.
        if measured
            .place
            .is_some_and(|place| place.schedule_id == LOOPED)
        {
            self.has_to_write_out.set(true);
        }
        if self.last_measurements.get(qubit) != Some(&measured.number) {
            let message = format!(
                "an 'if' on '{bit}', which '{qubit}' was measured into, after '{qubit}' was \
                 measured again is not converted yet: the cluster plays on the last result of \
                 a qubit"
            );
            return Err(unsupported(&message));
        }
        Ok(())
    }

    /// What a condition comes to: known here, or what a cluster plays on.
    fn get_played(&self, condition: &Expression) -> Result<Condition> {
        let span = condition.span;
        if self.get_measured(condition).is_none() {
            return Ok(Condition::Known(self.variables.get_condition(condition)?));
        }
        match &condition.kind {
            // `~` of bits is each bit turned over, which holds if any of them was 0. Of one bit
            // and of a bool that is `!`; of a whole number it is of 64 bits, and not played.
            ExpressionKind::UnaryExpression {
                op: UnaryOperator::BitNot,
                expression,
            } if self.get_bits_operand(expression).is_some()
                || matches!(expression.kind, ExpressionKind::Cast { .. }) =>
            {
                self.get_inverted(span, expression)
            }
            ExpressionKind::UnaryExpression {
                op: UnaryOperator::Not | UnaryOperator::BitNot,
                expression,
            } => Ok(self.get_played(expression)?.get_negated()),
            ExpressionKind::BinaryExpression { op, lhs, rhs } => match op {
                BinaryOperator::And | BinaryOperator::BitAnd => {
                    self.get_played_together(span, lhs, rhs, false)
                }
                BinaryOperator::Or | BinaryOperator::BitOr => {
                    self.get_played_together(span, lhs, rhs, true)
                }
                BinaryOperator::Equal => self.get_equal(span, lhs, rhs),
                BinaryOperator::NotEqual | BinaryOperator::BitXor => {
                    Ok(self.get_equal(span, lhs, rhs)?.get_negated())
                }
                _ => Err(get_unplayed(span)),
            },
            _ => self.get_any_set(condition),
        }
    }

    /// What two conditions come to: both of them, or `is_either`.
    fn get_played_together(
        &self,
        span: Span,
        lhs: &Expression,
        rhs: &Expression,
        is_either: bool,
    ) -> Result<Condition> {
        let (lhs, rhs) = (self.get_played(lhs)?, self.get_played(rhs)?);
        let combined = match is_either {
            true => lhs.get_either(&rhs),
            false => lhs.get_both(&rhs),
        };
        combined.ok_or_else(|| get_unplayed(span))
    }

    /// What `~` of bits, or of a cast of them, comes to as a condition.
    fn get_inverted(&self, span: Span, expression: &Expression) -> Result<Condition> {
        let cast = match &expression.kind {
            ExpressionKind::Cast { classical_type, .. } => Some(&classical_type.kind),
            _ => None,
        };
        let is_bool = matches!(cast, Some(ClassicalTypeKind::BoolType));
        if !is_bool && !matches!(cast, None | Some(ClassicalTypeKind::BitType { .. })) {
            return Err(get_unplayed(span));
        }
        let (bits, is_register) = self.get_measured_bits(expression)?;
        if !is_register || is_bool {
            return Ok(self.get_played(expression)?.get_negated());
        }
        if bits.iter().any(|bit| matches!(bit, Held::Known(false))) {
            return Ok(Condition::Known(true));
        }
        let labels = get_labels(bits);
        if labels.is_empty() {
            return Ok(Condition::Known(false));
        }
        Ok(Condition::Played(Played::new(
            TriggerOperator::Nand,
            labels,
        )))
    }

    /// What bits come to as a condition: they hold if any of them is 1, so one that is known
    /// to be 1 decides it.
    fn get_any_set(&self, condition: &Expression) -> Result<Condition> {
        let (bits, is_register) = self.get_measured_bits(condition)?;
        if bits.iter().any(|bit| matches!(bit, Held::Known(true))) {
            return Ok(Condition::Known(true));
        }
        let operator = match is_register {
            true => TriggerOperator::Or,
            false => TriggerOperator::And,
        };
        Ok(Condition::Played(Played::new(operator, get_labels(bits))))
    }

    /// Whether two sides are the same, of which one at least is measured.
    fn get_equal(&self, span: Span, lhs: &Expression, rhs: &Expression) -> Result<Condition> {
        let is_measured = |side: &Expression| self.get_measured(side).is_some();
        match (is_measured(lhs), is_measured(rhs)) {
            (true, true) => self.get_equal_results(span, lhs, rhs),
            (true, false) => self.get_compared(span, lhs, self.variables.get_value(rhs)?),
            (false, true) => self.get_compared(span, rhs, self.variables.get_value(lhs)?),
            (false, false) => Ok(Condition::Known(self.variables.get_condition(lhs)?)),
        }
    }

    /// Whether two sides that are both measured are the same.
    fn get_equal_results(
        &self,
        span: Span,
        lhs: &Expression,
        rhs: &Expression,
    ) -> Result<Condition> {
        let (first, is_first_register) = self.get_measured_bits(lhs)?;
        let (second, is_second_register) = self.get_measured_bits(rhs)?;
        // Bits that were given one another are one result, which is the same as itself.
        if !is_first_register && !is_second_register && first == second {
            return Ok(Condition::Known(true));
        }
        if is_first_register || is_second_register {
            let message = "an 'if' that compares what is measured with what is measured is \
                           converted when each side is one bit, and they are two";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        }
        let bits = [get_labels(first), get_labels(second)].concat();
        Ok(Condition::Played(Played::new(TriggerOperator::Xnor, bits)))
    }

    /// Whether bits that are measured are a value that is known.
    fn get_compared(&self, span: Span, measured: &Expression, value: Value) -> Result<Condition> {
        let (bits, is_register) = self.get_measured_bits(measured)?;
        if !is_register {
            return get_bit_compared(span, bits, value);
        }
        get_register_compared(span, bits, value)
    }

    /// The bits that an expression names, each as the label it is measured under or the
    /// value it was given, with whether they are a register: the expression is bits, or bits
    /// cast to true or false or to a whole number.
    fn get_measured_bits(&self, expression: &Expression) -> Result<(Vec<Held>, bool)> {
        let named = get_cast_operand(expression);
        let Some(operand) = self.get_bits_operand(named) else {
            return Err(get_unplayed(expression.span));
        };
        let labels = self.registers.get_bits(&operand, &self.variables)?;
        let is_register = self.registers.is_register(&operand);
        // A bit that was given a value beside those that are measured is known, not played.
        let get_held = |label: String| match self.bit_values.get(&label) {
            Some(known) => Held::Known(*known),
            None => Held::Measured(self.get_holder(label)),
        };
        let bits = labels.into_iter().map(get_held).collect();
        Ok((bits, is_register))
    }

    /// The bit that stands for all that hold the measurement a bit holds: bits that were
    /// given one another are one result to a cluster. It is the bit that was measured into,
    /// or the first that still holds the measurement if that one was given something else.
    fn get_holder(&self, bit: String) -> String {
        let Some(measured) = self.measured.get(&bit) else {
            return bit;
        };
        let holds = |label: &str| {
            let other = self.measured.get(label);
            other.is_some_and(|other| other.number == measured.number)
        };
        if holds(&measured.label) {
            return measured.label.clone();
        }
        let first = self.measured.keys().find(|label| holds(label));
        first.cloned().unwrap_or(bit)
    }
}

/// Both of two conditions that are played, as one that is; none if a cluster plays on no
/// such one.
///
/// Whether both hold is worked out for every count of ones among the bits of the first only,
/// of both and of the second only, which is all that either depends on. The bits that it
/// depends on are then the ones of an operator that holds just when it does, if there is one.
fn combine(first: &Played, second: &Played) -> Option<Condition> {
    let groups = group_bits(first, second);
    let sizes = [groups[0].len(), groups[1].len(), groups[2].len()];
    let counts = get_all_counts(sizes);
    let is_depended_on: [bool; 3] = std::array::from_fn(|group| {
        counts.iter().any(|&ones| {
            let mut more = ones;
            more[group] += 1;
            more[group] <= sizes[group]
                && hold_both(first, second, more) != hold_both(first, second, ones)
        })
    });
    let mut bits: Vec<String> = Vec::new();
    for (group, is_needed) in groups.iter().zip(is_depended_on) {
        if is_needed {
            bits.extend(group.iter().map(|bit| (*bit).clone()));
        }
    }
    if bits.is_empty() {
        return Some(Condition::Known(hold_both(first, second, [0; 3])));
    }
    let operator = find_operator(first, second, &counts, is_depended_on)?;
    Some(Condition::Played(Played::new(operator, bits)))
}

/// The bits of the first condition only, of both, and of the second only.
fn group_bits<'a>(first: &'a Played, second: &'a Played) -> [Vec<&'a String>; 3] {
    let (shared, only_first): (Vec<&String>, Vec<&String>) =
        first.bits.iter().partition(|bit| second.bits.contains(bit));
    let only_second: Vec<&String> = second
        .bits
        .iter()
        .filter(|bit| !first.bits.contains(bit))
        .collect();
    [only_first, shared, only_second]
}

/// Every count of ones that the three groups of bits can have, from groups of those sizes.
fn get_all_counts(sizes: [usize; 3]) -> Vec<[usize; 3]> {
    let mut counts = Vec::new();
    for i in 0..=sizes[0] {
        for j in 0..=sizes[1] {
            counts.extend((0..=sizes[2]).map(|k| [i, j, k]));
        }
    }
    counts
}

/// Whether both conditions hold when the three groups of bits have those counts of ones.
fn hold_both(first: &Played, second: &Played, ones: [usize; 3]) -> bool {
    first.holds(ones[0] + ones[1]) && second.holds(ones[1] + ones[2])
}

/// The operator on the bits of the groups depended on that holds just when both conditions
/// do, if a cluster has one. `counts` are [`get_all_counts`] of the groups.
fn find_operator(
    first: &Played,
    second: &Played,
    counts: &[[usize; 3]],
    is_depended_on: [bool; 3],
) -> Option<TriggerOperator> {
    let count_depended = |ones: [usize; 3]| {
        let mut count = 0;
        for group in 0..3 {
            if is_depended_on[group] {
                count += ones[group];
            }
        }
        count
    };
    // The last count has every bit a 1, so this is how many bits are depended on.
    let size = count_depended(*counts.last()?);
    let mut operators = vec![
        TriggerOperator::And,
        TriggerOperator::Nor,
        TriggerOperator::Or,
        TriggerOperator::Nand,
    ];
    // A cluster takes these on two results.
    if size == 2 {
        operators.extend([TriggerOperator::Xor, TriggerOperator::Xnor]);
    }
    operators.into_iter().find(|&operator| {
        counts.iter().all(|&ones| {
            is_held(operator, count_depended(ones), size) == hold_both(first, second, ones)
        })
    })
}

/// Whether an operator on `size` bits holds when `ones` of them are 1.
fn is_held(operator: TriggerOperator, ones: usize, size: usize) -> bool {
    match operator {
        TriggerOperator::Or => ones > 0,
        TriggerOperator::Nor => ones == 0,
        TriggerOperator::And => ones == size,
        TriggerOperator::Nand => ones < size,
        TriggerOperator::Xor => ones % 2 == 1,
        TriggerOperator::Xnor => ones.is_multiple_of(2),
    }
}

/// The labels of the bits that are measured.
fn get_labels(bits: Vec<Held>) -> Vec<String> {
    let labels = bits.into_iter().filter_map(|bit| match bit {
        Held::Measured(label) => Some(label),
        Held::Known(_) => None,
    });
    labels.collect()
}

/// What casts to true or false, to a whole number or to bits are of.
fn get_cast_operand(expression: &Expression) -> &Expression {
    let mut named = expression;
    while let ExpressionKind::Cast {
        classical_type,
        argument,
    } = &named.kind
    {
        let is_kept = matches!(
            classical_type.kind,
            ClassicalTypeKind::BoolType
                | ClassicalTypeKind::IntType { .. }
                | ClassicalTypeKind::UintType { .. }
                | ClassicalTypeKind::BitType { .. }
        );
        if !is_kept {
            break;
        }
        named = argument;
    }
    named
}

/// Whether one measured bit is a value that is known.
fn get_bit_compared(span: Span, bits: Vec<Held>, value: Value) -> Result<Condition> {
    let flag = values::get_bit(value).map_err(|fault| {
        let message = format!("what a bit is compared with {fault}");
        get_error(ErrorKind::InvalidInput, span, &message)
    })?;
    let operator = match flag {
        true => TriggerOperator::And,
        false => TriggerOperator::Nor,
    };
    Ok(Condition::Played(Played::new(operator, get_labels(bits))))
}

/// Whether a register of measured bits is a value that is known.
fn get_register_compared(span: Span, bits: Vec<Held>, value: Value) -> Result<Condition> {
    let Value::Integer(number) = value else {
        let message = format!(
            "what {} bits are compared with is {}, not a whole number",
            bits.len(),
            values::get_kind_name(value)
        );
        return Err(get_error(ErrorKind::InvalidInput, span, &message));
    };
    let size = bits.len();
    let ones = match u32::try_from(size).ok().filter(|size| *size < 63) {
        Some(size) => (1_i64 << size) - 1,
        None => i64::MAX,
    };
    // Bits are never a number that they cannot hold.
    if number < 0 || number > ones {
        return Ok(Condition::Known(false));
    }
    let Some(wanted) = get_wanted(bits, number) else {
        return Ok(Condition::Known(false));
    };
    let is_known = wanted.len() < size;
    let operator = match wanted.iter().all(|(_, flag)| *flag) {
        true => TriggerOperator::And,
        false if wanted.iter().all(|(_, flag)| !*flag) => TriggerOperator::Nor,
        false if is_known => {
            let message = format!(
                "an 'if' on {size} bits that are {number} is not converted yet: a cluster plays \
                 on bits that are all 1 or all 0, and those of them that are measured are \
                 neither"
            );
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
        false => {
            let message = format!(
                "an 'if' on {size} bits that are {number} is not converted yet: a cluster plays \
                 on bits that are all 1, which is {ones}, or all 0"
            );
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
    };
    let labels = wanted.into_iter().map(|(label, _)| label).collect();
    Ok(Condition::Played(Played::new(operator, labels)))
}

/// What each measured bit of a register has to be for the register to be `number`, whose
/// lowest bit is the first; none if a bit that is known is not the number's.
fn get_wanted(bits: Vec<Held>, number: i64) -> Option<Vec<(String, bool)>> {
    let mut wanted = Vec::new();
    for (index, bit) in bits.into_iter().enumerate() {
        let flag = index < 63 && (number >> index) & 1 == 1;
        match bit {
            Held::Known(known) if known != flag => return None,
            Held::Known(_) => {}
            Held::Measured(label) => wanted.push((label, flag)),
        }
    }
    Some(wanted)
}

/// The error for a condition on what is measured that a cluster does not play on.
fn get_unplayed(span: Span) -> qrace_control_error::Error {
    let message = "an 'if' on what is measured is converted when a cluster plays on it: when it \
                   holds if all its bits are 1, if all are 0, if any is 1, if any is 0, or if \
                   two bits differ or are the same. This one is none of these";
    get_error(ErrorKind::Unsupported, span, message)
}
