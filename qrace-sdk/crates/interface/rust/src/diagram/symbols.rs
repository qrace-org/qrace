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

//! What is drawn for each instruction, and on which wires.

use crate::evaluator::{Branch, Gate, Instruction, Operation};

use crate::diagram::conditions::get_condition_text;
use crate::diagram::labels::{get_duration_text, get_gate_label};
use crate::diagram::wires::{Clbit, Wires};

/// The narrowest a symbol is: a mark with a piece of wire on each side.
const MARK_WIDTH: usize = 3;
/// The sides and the spaces of a box around its label: `┤ H ├`.
const BOX_PADDING: usize = 4;
pub(crate) const RESET_TEXT: &str = "|0>";
/// The label of the gate that, controlled, is drawn as ⊕.
const X_LABEL: &str = "X";

/// What sort of gate a box is of, which is what its colour says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GateKind {
    Hadamard,
    /// `x`, `y`, `z` and `id`.
    Pauli,
    /// A turn about the z axis, as `s`, `t`, `p` and `rz` are.
    Phase,
    /// Any other turn, as `sx`, `rx` and `U` are.
    Rotation,
    Delay,
}

/// What is drawn for one instruction. A qubit is the wire of its number.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Symbol {
    /// A box on the target, a dot on each control, and a ring on each open control.
    Gate {
        label: String,
        kind: GateKind,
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
    /// A box over the qubits of an `if`, from the topmost to the lowest: one where it starts,
    /// with a line down to the registers it reads, one before its `else`, and one at its end.
    Branch {
        label: String,
        top: usize,
        bottom: usize,
        registers: Vec<usize>,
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
            Instruction::Branch(branch) => symbols.extend(get_branch_symbols(branch, wires)),
            // Neither is drawn on a wire.
            Instruction::GlobalPhase { .. } | Instruction::SetClbit { .. } => {}
        }
    }
    symbols
}

/// How many columns a symbol takes.
pub(crate) fn get_width(symbol: &Symbol) -> usize {
    match symbol {
        Symbol::Gate { label, .. } | Symbol::Branch { label, .. } => {
            label.chars().count() + BOX_PADDING
        }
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

/// A controlled X has ⊕ on its target, as a textbook draws it, and not a box.
pub(crate) fn is_target_mark(symbol: &Symbol) -> bool {
    match symbol {
        Symbol::Gate {
            label,
            controls,
            open_controls,
            ..
        } => label == X_LABEL && !(controls.is_empty() && open_controls.is_empty()),
        _ => false,
    }
}

/// The first and the last of each run of numbers that follow one another: `[0, 1, 3]` is the
/// runs `(0, 1)` and `(3, 3)`.
pub(crate) fn get_runs(numbers: &[usize]) -> Vec<(usize, usize)> {
    let mut sorted = numbers.to_vec();
    sorted.sort_unstable();
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for number in sorted {
        match runs.last_mut() {
            Some((_, last)) if *last + 1 >= number => *last = number,
            _ => runs.push((number, number)),
        }
    }
    runs
}

/// A delay is a box on each of its qubits, with how long it lasts.
fn get_delay_symbols(qubits: &[usize], seconds: f64) -> Vec<Symbol> {
    let label = format!("Delay({})", get_duration_text(seconds));
    let mut symbols = Vec::with_capacity(qubits.len());
    for qubit in qubits {
        symbols.push(Symbol::Gate {
            label: label.clone(),
            kind: GateKind::Delay,
            controls: Vec::new(),
            open_controls: Vec::new(),
            target: *qubit,
        });
    }
    symbols
}

/// What is done on each side of an `if`, between the boxes that mark it. An `if` that does
/// nothing to a qubit has no symbol.
fn get_branch_symbols(branch: &Branch, wires: &Wires) -> Vec<Symbol> {
    let if_symbols = get_symbols(&branch.if_block, wires);
    let else_symbols = get_symbols(&branch.else_block, wires);
    let Some((top, bottom)) = get_qubit_range(&[&if_symbols, &else_symbols], wires) else {
        return Vec::new();
    };
    let get_mark = |label: String, registers: Vec<usize>| Symbol::Branch {
        label,
        top,
        bottom,
        registers,
    };
    let condition = get_condition_text(&branch.condition, wires);
    let registers = get_registers(&branch.condition.clbits, wires);
    let mut symbols = vec![get_mark(format!("If {condition}"), registers)];
    symbols.extend(if_symbols);
    if !else_symbols.is_empty() {
        symbols.push(get_mark("Else".to_owned(), Vec::new()));
        symbols.extend(else_symbols);
    }
    symbols.push(get_mark("End".to_owned(), Vec::new()));
    symbols
}

/// The topmost and the lowest qubit that some symbols are on, if they are on any.
fn get_qubit_range(blocks: &[&[Symbol]], wires: &Wires) -> Option<(usize, usize)> {
    let mut qubits = Vec::new();
    for symbol in blocks.iter().copied().flatten() {
        qubits.extend(get_wires_touched(symbol));
    }
    qubits.retain(|wire| wires.is_qubit(*wire));
    let top = qubits.iter().min()?;
    let bottom = qubits.iter().max()?;
    Some((*top, *bottom))
}

/// The wire of each register that has one of the bits, from the topmost down.
fn get_registers(clbits: &[usize], wires: &Wires) -> Vec<usize> {
    let mut registers = Vec::with_capacity(clbits.len());
    for clbit in clbits {
        registers.push(wires.get_clbit(*clbit).wire);
    }
    registers.sort_unstable();
    registers.dedup();
    registers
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
            kind: get_gate_kind(&gate.base),
            controls: gate.controls.clone(),
            open_controls: gate.open_controls.clone(),
            target: gate.targets.first().copied().unwrap_or(0),
        },
    }
}

/// The kind of a gate by its name. Under `inv` and `pow` it keeps its kind: `U_dg` and `x^0.5`.
fn get_gate_kind(base: &str) -> GateKind {
    let name = base.split(['_', '^']).next().unwrap_or(base);
    match name {
        "h" => GateKind::Hadamard,
        "x" | "y" | "z" | "id" => GateKind::Pauli,
        "s" | "sdg" | "t" | "tdg" | "p" | "u1" | "rz" => GateKind::Phase,
        _ => GateKind::Rotation,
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
        Symbol::Branch {
            top,
            bottom,
            registers,
            ..
        } => [&[*top, *bottom], registers.as_slice()].concat(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_that_follow_one_another_are_one_run() {
        assert_eq!(get_runs(&[3, 0, 1]), [(0, 1), (3, 3)]);
        assert_eq!(get_runs(&[2, 2, 3, 4]), [(2, 4)]);
        assert_eq!(get_runs(&[]), []);
    }

    #[test]
    fn a_gate_under_modifiers_keeps_its_kind() {
        let cases = [
            ("h", GateKind::Hadamard),
            ("x^0.5", GateKind::Pauli),
            ("sdg", GateKind::Phase),
            ("rz", GateKind::Phase),
            ("sx", GateKind::Rotation),
            ("U_dg", GateKind::Rotation),
        ];

        for (base, kind) in cases {
            assert_eq!(get_gate_kind(base), kind, "{base}");
        }
    }
}
