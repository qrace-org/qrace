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

//! Draws the columns of a circuit on a canvas, from left to right.

use crate::canvas::{
    ACROSS, BOTTOM_LEFT_CORNER, BOTTOM_RIGHT_CORNER, Canvas, DOWN, TOP_LEFT_CORNER,
    TOP_RIGHT_CORNER, UP, UP_AND_DOWN,
};
use crate::symbols::{RESET_TEXT, Symbol, get_width};
use crate::wires::{Clbit, Wires, get_row, get_row_count, get_wire};

const CONTROL_MARK: char = '■';
/// A control that must be 0, as Qiskit draws it.
const OPEN_CONTROL_MARK: char = 'o';
const SWAP_MARK: char = 'X';
const BARRIER_MARK: char = '░';
const MEASURE_TEXT: &str = "M";
/// How long the wires of a circuit that does nothing are drawn.
const EMPTY_WIDTH: usize = 2;

/// A circuit as it is drawn, before it is cut to the width of a page.
pub(crate) struct Painting {
    pub(crate) canvas: Canvas,
    /// Where each column of the circuit ends on the canvas: a page is cut at one of these.
    pub(crate) column_ends: Vec<usize>,
}

pub(crate) fn paint(columns: &[Vec<Symbol>], wires: &Wires) -> Painting {
    let mut canvas = Canvas::new(get_row_count(wires.get_count()));
    let mut column_ends = Vec::new();
    for symbols in columns {
        paint_column(&mut canvas, symbols, wires);
        column_ends.push(canvas.get_width());
    }
    if columns.is_empty() {
        extend_wires(&mut canvas, wires, EMPTY_WIDTH);
        column_ends.push(canvas.get_width());
    }
    Painting {
        canvas,
        column_ends,
    }
}

/// Adds a column as wide as its widest symbol, each symbol in its middle.
fn paint_column(canvas: &mut Canvas, symbols: &[Symbol], wires: &Wires) {
    let left = canvas.get_width();
    let width = symbols.iter().map(get_width).max().unwrap_or(0);
    extend_wires(canvas, wires, width);
    for symbol in symbols {
        let margin = (width - get_width(symbol)) / 2;
        paint_symbol(canvas, symbol, left + margin, wires);
    }
}

/// Widens the canvas, and draws every wire across what is added.
fn extend_wires(canvas: &mut Canvas, wires: &Wires, width: usize) {
    let left = canvas.get_width();
    canvas.widen(width);
    for wire in 0..wires.get_count() {
        let line = if wires.is_qubit(wire) { '─' } else { '═' };
        for column in left..left + width {
            canvas.put(get_row(wire), column, line);
        }
    }
}

/// Draws a symbol whose leftmost column is `left`.
fn paint_symbol(canvas: &mut Canvas, symbol: &Symbol, left: usize, wires: &Wires) {
    let centre = left + get_width(symbol) / 2;
    match symbol {
        Symbol::Gate {
            label,
            controls,
            open_controls,
            target,
        } => {
            paint_box(canvas, get_row(*target), left, &format!(" {label} "));
            let tied = [controls.as_slice(), open_controls, &[*target]].concat();
            tie(canvas, centre, &tied, Some(*target));
            mark(canvas, centre, controls, CONTROL_MARK);
            mark(canvas, centre, open_controls, OPEN_CONTROL_MARK);
        }
        Symbol::Swap {
            controls,
            open_controls,
            targets,
        } => {
            let tied = [controls.as_slice(), open_controls, targets].concat();
            tie(canvas, centre, &tied, None);
            mark(canvas, centre, controls, CONTROL_MARK);
            mark(canvas, centre, open_controls, OPEN_CONTROL_MARK);
            mark(canvas, centre, targets, SWAP_MARK);
        }
        Symbol::Measure { qubit, clbit } => {
            paint_box(canvas, get_row(*qubit), centre - 1, MEASURE_TEXT);
            if let Some(clbit) = clbit {
                paint_readout(canvas, centre, *qubit, *clbit, wires);
            }
        }
        Symbol::Reset { qubit } => canvas.put_text(get_row(*qubit), left + 1, RESET_TEXT),
        Symbol::Barrier { qubits } => paint_barrier(canvas, centre, qubits),
    }
}

/// Draws a box around text on the row of a wire. Its top and bottom are joined to a box on
/// the wire above or below.
fn paint_box(canvas: &mut Canvas, row: usize, left: usize, text: &str) {
    let right = left + text.chars().count() + 1;
    canvas.join(row - 1, left, TOP_LEFT_CORNER);
    canvas.join(row + 1, left, BOTTOM_LEFT_CORNER);
    for column in left + 1..right {
        canvas.join(row - 1, column, ACROSS);
        canvas.join(row + 1, column, ACROSS);
    }
    canvas.join(row - 1, right, TOP_RIGHT_CORNER);
    canvas.join(row + 1, right, BOTTOM_RIGHT_CORNER);
    canvas.put(row, left, '┤');
    canvas.put_text(row, left + 1, text);
    canvas.put(row, right, '├');
}

/// Draws the line that ties the wires of one symbol, from its topmost to its lowest. It ends
/// on the edge of the box, if a wire has one, and crosses the wires that are not the symbol's.
fn tie(canvas: &mut Canvas, column: usize, wires: &[usize], boxed: Option<usize>) {
    let top = wires.iter().copied().min().unwrap_or(0);
    let bottom = wires.iter().copied().max().unwrap_or(0);
    for upper in top..bottom {
        let lower = upper + 1;
        let sides = if boxed == Some(lower) {
            UP
        } else if boxed == Some(upper) {
            DOWN
        } else {
            UP_AND_DOWN
        };
        canvas.join(get_row(upper) + 1, column, sides);
        if lower < bottom && !wires.contains(&lower) {
            canvas.join(get_row(lower), column, UP_AND_DOWN);
        }
    }
}

/// Writes a mark on each of some wires.
fn mark(canvas: &mut Canvas, column: usize, wires: &[usize], character: char) {
    for wire in wires {
        canvas.put(get_row(*wire), column, character);
    }
}

/// Draws the double line from a measurement down to the register of its bit, and the place of
/// the bit in the register below it.
fn paint_readout(canvas: &mut Canvas, column: usize, qubit: usize, clbit: Clbit, wires: &Wires) {
    let box_bottom = get_row(qubit) + 1;
    let register_row = get_row(clbit.wire);
    canvas.put(box_bottom, column, '╥');
    for row in box_bottom + 1..register_row {
        canvas.put(row, column, get_crossing(row, wires));
    }
    canvas.put(register_row, column, '╩');
    let place = clbit.place.to_string();
    canvas.put_text(register_row + 1, column - place.len() / 2, &place);
}

/// The character of a double line going down through a row.
fn get_crossing(row: usize, wires: &Wires) -> char {
    match get_wire(row) {
        Some(wire) if wires.is_qubit(wire) => '╫',
        Some(_) => '╬',
        None => '║',
    }
}

/// Draws a barrier on some qubits, and above and below each where nothing else is drawn.
fn paint_barrier(canvas: &mut Canvas, column: usize, qubits: &[usize]) {
    for qubit in qubits {
        let row = get_row(*qubit);
        canvas.put(row, column, BARRIER_MARK);
        for beside in [row - 1, row + 1] {
            if canvas.get(beside, column) == ' ' {
                canvas.put(beside, column, BARRIER_MARK);
            }
        }
    }
}
