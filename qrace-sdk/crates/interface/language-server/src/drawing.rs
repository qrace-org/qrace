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

//! The drawing of a program's circuit, for an editor to show beside the program while it is written.

use qrace::evaluator::{Instruction, evaluate_briefly};
use qrace::{QuantumCircuit, SvgOptions, Theme, draw_svg};
use qrace_control::Error;
use serde::Deserialize;

/// How much of a program is run, which takes a few milliseconds.
const MAX_STEPS: usize = 10_000;
// The largest circuit that is drawn: the server answers nothing else while it draws.
const MAX_INSTRUCTIONS: usize = 1_000;
const MAX_QUBITS: usize = 100;

/// The page that a drawing is for.
#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Page {
    #[default]
    Light,
    Dark,
}

/// The circuit of a program as SVG, in rows of at most `width`, or why there is none, in words for a person.
pub(crate) fn draw(text: &str, page: Page, width: Option<f64>) -> Result<String, String> {
    let circuit = QuantumCircuit::from_qasm(text).map_err(|error| describe(&error))?;
    check_is_drawn(&circuit)?;
    let options = SvgOptions {
        fold: None,
        width,
        theme: match page {
            Page::Light => Theme::Light,
            Page::Dark => Theme::Dark,
        },
        ..SvgOptions::default()
    };
    draw_svg(&circuit, &options).map_err(|error| describe(&error))
}

/// That a circuit has something to draw, and not too much.
fn check_is_drawn(circuit: &QuantumCircuit) -> Result<(), String> {
    if circuit.num_qubits() > MAX_QUBITS {
        return Err(format!(
            "a circuit of more than {MAX_QUBITS} qubits is not drawn"
        ));
    }
    let evaluation = evaluate_briefly(circuit.get_program(), MAX_STEPS)
        .map_err(|error| describe(&circuit.place_error(error)))?;
    match count(&evaluation.instructions) {
        0 => Err("there are no gates to draw".into()),
        1..=MAX_INSTRUCTIONS => Ok(()),
        _ => Err(format!(
            "a circuit of more than {MAX_INSTRUCTIONS} gates is not drawn"
        )),
    }
}

/// How many instructions there are, with those on both sides of an `if`.
fn count(instructions: &[Instruction]) -> usize {
    let mut total = instructions.len();
    for instruction in instructions {
        if let Instruction::Branch(branch) = instruction {
            total += count(&branch.if_block) + count(&branch.else_block);
        }
    }
    total
}

/// An error as a person reads it: the line, and what is wrong there.
fn describe(error: &Error) -> String {
    match error.position {
        Some(position) => format!("line {}: {}", position.line, error.message),
        None => error.message.clone(),
    }
}
