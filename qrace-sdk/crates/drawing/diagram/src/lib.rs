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

//! Draws a circuit as text, for a terminal: a line a qubit, a double line a register of bits,
//! and a column for what is done at one time, as Qiskit draws it.
//!
//! ```
//! use alqontrol_diagram::{DrawOptions, draw};
//!
//! let bell = "qubit[2] q; h q[0]; cx q[0], q[1];";
//! let evaluation = alqontrol_evaluator::evaluate(&rfqontrol_qasm::parse(bell).unwrap()).unwrap();
//!
//! let drawing = draw(&evaluation, &DrawOptions::default());
//!
//! assert_eq!(
//!     drawing,
//!     "     ┌───┐\n\
//!      q_0: ┤ H ├──■──\n\
//!      \x20    └───┘┌─┴─┐\n\
//!      q_1: ─────┤ X ├\n\
//!      \x20         └───┘\n"
//! );
//! ```

mod canvas;
mod labels;
mod layout;
mod page;
mod paint;
mod symbols;
mod wires;

use alqontrol_evaluator::Evaluation;

use crate::wires::Wires;

/// How wide a drawing is before it goes on below, unless set: the width of a terminal.
const DEFAULT_FOLD: usize = 80;

/// How a circuit is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawOptions {
    /// The most characters a line has: a longer drawing goes on below, marked with `»` and
    /// `«`. `None` for lines as long as the circuit. 80 unless set.
    pub fold: Option<usize>,
}

impl Default for DrawOptions {
    fn default() -> Self {
        Self {
            fold: Some(DEFAULT_FOLD),
        }
    }
}

/// A circuit as text. Each line ends with a line break.
pub fn draw(evaluation: &Evaluation, options: &DrawOptions) -> String {
    let wires = Wires::new(evaluation);
    let symbols = symbols::get_symbols(&evaluation.instructions, &wires);
    let columns = layout::arrange(symbols, wires.get_count());
    let painting = paint::paint(&columns, &wires);
    let mut text = labels::get_phase_line(&evaluation.instructions);
    text.push_str(&page::get_text(&painting, &wires, options.fold));
    text
}
