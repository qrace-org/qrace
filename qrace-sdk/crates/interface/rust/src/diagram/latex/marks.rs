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

//! The mark of each symbol of a circuit, as what quantikz draws in the cells of its column.

use crate::diagram::latex::text::{get_label, get_text};
use crate::diagram::symbols::{Symbol, get_runs, is_target_mark};

/// What is in each cell of a column, the topmost wire first. A wire that nothing is on has an
/// empty cell.
pub(super) fn get_cells(symbols: &[Symbol], wire_count: usize) -> Vec<String> {
    let mut cells = vec![String::new(); wire_count];
    for symbol in symbols {
        write_symbol(&mut cells, symbol);
    }
    cells
}

/// Writes one mark of a column in the cells of the wires it is on.
fn write_symbol(cells: &mut [String], symbol: &Symbol) {
    match symbol {
        Symbol::Gate {
            label,
            controls,
            open_controls,
            target,
            ..
        } => {
            write_controls(cells, controls, open_controls);
            cells[*target] = if is_target_mark(symbol) {
                r"\targ{}".to_owned()
            } else {
                format!(r"\gate{{{}}}", get_label(label))
            };
            write_tie(
                cells,
                &[controls.as_slice(), open_controls, &[*target]].concat(),
            );
        }
        Symbol::Swap {
            controls,
            open_controls,
            targets,
        } => {
            write_controls(cells, controls, open_controls);
            for target in targets {
                r"\targX{}".clone_into(&mut cells[*target]);
            }
            write_tie(
                cells,
                &[controls.as_slice(), open_controls, targets].concat(),
            );
        }
        Symbol::Measure { qubit, clbit } => {
            r"\meter{}".clone_into(&mut cells[*qubit]);
            if let Some(clbit) = clbit {
                let distance = clbit.wire - qubit;
                let place = clbit.place;
                cells[*qubit] += &format!("\\wire[d][{distance}][\"{place}\"{{bit number}}]{{c}}");
            }
        }
        Symbol::Reset { qubit } => r"\gate{\ket{0}}".clone_into(&mut cells[*qubit]),
        Symbol::Barrier { qubits } => write_barrier(cells, qubits),
        Symbol::Branch {
            label,
            top,
            bottom,
            registers,
        } => {
            let height = bottom - top + 1;
            cells[*top] += &format!(r"\gate[{height}]{{{}}}", get_text(label));
            write_reading(cells, *bottom, registers);
        }
    }
}

/// Writes a dot on each control: a full one for 1, and an open one for 0.
fn write_controls(cells: &mut [String], controls: &[usize], open_controls: &[usize]) {
    for control in controls {
        r"\control{}".clone_into(&mut cells[*control]);
    }
    for control in open_controls {
        r"\ocontrol{}".clone_into(&mut cells[*control]);
    }
}

/// Adds the line that ties the wires of one symbol, from its topmost to its lowest.
fn write_tie(cells: &mut [String], wires: &[usize]) {
    let top = wires.iter().copied().min().unwrap_or(0);
    let bottom = wires.iter().copied().max().unwrap_or(0);
    if top < bottom {
        cells[top] += &format!(r"\wire[d][{}]{{q}}", bottom - top);
    }
}

/// A dashed line down each run of neighbouring qubits: the middle of a box that is not drawn.
fn write_barrier(cells: &mut [String], qubits: &[usize]) {
    for (first, last) in get_runs(qubits) {
        let height = last - first + 1;
        cells[first] += &format!(r"\gategroup[{height}, style=barrier]{{}}");
    }
}

/// Adds the double line from an `if` down to the lowest register it reads, with a dot on each.
fn write_reading(cells: &mut [String], bottom: usize, registers: &[usize]) {
    for register in registers {
        r"\control{}".clone_into(&mut cells[*register]);
    }
    if let Some(lowest) = registers.last() {
        cells[bottom] += &format!(r"\wire[d][{}]{{c}}", lowest - bottom);
    }
}
