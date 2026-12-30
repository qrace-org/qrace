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

//! Circuits with parameters, which an algorithm such as VQE varies until what they measure is
//! the least. They are written as OpenQASM 3, whose inputs are the parameters.

use qrace_control::{Error, ErrorKind, Result};

use crate::algorithms::program::get_circuit;
use crate::circuit::QuantumCircuit;
use crate::observables::SparsePauliOp;

/// The most gates an ansatz is written with.
const MAX_GATES: usize = 100_000;

/// Which qubits a layer of an ansatz ties together, each pair with a `cx`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Entanglement {
    /// Each qubit with the next, the first pair first.
    Linear,
    /// Each qubit with the next, the last pair first. It gives the same as `Full`, with fewer
    /// gates.
    #[default]
    ReverseLinear,
    /// The last qubit with the first, and then as `Linear`.
    Circular,
    /// Each qubit with every one after it.
    Full,
}

/// An ansatz of `ry` on each qubit, `reps` times followed by a layer of `cx` and `ry` again. It
/// has real amplitudes only.
///
/// Its parameters are `theta_0`, `theta_1` and on, in the order of the gates: `reps + 1` for
/// each qubit.
pub fn real_amplitudes(
    num_qubits: usize,
    entanglement: Entanglement,
    reps: usize,
) -> Result<QuantumCircuit> {
    get_layered_ansatz(num_qubits, &["ry"], entanglement, reps)
}

/// An ansatz as [`real_amplitudes`], with an `rz` on each qubit after each layer of `ry`: `2 *
/// (reps + 1)` parameters for each qubit.
pub fn efficient_su2(
    num_qubits: usize,
    entanglement: Entanglement,
    reps: usize,
) -> Result<QuantumCircuit> {
    get_layered_ansatz(num_qubits, &["ry", "rz"], entanglement, reps)
}

/// The ansatz of QAOA: every value alike, and then `reps` times the evolution under the cost,
/// `e^(-i·gamma·C)`, and an `rx(2·beta)` on each qubit.
///
/// It is for a cost to make the least. Its parameters are `beta_0`, `beta_1` and on, and then
/// `gamma_0` and on. Strings of the cost that do not commute are done one after the other.
pub fn qaoa_ansatz(cost_operator: &SparsePauliOp, reps: usize) -> Result<QuantumCircuit> {
    let cost_terms = cost_operator.to_list();
    let num_qubits = cost_terms.first().map_or(0, |(label, _)| label.len());
    check_qubits(num_qubits)?;
    let gates_a_layer = count_cost_gates(&cost_terms) + num_qubits;
    check_gates(
        gates_a_layer
            .saturating_mul(reps)
            .saturating_add(num_qubits),
    )?;

    let mut program = String::new();
    program.push_str(&declare_inputs("beta", reps));
    program.push_str(&declare_inputs("gamma", reps));
    program.push_str(&format!("qubit[{num_qubits}] q;\nh q;\n"));
    for layer in 0..reps {
        for (label, coefficient) in &cost_terms {
            program.push_str(&evolve(label, *coefficient, &format!("gamma_{layer}"))?);
        }
        program.push_str(&format!("rx(2 * beta_{layer}) q;\n"));
    }
    get_circuit(&program)
}

/// An ansatz that starts and ends with a layer of rotations, one gate of each name on each
/// qubit, and ties the qubits between two of them.
fn get_layered_ansatz(
    num_qubits: usize,
    rotations: &[&str],
    entanglement: Entanglement,
    reps: usize,
) -> Result<QuantumCircuit> {
    check_qubits(num_qubits)?;
    let num_layers = reps.saturating_add(1);
    let num_parameters = (num_qubits * rotations.len()).saturating_mul(num_layers);
    let num_ties = count_pairs(num_qubits, entanglement).saturating_mul(reps);
    check_gates(num_parameters.saturating_add(num_ties))?;

    let mut program = String::new();
    program.push_str(&declare_inputs("theta", num_parameters));
    program.push_str(&format!("qubit[{num_qubits}] q;\n"));
    let mut parameter = 0;
    for layer in 0..num_layers {
        if layer > 0 {
            for (control, target) in get_pairs(num_qubits, entanglement) {
                program.push_str(&format!("cx q[{control}], q[{target}];\n"));
            }
        }
        for gate in rotations {
            for qubit in 0..num_qubits {
                program.push_str(&format!("{gate}(theta_{parameter}) q[{qubit}];\n"));
                parameter += 1;
            }
        }
    }
    get_circuit(&program)
}

