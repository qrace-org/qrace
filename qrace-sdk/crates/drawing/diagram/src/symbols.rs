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

//! What is drawn for each instruction, and on which wires.

use alqontrol_evaluator::{Gate, Instruction, Operation};

use crate::labels::{get_duration_text, get_gate_label};
use crate::wires::{Clbit, Wires};

/// The narrowest a symbol is: a mark with a piece of wire on each side.
const MARK_WIDTH: usize = 3;
/// The sides and the spaces of a box around its label: `┤ H ├`.
const BOX_PADDING: usize = 4;
pub(crate) const RESET_TEXT: &str = "|0>";

/// What is drawn for one instruction. A qubit is the wire of its number.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Symbol {
    /// A box on the target, a dot on each control, and a ring on each open control.
    Gate {
        label: String,
        controls: Vec<usize>,
        open_controls: Vec<usize>,
        target: usize,
    },
    /// A cross on each of two qubits, a dot on each control, and a ring on each open control.
    Swap {
        controls: Vec<usize>,
        open_controls: Vec<usize>,
        targets: [usize; 2],
    },
    /// A box on the qubit, and a double line down to the register its bit is in.
    Measure {
        qubit: usize,
        clbit: Option<Clbit>,
    },
    Reset {
        qubit: usize,
    },
    Barrier {
        qubits: Vec<usize>,
    },
}

/// The symbol of each instruction that has one. A phase of the whole circuit has none.
pub(crate) fn get_symbols(instructions: &[Instruction], wires: &Wires) -> Vec<Symbol> {
    let mut symbols = Vec::with_capacity(instructions.len());
    for instruction in instructions {
        match instruction {
            Instruction::Gate(gate) => symbols.push(get_gate_symbol(gate)),
            Instruction::Measure { qubit, clbit } => symbols.push(Symbol::Measure {
                qubit: *qubit,
                clbit: clbit.map(|clbit| wires.get_clbit(clbit)),
            }),
            Instruction::Reset { qubit } => symbols.push(Symbol::Reset { qubit: *qubit }),
            Instruction::Barrier { qubits } => symbols.push(Symbol::Barrier {
                qubits: qubits.clone(),
            }),
            Instruction::Delay { qubits, seconds } => {
                symbols.extend(get_delay_symbols(qubits, *seconds));
            }
            // Neither is drawn on a wire.
            // A circuit with a branch is refused before it is drawn.
            Instruction::GlobalPhase { .. }
            | Instruction::SetClbit { .. }
            | Instruction::Branch(_) => {}
        }
    }
    symbols
}

/// How many columns a symbol takes.
pub(crate) fn get_width(symbol: &Symbol) -> usize {
    match symbol {
        Symbol::Gate { label, .. } => label.chars().count() + BOX_PADDING,
        Symbol::Measure {
            clbit: Some(clbit), ..
        } => MARK_WIDTH.max(clbit.place.to_string().len()),
        Symbol::Reset { .. } => RESET_TEXT.len() + 2,
        Symbol::Swap { .. } | Symbol::Measure { .. } | Symbol::Barrier { .. } => MARK_WIDTH,
    }
}

/// The wires a symbol keeps others off in its column: every wire from its topmost to its
/// lowest, as its lines cross those between. A barrier is on its own qubits alone.
pub(crate) fn get_wires_taken(symbol: &Symbol) -> Vec<usize> {
    let touched = get_wires_touched(symbol);
    if let Symbol::Barrier { .. } = symbol {
        return touched;
    }
    let top = touched.iter().copied().min().unwrap_or(0);
    let bottom = touched.iter().copied().max().unwrap_or(0);
    (top..=bottom).collect()
}

/// A delay is a box on each of its qubits, with how long it lasts.
fn get_delay_symbols(qubits: &[usize], seconds: f64) -> Vec<Symbol> {
    let label = format!("Delay({})", get_duration_text(seconds));
    let mut symbols = Vec::with_capacity(qubits.len());
    for qubit in qubits {
        symbols.push(Symbol::Gate {
            label: label.clone(),
            controls: Vec::new(),
            open_controls: Vec::new(),
            target: *qubit,
        });
    }
    symbols
}

fn get_gate_symbol(gate: &Gate) -> Symbol {
    match (gate.operation, gate.targets.as_slice()) {
        (Operation::Swap, &[first, second]) => Symbol::Swap {
            controls: gate.controls.clone(),
            open_controls: gate.open_controls.clone(),
            targets: [first, second],
        },
        _ => Symbol::Gate {
            label: get_gate_label(gate),
            controls: gate.controls.clone(),
            open_controls: gate.open_controls.clone(),
            target: gate.targets.first().copied().unwrap_or(0),
        },
    }
}

fn get_wires_touched(symbol: &Symbol) -> Vec<usize> {
    match symbol {
        Symbol::Gate {
            controls,
            open_controls,
            target,
            ..
        } => [controls.as_slice(), open_controls, &[*target]].concat(),
        Symbol::Swap {
            controls,
            open_controls,
            targets,
        } => [controls.as_slice(), open_controls, targets].concat(),
        Symbol::Measure { qubit, clbit } => match clbit {
            Some(clbit) => vec![*qubit, clbit.wire],
            None => vec![*qubit],
        },
        Symbol::Reset { qubit } => vec![*qubit],
        Symbol::Barrier { qubits } => qubits.clone(),
    }
}
