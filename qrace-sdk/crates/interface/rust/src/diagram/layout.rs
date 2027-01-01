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

//! Which column each symbol is drawn in: the first in which its wires are free.

use crate::diagram::symbols::{Symbol, get_wires_taken};

/// The symbols of a circuit by column, the first column first. A symbol is as far left as it
/// can be without changing the order of what is done on any wire.
pub(crate) fn arrange(symbols: Vec<Symbol>, wire_count: usize) -> Vec<Vec<Symbol>> {
    let mut columns: Vec<Vec<Symbol>> = Vec::new();
    // For each wire, the column after the last symbol on it.
    let mut first_free = vec![0; wire_count];
    for symbol in symbols {
        let wires = get_wires_taken(&symbol);
        let column = get_first_free_column(&first_free, &wires);
        for wire in wires {
            first_free[wire] = column + 1;
        }
        if column == columns.len() {
            columns.push(Vec::new());
        }
        columns[column].push(symbol);
    }
    columns
}

fn get_first_free_column(first_free: &[usize], wires: &[usize]) -> usize {
    let mut column = 0;
    for wire in wires {
        column = column.max(first_free[*wire]);
    }
    column
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagram::symbols::GateKind;

    fn get_box(target: usize, controls: &[usize]) -> Symbol {
        Symbol::Gate {
            label: "X".to_owned(),
            kind: GateKind::Pauli,
            controls: controls.to_vec(),
            open_controls: Vec::new(),
            target,
        }
    }

    #[test]
    fn gates_on_other_qubits_share_a_column() {
        let symbols = vec![get_box(0, &[]), get_box(1, &[]), get_box(0, &[])];

        let columns = arrange(symbols, 2);

        assert_eq!(columns.len(), 2);
        assert_eq!(columns[0].len(), 2);
    }

    #[test]
    fn a_gate_keeps_the_wires_it_crosses() {
        // The line from qubit 0 to qubit 2 crosses qubit 1, so the gate on it comes after.
        let symbols = vec![get_box(2, &[0]), get_box(1, &[])];

        let columns = arrange(symbols, 3);

        assert_eq!(columns.len(), 2);
    }

    #[test]
    fn a_barrier_is_on_its_own_qubits_alone() {
        let barrier = Symbol::Barrier { qubits: vec![0, 2] };

        let columns = arrange(vec![barrier, get_box(1, &[])], 3);

        assert_eq!(columns.len(), 1);
    }
}
