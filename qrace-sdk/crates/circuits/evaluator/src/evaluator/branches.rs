// This code is part of alqontrol.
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

//! What depends on a measurement with no device to say what it gave: both sides are run.

use std::mem;

use rfqontrol_error::Result;
use rfqontrol_qasm::ast::{Expression, Span};

use crate::errors::get_unsupported;
use crate::evaluation::{Branch, Condition, Instruction};
use crate::evaluator::{Evaluator, Flow};
use crate::scopes::Scopes;

/// The most measured bits an `if` may read: it is worked out for each value they can have.
const MAX_CONDITION_CLBITS: usize = 10;

/// What an `if`, or a case of a `switch`, asks.
pub(super) enum Question<'program> {
    IsTrue(&'program Expression),
    /// Whether the first has the value of any of the others.
    IsAnyOf(&'program Expression, &'program [Expression]),
}

pub(super) enum Answer {
    Known(bool),
    /// It depends on bits that are measured as the program runs.
    Measured(Condition),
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
        let error = match self.ask(question) {
            Ok(is_so) => return Ok(Answer::Known(is_so)),
            Err(error) => error,
        };
        let Some(clbit) = self.unknown_clbit.take() else {
            return Err(error);
        };
        if !self.is_branching {
            return Err(error);
        }
        let condition = self.work_out_condition(question, clbit)?;
        if self.instruction_count != count_before {
            let message = "a condition on what is measured does something to the circuit";
            return Err(get_unsupported(question.get_span(), message));
        }
        // It may be the same whatever is measured, as `c || !c` is.
        let holds_first = condition.holds[0];
        if condition.holds.iter().all(|holds| *holds == holds_first) {
            return Ok(Answer::Known(holds_first));
        }
        Ok(Answer::Measured(condition))
    }

    pub(super) fn start_fork(&mut self, span: Span) -> Fork {
        Fork {
            span,
            // `take` gives what is there and leaves an empty list for the first side.
            instructions: mem::take(&mut self.instructions),
            scopes: self.scopes.clone(),
            clbits: self.clbits.clone(),
        }
    }

    /// Ends one side of a fork, and goes back to where the fork is for the other.
    pub(super) fn end_side(&mut self, fork: &Fork, flow: Flow) -> Result<Side> {
        if flow != Flow::Next {
            let message = "a 'break', 'continue', 'return' or 'end' that depends on what is \
                           measured is known only in a run";
            return Err(get_unsupported(fork.span, message));
        }
        if self.scopes != fork.scopes {
            let message = "a variable is given a value here that depends on what is measured, \
                           which is known only in a run";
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

    fn ask(&mut self, question: &Question) -> Result<bool> {
        match question {
            Question::IsTrue(condition) => self.is_true(condition),
            Question::IsAnyOf(target, values) => {
                let wanted = self.get_integer(target)?;
                for value in *values {
                    if self.get_integer(value)? == wanted {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
        }
    }

    /// Asks a question for each value the measured bits it reads can have. One of them is
    /// given: the others are found as they are read.
    fn work_out_condition(&mut self, question: &Question, first_clbit: usize) -> Result<Condition> {
        let clbits_before = self.clbits.clone();
        let mut clbits = vec![first_clbit];
        loop {
            let answers = self.ask_for_each_value(question, &clbits);
            self.clbits.clone_from(&clbits_before);
            match (answers, self.unknown_clbit.take()) {
                (Ok(holds), _) => return Ok(Condition { clbits, holds }),
                (Err(_), Some(clbit)) if clbits.len() < MAX_CONDITION_CLBITS => clbits.push(clbit),
                (Err(_), Some(_)) => {
                    let message = format!(
                        "a condition reads more than {MAX_CONDITION_CLBITS} bits that are measured"
                    );
                    return Err(get_unsupported(question.get_span(), message));
                }
                (Err(error), None) => return Err(error),
            }
        }
    }

    fn ask_for_each_value(&mut self, question: &Question, clbits: &[usize]) -> Result<Vec<bool>> {
        let value_count = 1 << clbits.len();
        let mut holds = Vec::with_capacity(value_count);
        for number in 0..value_count {
            for (place, clbit) in clbits.iter().enumerate() {
                self.clbits[*clbit] = Some(number >> place & 1 == 1);
            }
            holds.push(self.ask(question)?);
        }
        Ok(holds)
    }
}

impl Question<'_> {
    fn get_span(&self) -> Span {
        match self {
            Question::IsTrue(expression) | Question::IsAnyOf(expression, _) => expression.span,
        }
    }
}
