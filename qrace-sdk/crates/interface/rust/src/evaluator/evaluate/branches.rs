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

//! What depends on a measurement with no device to say what it gave: both sides are run.

use std::mem;

use qrace_control::Result;
use qrace_control::qasm::ast::{Expression, Span};

use crate::evaluator::errors::get_unsupported;
use crate::evaluator::evaluate::{Evaluator, Flow};
use crate::evaluator::evaluation::{Branch, Condition, Instruction};
use crate::evaluator::scopes::Scopes;

/// The most measured bits an `if` may read: it is worked out for each value they can have.
const MAX_CONDITION_CLBITS: usize = 10;

/// How many forks may be open, one inside a side of the other. The parser reads what is nested 64
/// deep: an `if` takes 2 of these, and a condition on 10 bits up to 20.
const MAX_FORK_DEPTH: usize = 20;

/// What an `if` or a `switch` asks. The answer is a whole number.
pub(super) enum Question<'program> {
    /// Whether a condition holds: 1 if it does, and 0 if not.
    IsTrue(&'program Expression),
    WhichNumber(&'program Expression),
}

pub(super) enum Answer {
    Known(i128),
    /// It depends on bits that are measured as the program runs.
    Measured(MeasuredAnswer),
}

/// The answer for each value the bits it depends on can have.
pub(super) struct MeasuredAnswer {
    clbits: Vec<usize>,
    /// At place `n`, the answer where the bits make the number `n`, the first the lowest.
    pub numbers: Vec<i128>,
}

impl MeasuredAnswer {
    /// The condition that the answer is one of some numbers.
    pub fn is_any_of(&self, wanted: &[i128]) -> Condition {
        let holds = self.numbers.iter().map(|number| wanted.contains(number));
        Condition {
            clbits: self.clbits.clone(),
            holds: holds.collect(),
        }
    }
}

/// A place where a program goes one of two ways, and all that is known there.
pub(super) struct Fork {
    span: Span,
    instructions: Vec<Instruction>,
    scopes: Scopes,
    clbits: Vec<Option<bool>>,
}

/// One of the two ways: what it does, and what each bit is after it.
pub(super) struct Side {
    instructions: Vec<Instruction>,
    clbits: Vec<Option<bool>>,
}

impl Evaluator<'_> {
    pub(super) fn answer(&mut self, question: &Question) -> Result<Answer> {
        let count_before = self.instruction_count;
        let changes_before = self.array_changes;
        let error = match self.ask(question) {
            Ok(number) => return Ok(Answer::Known(number)),
            Err(error) => error,
        };
        let Some(clbit) = self.unknown_clbit.take() else {
            return Err(error);
        };
        if !self.is_branching {
            return Err(error);
        }
        let was_asking = std::mem::replace(&mut self.is_asking, true);
        let measured = self.work_out_answer(question, clbit);
        self.is_asking = was_asking;
        let measured = measured?;
        if self.instruction_count != count_before {
            let message = "a condition on a bit does something to the circuit";
            return Err(get_unsupported(question.get_span(), message));
        }
        // It was asked once for each value of the bit, and changed the array each time.
        if self.array_changes != changes_before {
            let message = "a condition on a bit calls a subroutine that changes an array";
            return Err(get_unsupported(question.get_span(), message));
        }
        // It may be the same whatever is measured, as `c || !c` is.
        let first = measured.numbers[0];
        if measured.numbers.iter().all(|number| *number == first) {
            return Ok(Answer::Known(first));
        }
        Ok(Answer::Measured(measured))
    }

    pub(super) fn start_fork(&mut self, span: Span) -> Result<Fork> {
        if self.fork_depth == MAX_FORK_DEPTH {
            let message = format!(
                "an 'if' or a 'switch' on a bit has more than {MAX_FORK_DEPTH} ways one inside \
                 the other"
            );
            return Err(get_unsupported(span, message));
        }
        if self.forks == self.limits.forks {
            let message = format!(
                "the program goes one of two ways more than {} times",
                self.limits.forks
            );
            return Err(get_unsupported(span, message));
        }
        self.forks += 1;
        self.fork_depth += 1;
        Ok(Fork {
            span,
            // `take` gives what is there and leaves an empty list for the first side.
            instructions: mem::take(&mut self.instructions),
            scopes: self.scopes.clone(),
            clbits: self.clbits.clone(),
        })
    }

    /// Ends one side of a fork, and goes back to where the fork is for the other.
    pub(super) fn end_side(&mut self, fork: &Fork, flow: Flow) -> Result<Side> {
        if flow != Flow::Next {
            let message = "a 'break', 'continue', 'return' or 'end' depends on a bit whose \
                           value is known only in a run";
            return Err(get_unsupported(fork.span, message));
        }
        if self.scopes != fork.scopes {
            let message = "a variable is given a value here that depends on a bit whose value \
                           is known only in a run";
            return Err(get_unsupported(fork.span, message));
        }
        Ok(Side {
            instructions: mem::take(&mut self.instructions),
            clbits: mem::replace(&mut self.clbits, fork.clbits.clone()),
        })
    }

    /// Goes on after a fork. A bit that is not the same after both sides is not known.
    pub(super) fn join(
        &mut self,
        fork: Fork,
        condition: Condition,
        if_side: Side,
        else_side: Side,
    ) -> Result<Flow> {
        self.fork_depth -= 1;
        self.instructions = fork.instructions;
        for (clbit, value) in self.clbits.iter_mut().enumerate() {
            let (after_if, after_else) = (if_side.clbits[clbit], else_side.clbits[clbit]);
            *value = if after_if == after_else {
                after_if
            } else {
                None
            };
        }
        let branch = Branch {
            condition,
            if_block: if_side.instructions,
            else_block: else_side.instructions,
        };
        if !branch.if_block.is_empty() || !branch.else_block.is_empty() {
            self.write_down(fork.span, Instruction::Branch(branch))?;
        }
        Ok(Flow::Next)
    }

    fn ask(&mut self, question: &Question) -> Result<i128> {
        match question {
            Question::IsTrue(condition) => Ok(i128::from(self.is_true(condition)?)),
            Question::WhichNumber(expression) => self.get_whole_number(expression),
        }
    }

    /// Asks a question for each value the measured bits it reads can have. One of them is
    /// given: the others are found as they are read.
    fn work_out_answer(
        &mut self,
        question: &Question,
        first_clbit: usize,
    ) -> Result<MeasuredAnswer> {
        let clbits_before = self.clbits.clone();
        let mut clbits = vec![first_clbit];
        loop {
            let answers = self.ask_for_each_value(question, &clbits);
            self.clbits.clone_from(&clbits_before);
            match (answers, self.unknown_clbit.take()) {
                (Ok(numbers), _) => return Ok(MeasuredAnswer { clbits, numbers }),
                (Err(_), Some(clbit)) if clbits.len() < MAX_CONDITION_CLBITS => clbits.push(clbit),
                (Err(_), Some(_)) => {
                    let message = format!(
                        "a condition reads more than {MAX_CONDITION_CLBITS} bits whose values are \
                         known only in a run"
                    );
                    return Err(get_unsupported(question.get_span(), message));
                }
                (Err(error), None) => return Err(error),
            }
        }
    }

    fn ask_for_each_value(&mut self, question: &Question, clbits: &[usize]) -> Result<Vec<i128>> {
        let value_count = 1 << clbits.len();
        let mut numbers = Vec::with_capacity(value_count);
        for number in 0..value_count {
            for (place, clbit) in clbits.iter().enumerate() {
                self.clbits[*clbit] = Some(number >> place & 1 == 1);
            }
            numbers.push(self.ask(question)?);
        }
        Ok(numbers)
    }
}

impl Question<'_> {
    fn get_span(&self) -> Span {
        match self {
            Question::IsTrue(expression) | Question::WhichNumber(expression) => expression.span,
        }
    }
}
