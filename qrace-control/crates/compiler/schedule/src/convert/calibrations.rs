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

//! Converts `cal` and `defcal`: what is in them is done on frames, at the level of pulses.
//!
//! A frame is busy as a qubit is: an operation on it starts when the one before it on that
//! frame has ended. A gate that a `defcal` is for starts when its qubits and the frames of
//! the body are free, and its qubits are free again when those frames are.

mod bodies;
mod calls;
mod captures;
mod definitions;
mod frames;
mod statements;
mod uses;

use qrace_control_error::{Detail, Error, ErrorKind, Result};
use qrace_control_qasm::ast::{Identifier, Statement, StatementKind};

use self::captures::is_capture;
use super::get_error;
use super::values::FRAME_READS;

const NEW_FRAME: &str = "newframe";
const HARDWARE_PREFIX: char = '$';
/// The functions that only a calibration calls, captures and frame reads aside.
const CALIBRATION_CALLS: &[&str] = &[
    "play",
    "set_phase",
    "shift_phase",
    "set_frequency",
    "shift_frequency",
    "set_scale",
    "shift_scale",
    "newframe",
];

/// Whether a function is one that only a calibration calls: what plays on a frame, changes
/// it, reads it or acquires on it.
pub(super) fn is_of_calibration(function: &str) -> bool {
    CALIBRATION_CALLS.contains(&function) || FRAME_READS.contains(&function) || is_capture(function)
}

/// Adds the statements of a body and of every block in it, whether or not it is run.
pub(super) fn add_all_statements<'a>(body: &'a [Statement], all: &mut Vec<&'a Statement>) {
    for statement in body {
        all.push(statement);
        match &statement.kind {
            StatementKind::CompoundStatement { statements }
            | StatementKind::Box {
                body: statements, ..
            }
            | StatementKind::WhileLoop {
                block: statements, ..
            }
            | StatementKind::ForInLoop {
                block: statements, ..
            } => add_all_statements(statements, all),
            StatementKind::BranchingStatement {
                if_block,
                else_block,
                ..
            } => {
                add_all_statements(if_block, all);
                add_all_statements(else_block, all);
            }
            StatementKind::SwitchStatement { cases, default, .. } => {
                let blocks = cases.iter().map(|(_, block)| block).chain(default);
                for block in blocks {
                    add_all_statements(&block.statements, all);
                }
            }
            _ => {}
        }
    }
}

/// What a function that is given another number of arguments than it takes is refused for.
pub(super) fn get_argument_count(function: &str, takes: &[usize], given: usize) -> Detail {
    Detail::ArgumentCount {
        function: function.to_owned(),
        takes: takes.iter().map(|count| *count as u64).collect(),
        given: given as u64,
    }
}

/// The same error, of what is in an argument of `function`.
pub(super) fn in_function(mut error: Error, name: &str) -> Error {
    if let Some(Detail::UnknownValue { function, .. }) = error.detail.as_deref_mut() {
        function.get_or_insert_with(|| name.to_owned());
    }
    error
}

/// The error of a frame that would have a frequency below 0 Hz.
fn with_frequency(error: Error, frame: String, hertz: f64) -> Error {
    if hertz.is_finite() {
        error.with_detail(Detail::NegativeFrequency { frame, hertz })
    } else {
        error
    }
}

/// The number of the hardware qubit `$number`.
fn get_qubit_number(qubit: &Identifier, number: &str) -> Result<u32> {
    number.parse().map_err(|_| {
        let message = format!(
            "'{}' is not a hardware qubit; one is written $0, $1, ...",
            qubit.name
        );
        get_error(ErrorKind::InvalidInput, qubit.span, &message)
    })
}

/// `'a'`, or `'a' and 'b'`, or `'a', 'b' and 'c'`.
fn get_list(names: &[String]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("'{name}'")).collect();
    match quoted.as_slice() {
        [] => String::new(),
        [only] => only.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}
