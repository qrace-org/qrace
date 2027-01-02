// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2027
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! What is wrong with a program that parses, for an editor to show while it is written.

use qrace_control::qasm::Program;
use qrace_control::qasm::ast::StatementKind;
use qrace_control::{Error, ErrorKind, Position};

use crate::evaluator::evaluate::evaluate_briefly;
use crate::evaluator::inputs::get_input_names;

/// How much of a program is run, which takes a few milliseconds.
const MAX_STEPS: usize = 10_000;
/// The most mistakes that are looked for, as the program is run again after each.
const MAX_MISTAKES: usize = 20;

/// Finds what [`evaluate`](crate::evaluator::evaluate) would refuse a program for: an index that
/// is too large, a gate twice on one qubit, and the like.
///
/// It goes on after a gate, a barrier, a reset or a delay with a mistake in it, and stops at any
/// other, as what follows may depend on it. It also stops after many steps and at what is not
/// supported, and finds nothing in a program with inputs.
pub fn find_mistakes(program: &Program) -> Vec<Error> {
    let mut mistakes = Vec::new();
    if !get_input_names(program).is_empty() {
        return mistakes;
    }
    let mut program = program.clone();
    while mistakes.len() < MAX_MISTAKES {
        let Err(error) = evaluate_briefly(&program, MAX_STEPS) else {
            break;
        };
        if error.kind != ErrorKind::InvalidInput {
            break;
        }
        let statement = find_statement(&program, error.position);
        mistakes.push(error);
        match statement {
            Some(index) if !may_change_value(&program.statements[index].kind) => {
                program.statements.remove(index);
            }
            _ => break,
        }
    }
    mistakes
}

/// Which of the statements outside every block a position is in.
fn find_statement(program: &Program, position: Option<Position>) -> Option<usize> {
    let position = position?;
    let place = (position.line, position.column - 1);
    program.statements.iter().position(|statement| {
        let span = statement.span;
        (span.start_line, span.start_column) <= place && place <= (span.end_line, span.end_column)
    })
}

/// Whether what follows a statement may read something else without it.
fn may_change_value(statement: &StatementKind) -> bool {
    !matches!(
        statement,
        StatementKind::QuantumGate { .. }
            | StatementKind::QuantumPhase { .. }
            | StatementKind::QuantumBarrier { .. }
            | StatementKind::QuantumReset { .. }
            | StatementKind::DelayInstruction { .. }
    )
}
