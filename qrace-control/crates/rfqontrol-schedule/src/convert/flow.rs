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

//! When each statement of a program starts: as soon as what it is on is free.

//! Converts `for` and `if`: a loop is unrolled and a branch is taken while the program is
//! converted, so what they run over and depend on are constants.

use rfqontrol_error::{ErrorKind, Result};
use rfqontrol_qasm::ast::{
    ClassicalType, Expression, ExpressionKind, Identifier, IndexElement, IndexItem,
    RangeDefinition, SetDeclaration, Span, Statement,
};

use super::values::Value;
use super::{Converter, get_error};

/// The most times the bodies of the loops of a program are run, all loops together.
const MAX_RUNS: u64 = 1_000_000;

impl Converter {
    /// Runs the body of a `for` once for each value, with the loop variable as a constant.
    pub(super) fn add_loop(
        &mut self,
        span: Span,
        classical_type: &ClassicalType,
        identifier: &Identifier,
        set: &SetDeclaration,
        block: &[Statement],
    ) -> Result<()> {
        let values = self.get_loop_values(span, set)?;
        for value in values {
            if self.has_ended {
                break;
            }
            self.runs += 1;
            if self.runs > MAX_RUNS {
                let message =
                    format!("the loops of the program run their bodies more than {MAX_RUNS} times");
                return Err(get_error(ErrorKind::InvalidInput, span, &message));
            }
            self.constants.open_block();
            let variable = self.check_is_new(identifier);
            let variable =
                variable.and_then(|()| self.constants.add_value(classical_type, identifier, value));
            let result = variable.and_then(|()| self.add_statements(block));
            self.constants.close_block();
            result?;
        }
        Ok(())
    }

    /// Does the statements of the side of an `if` that its condition, of constants, picks.
    pub(super) fn add_branch(
        &mut self,
        condition: &Expression,
        if_block: &[Statement],
        else_block: &[Statement],
    ) -> Result<()> {
        if let Some((span, name)) = self.get_measured(condition) {
            let message = format!(
                "an 'if' on '{name}' is not converted yet: a condition is of constants, not of \
                 what is measured"
            );
            return Err(get_error(ErrorKind::Unsupported, span, &message));
        }
        let block = if self.constants.get_condition(condition)? {
            if_block
        } else {
            else_block
        };
        self.constants.open_block();
        let result = self.add_statements(block);
        self.constants.close_block();
        result
    }

    /// The values a loop variable takes, in order.
    fn get_loop_values(&self, span: Span, set: &SetDeclaration) -> Result<Vec<Value>> {
        match set {
            SetDeclaration::RangeDefinition(range) => self.get_range_values(span, range),
            SetDeclaration::DiscreteSet(set) => {
                let values = set.values.iter();
                values
                    .map(|value| self.constants.get_constant(value))
                    .collect()
            }
            SetDeclaration::Expression(expression) => {
                let message = "a 'for' over an array or a register is not converted yet; write \
                               a range, [0:3], or a set, {0, 2}";
                Err(get_error(ErrorKind::Unsupported, expression.span, message))
            }
        }
    }

    /// The whole numbers of `[start:end]` or `[start:step:end]`, the end among them.
    fn get_range_values(&self, span: Span, range: &RangeDefinition) -> Result<Vec<Value>> {
        let (Some(start), Some(end)) = (&range.start, &range.end) else {
            let message = "the range of a 'for' has a start and an end";
            return Err(get_error(ErrorKind::InvalidInput, range.span, message));
        };
        let start = i128::from(self.constants.get_integer(start)?);
        let end = i128::from(self.constants.get_integer(end)?);
        let step = match &range.step {
            Some(step) => i128::from(self.constants.get_integer(step)?),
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

    /// The first name in a condition that is a bit or a qubit, with where it is.
    fn get_measured<'a>(&self, expression: &'a Expression) -> Option<(Span, &'a str)> {
        let both = |lhs: &'a Expression, rhs: &'a Expression| {
            self.get_measured(lhs).or_else(|| self.get_measured(rhs))
        };
        match &expression.kind {
            ExpressionKind::Identifier { name } => self
                .registers
                .has(name)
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
                self.get_measured(collection).or_else(in_index)
            }
            ExpressionKind::Cast { argument, .. } => self.get_measured(argument),
            ExpressionKind::FunctionCall { arguments, .. } => arguments
                .iter()
                .find_map(|argument| self.get_measured(argument)),
            _ => None,
        }
    }
}
