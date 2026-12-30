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

//! Blocks, branches and loops.

use qrace_control::Result;
use qrace_control::qasm::ast::{
    ClassicalType, CompoundStatement, Expression, Identifier, SetDeclaration, Span, Statement,
};

use crate::evaluator::errors::{get_invalid, get_unsupported};
use crate::evaluator::evaluate::branches::{Answer, MeasuredAnswer, Question};
use crate::evaluator::evaluate::ranges::Range;
use crate::evaluator::evaluate::{Evaluator, Flow, refuse};
use crate::evaluator::evaluation::Condition;
use crate::evaluator::scopes::Binding;
use crate::evaluator::values::{Value, ValueType};

/// The values a `for` loop runs over: a range, or the members of a set.
enum LoopValues {
    Range(Range),
    Listed(Vec<Value>),
}

/// A case of a `switch` on what is measured. `'program` is a lifetime: the block is part of the
/// program, and is there as long as it is.
struct ReachedCase<'program> {
    condition: Condition,
    block: &'program [Statement],
}

impl LoopValues {
    fn count(&self) -> u64 {
        match self {
            LoopValues::Range(range) => range.count,
            LoopValues::Listed(values) => values.len() as u64,
        }
    }

    fn get(&self, place: u64) -> Value {
        match self {
            LoopValues::Range(range) => Value::integer(range.get(place).into()),
            LoopValues::Listed(values) => values[place as usize],
        }
    }
}

/// The most cases of a `switch` that are written as an `if` in the `else` of the one before.
const MAX_CASES_IN_A_ROW: usize = 8;