fn check_qubits(num_qubits: usize) -> Result<()> {
    if num_qubits == 0 {
        let message = "an ansatz is on 1 qubit or more";
        return Err(Error::new(ErrorKind::InvalidInput, message));
    }
    check_gates(num_qubits)
}

fn check_gates(count: usize) -> Result<()> {
    if count <= MAX_GATES {
        return Ok(());
    }
    let message = format!("an ansatz has at most {MAX_GATES} gates, and this one would have more");
    Err(Error::new(ErrorKind::Unsupported, message))
}

/// How many gates [`evolve`] writes for all the strings of a cost.
fn count_cost_gates(cost_terms: &[(String, f64)]) -> usize {
    let mut count = 0;
    for (label, _) in cost_terms {
        let count_of = |letter: char| label.chars().filter(|other| *other == letter).count();
        let num_turns = 2 * count_of('X') + 4 * count_of('Y');
        let num_tied = label.len() - count_of('I');
        count += num_turns + 2 * num_tied.saturating_sub(1) + 1;
    }
    count
}

fn declare_inputs(name: &str, count: usize) -> String {
    let mut declarations = String::new();
    for number in 0..count {
        declarations.push_str(&format!("input float {name}_{number};\n"));
    }
    declarations
}

/// The gates of `e^(-i·time·coefficient·P)` for a Pauli string `P`. Each qubit's axis is turned
/// to Z, the parity of the qubits is put on the last of them, and that one is turned about Z.
fn evolve(label: &str, coefficient: f64, time: &str) -> Result<String> {
    let mut turns = String::new();
    let mut turns_back = String::new();
    let mut qubits = Vec::new();
    for (qubit, letter) in label.chars().rev().enumerate() {
        match letter {
            'I' => continue,
            'Z' => {}
            'X' => {
                turns.push_str(&format!("h q[{qubit}];\n"));
                turns_back.push_str(&format!("h q[{qubit}];\n"));
            }
            'Y' => {
                turns.push_str(&format!("sdg q[{qubit}];\nh q[{qubit}];\n"));
                turns_back.push_str(&format!("h q[{qubit}];\ns q[{qubit}];\n"));
            }
            _ => {
                let message = format!("a Pauli string is of I, X, Y and Z, unlike '{label}'");
                return Err(Error::new(ErrorKind::InvalidInput, message));
            }
        }
        qubits.push(qubit);
    }
    let Some(last) = qubits.last() else {
        return Ok(format!("gphase(-({coefficient:?}) * {time});\n"));
    };
    let mut ties = Vec::new();
    for pair in qubits.windows(2) {
        ties.push(format!("cx q[{}], q[{}];\n", pair[0], pair[1]));
    }
    let gather = ties.concat();
    ties.reverse();
    let scatter = ties.concat();
    let turn = format!("rz(2 * ({coefficient:?}) * {time}) q[{last}];\n");
    Ok([turns, gather, turn, scatter, turns_back].concat())
}

/// How many pairs [`get_pairs`] gives.
fn count_pairs(num_qubits: usize, entanglement: Entanglement) -> usize {
    match entanglement {
        Entanglement::Full => num_qubits * (num_qubits - 1) / 2,
        Entanglement::Circular if num_qubits > 2 => num_qubits,
        Entanglement::Linear | Entanglement::ReverseLinear | Entanglement::Circular => {
            num_qubits - 1
        }
    }
}

/// The pairs of qubits that a layer ties, in the order it does.
fn get_pairs(num_qubits: usize, entanglement: Entanglement) -> Vec<(usize, usize)> {
    let neighbours = (1..num_qubits).map(|qubit| (qubit - 1, qubit));
    match entanglement {
        Entanglement::Linear => neighbours.collect(),
        Entanglement::ReverseLinear => neighbours.rev().collect(),
        Entanglement::Circular => {
            let mut pairs = Vec::new();
            // The last of two qubits is tied to the first already.
            if num_qubits > 2 {
                pairs.push((num_qubits - 1, 0));
            }
            pairs.extend(neighbours);
            pairs
        }
        Entanglement::Full => {
            let mut pairs = Vec::new();
            for first in 0..num_qubits {
                for second in first + 1..num_qubits {
                    pairs.push((first, second));
                }
            }
            pairs
        }
    }
}