impl Evaluator<'_> {
    /// Runs statements in a scope of their own, so that what they declare ends with them.
    pub(super) fn run_block(&mut self, statements: &[Statement]) -> Result<Flow> {
        self.scopes.enter_block();
        let flow = self.run_statements(statements);
        self.scopes.leave();
        flow
    }

    pub(super) fn run_if(
        &mut self,
        condition: &Expression,
        if_block: &[Statement],
        else_block: &[Statement],
    ) -> Result<Flow> {
        match self.answer(&Question::IsTrue(condition))? {
            Answer::Known(0) => self.run_block(else_block),
            Answer::Known(_) => self.run_block(if_block),
            Answer::Measured(measured) => {
                let fork = self.start_fork(condition.span)?;
                let flow = self.run_block(if_block)?;
                let if_side = self.end_side(&fork, flow)?;
                let flow = self.run_block(else_block)?;
                let else_side = self.end_side(&fork, flow)?;
                self.join(fork, measured.is_any_of(&[1]), if_side, else_side)
            }
        }
    }

    /// `switch (target) { case 1, 2 { } default { } }` runs the first case that names the
    /// value of its target, or its default.
    pub(super) fn run_switch(
        &mut self,
        target: &Expression,
        cases: &[(Vec<Expression>, CompoundStatement)],
        default: Option<&CompoundStatement>,
    ) -> Result<Flow> {
        let default = default.map_or(&[][..], |block| &block.statements);
        let number = match self.answer(&Question::WhichNumber(target))? {
            Answer::Known(number) => number,
            Answer::Measured(measured) => {
                let (reached, otherwise) = self.find_reached_cases(&measured, cases, default)?;
                return self.run_measured_cases(target.span, &reached, otherwise);
            }
        };
        for (values, block) in cases {
            if self.get_whole_numbers(values)?.contains(&number) {
                return self.run_block(&block.statements);
            }
        }
        self.run_block(default)
    }

    /// The cases of a `switch` that some measured value leads to, each with the condition for
    /// it, and the block for every other value.
    fn find_reached_cases<'program>(
        &mut self,
        measured: &MeasuredAnswer,
        cases: &'program [(Vec<Expression>, CompoundStatement)],
        default: &'program [Statement],
    ) -> Result<(Vec<ReachedCase<'program>>, &'program [Statement])> {
        let mut reached = Vec::new();
        let mut left = measured.numbers.clone();
        for (values, block) in cases {
            let wanted = self.get_whole_numbers(values)?;
            let count_before = left.len();
            left.retain(|number| !wanted.contains(number));
            if left.is_empty() {
                return Ok((reached, &block.statements));
            }
            if left.len() < count_before {
                reached.push(ReachedCase {
                    condition: measured.is_any_of(&wanted),
                    block: &block.statements,
                });
            }
        }
        Ok((reached, default))
    }

    /// Runs the first case as one side of a fork, and the cases after it as the other. Of many
    /// cases, one side is their first half, so that the forks are not as deep as the cases are many.
    fn run_measured_cases(
        &mut self,
        span: Span,
        cases: &[ReachedCase],
        otherwise: &[Statement],
    ) -> Result<Flow> {
        let Some((case, other_cases)) = cases.split_first() else {
            return self.run_block(otherwise);
        };
        if cases.len() > MAX_CASES_IN_A_ROW {
            return self.run_halves(span, cases, otherwise);
        }
        let fork = self.start_fork(span)?;
        let flow = self.run_block(case.block)?;
        let if_side = self.end_side(&fork, flow)?;
        let flow = self.run_measured_cases(span, other_cases, otherwise)?;
        let else_side = self.end_side(&fork, flow)?;
        self.join(fork, case.condition.clone(), if_side, else_side)
    }

    fn run_halves(
        &mut self,
        span: Span,
        cases: &[ReachedCase],
        otherwise: &[Statement],
    ) -> Result<Flow> {
        let (first_half, second_half) = cases.split_at(cases.len() / 2);
        let Some((last, cases_before)) = first_half.split_last() else {
            return self.run_measured_cases(span, second_half, otherwise);
        };
        let fork = self.start_fork(span)?;
        // One of the first half is so: if it is none of those before the last, it is the last.
        let flow = self.run_measured_cases(span, cases_before, last.block)?;
        let if_side = self.end_side(&fork, flow)?;
        let flow = self.run_measured_cases(span, second_half, otherwise)?;
        let else_side = self.end_side(&fork, flow)?;
        self.join(fork, get_any(first_half), if_side, else_side)
    }

    fn get_whole_numbers(&mut self, expressions: &[Expression]) -> Result<Vec<i128>> {
        let mut numbers = Vec::with_capacity(expressions.len());
        for expression in expressions {
            numbers.push(self.get_whole_number(expression)?);
        }
        Ok(numbers)
    }

    pub(super) fn run_while(
        &mut self,
        span: Span,
        condition: &Expression,
        block: &[Statement],
    ) -> Result<Flow> {
        while self.is_true(condition)? {
            let flow = self.run_loop_pass(span, block)?;
            if flow != Flow::Next {
                return Ok(get_flow_after_loop(flow));
            }
        }
        Ok(Flow::Next)
    }

    /// `for type name in values { block }`
    pub(super) fn run_for(
        &mut self,
        classical_type: &ClassicalType,
        name: &Identifier,
        values: &SetDeclaration,
        block: &[Statement],
    ) -> Result<Flow> {
        let Some(value_type) = self.get_value_type(classical_type)? else {
            return refuse(classical_type.span, "a loop over values of this type");
        };
        let values = self.get_loop_values(values)?;
        for place in 0..values.count() {
            let flow = self.run_for_pass(name, value_type, values.get(place), block)?;
            if flow != Flow::Next {
                return Ok(get_flow_after_loop(flow));
            }
        }
        Ok(Flow::Next)
    }

    /// `break` or `continue`, which only a loop can take.
    pub(super) fn leave_loop(&self, span: Span, flow: Flow) -> Result<Flow> {
        if self.loop_depth == 0 {
            return Err(get_invalid(span, "this is outside every loop"));
        }
        Ok(flow)
    }

    /// One pass of a `for`: its variable has the pass's value, in a scope that ends with it.
    fn run_for_pass(
        &mut self,
        name: &Identifier,
        value_type: ValueType,
        value: Value,
        block: &[Statement],
    ) -> Result<Flow> {
        let fitted = self.fit(name.span, value, value_type)?;
        let variable = Binding::Variable {
            value_type,
            value: Some(fitted),
        };
        self.scopes.enter_block();
        self.scopes.declare(&name.name, variable);
        let flow = self.run_loop_pass(name.span, block);
        self.scopes.leave();
        flow
    }

    /// Runs the body of a loop once. What it gives is `Next` to go on with the loop, and
    /// `Break` or `End` to leave it.
    fn run_loop_pass(&mut self, span: Span, block: &[Statement]) -> Result<Flow> {
        self.count_loop_pass(span)?;
        self.loop_depth += 1;
        let flow = self.run_block(block);
        self.loop_depth -= 1;
        match flow? {
            Flow::Continue => Ok(Flow::Next),
            other => Ok(other),
        }
    }

    fn count_loop_pass(&mut self, span: Span) -> Result<()> {
        if self.loop_passes == self.limits.loop_passes {
            let message = format!(
                "the loops of the program run more than {} times: one of them may never end",
                self.limits.loop_passes
            );
            return Err(get_unsupported(span, message));
        }
        self.loop_passes += 1;
        Ok(())
    }

    fn get_loop_values(&mut self, values: &SetDeclaration) -> Result<LoopValues> {
        match values {
            SetDeclaration::RangeDefinition(range) => Ok(LoopValues::Range(self.get_range(range)?)),
            SetDeclaration::DiscreteSet(set) => {
                let mut members = Vec::with_capacity(set.values.len());
                for member in &set.values {
                    members.push(self.get_value(member)?);
                }
                Ok(LoopValues::Listed(members))
            }
            SetDeclaration::Expression(array) => {
                Ok(LoopValues::Listed(self.get_loop_array(array)?))
            }
        }
    }
}

/// A `break` ends with its loop. An `end` goes on ending the program, and a `return` the
/// subroutine.
fn get_flow_after_loop(flow: Flow) -> Flow {
    match flow {
        Flow::End => Flow::End,
        Flow::Return => Flow::Return,
        Flow::Break | Flow::Continue | Flow::Next => Flow::Next,
    }
}

/// The condition that one of some cases is so. They read the same bits.
fn get_any(cases: &[ReachedCase]) -> Condition {
    let mut any = cases[0].condition.clone();
    for case in cases {
        for (holds, holds_here) in any.holds.iter_mut().zip(&case.condition.holds) {
            *holds |= holds_here;
        }
    }
    any
}
