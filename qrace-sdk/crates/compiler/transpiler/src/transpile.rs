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

//! The transpiler as a caller uses it.

use alqontrol_circuit::{QuantumCircuit, Register};
use alqontrol_evaluator::Evaluation;
use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_qasm::ast::{Program, StatementKind};

use crate::basis::{choose_basis, write_in_basis};
use crate::couplings::{Couplings, UNREACHABLE};
use crate::layout::choose_layout;
use crate::merging::merge_blocks;
use crate::opening::open_gates;
use crate::resetting::reset_used_qubits;
use crate::routing::route;
use crate::step::get_pairs;
use crate::target::Target;

const HIGHEST_LEVEL: u8 = 3;

/// How a circuit is fitted to a target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranspileOptions {
    /// How much is done to make the circuit short, from 0 to 3:
    ///
    /// - 0: each gate is rewritten by itself, and qubit `n` starts on the `n`th of the target;
    /// - 1: qubits start where few swaps are needed, and gates on one qubit are merged;
    /// - 2: what two qubits do in a row is rewritten with the fewest gates between them;
    /// - 3: more places to start on are tried.
    pub optimization_level: u8,
    /// The qubit of the target that each qubit of the circuit starts on. Chosen if it is not
    /// given.
    pub initial_layout: Option<Vec<usize>>,
    /// Whether the circuit starts by resetting the qubits it uses. A simulation starts with
    /// them at 0, and a device with them as its last shot left them.
    pub should_reset_qubits: bool,
}

impl Default for TranspileOptions {
    fn default() -> Self {
        Self {
            optimization_level: 2,
            initial_layout: None,
            should_reset_qubits: true,
        }
    }
}

/// A circuit fitted to a target, and where its qubits are.
#[derive(Debug, Clone, PartialEq)]
pub struct FittedCircuit {
    /// The circuit on the qubits of the target, which it names as hardware qubits: `$3`.
    pub circuit: QuantumCircuit,
    /// The qubit of the target that each qubit of the circuit starts on.
    pub initial_layout: Vec<usize>,
    /// The qubit of the target that each qubit of the circuit is on at the end. It differs
    /// where a qubit was swapped to meet another.
    pub final_layout: Vec<usize>,
}

/// A circuit that does what `circuit` does, but for a phase of the whole state, with the gates
/// of `target` only, on qubits it couples. The same circuit always gives the same one.
///
/// The bits keep their names. Loops, variables and gate definitions are gone, and parameters
/// must have values. A circuit whose gates depend on what it measures is refused, and so is one
/// with calibrations, whose gates mean something else than the target's.
pub fn transpile(
    circuit: &QuantumCircuit,
    target: &Target,
    options: &TranspileOptions,
) -> Result<FittedCircuit> {
    let level = options.optimization_level;
    check_level(level)?;
    check_fits(circuit.num_qubits(), target)?;
    check_has_no_calibration(circuit.get_program())?;
    let basis = choose_basis(&target.basis_gates)?;
    let couplings = Couplings::new(target)?;

    let evaluation = circuit.evaluate()?;
    let mut steps = open_gates(&evaluation.instructions)?;
    if level >= 2 {
        steps = merge_blocks(steps, circuit.num_qubits());
    }

    let pairs = get_pairs(&steps);
    let initial_layout = match &options.initial_layout {
        Some(layout) => {
            check_layout(layout, circuit.num_qubits(), target)?;
            layout.clone()
        }
        None => get_layout(&pairs, circuit.num_qubits(), target, &couplings, level)?,
    };
    check_can_meet(&pairs, &initial_layout, &couplings)?;

    let num_places = couplings.neighbors.len();
    let routing = route(&steps, &pairs, &initial_layout, &couplings);
    let mut steps = routing.steps;
    if level >= 2 {
        steps = merge_blocks(steps, num_places);
    }
    let mut instructions = write_in_basis(&steps, basis, num_places, level >= 1)?;
    if options.should_reset_qubits {
        instructions = reset_used_qubits(instructions);
    }

    let fitted = Evaluation {
        qregs: get_hardware_qubits(num_places),
        cregs: evaluation.cregs,
        instructions,
    };
    Ok(FittedCircuit {
        circuit: QuantumCircuit::from_evaluation(&fitted)?,
        initial_layout,
        final_layout: routing.places,
    })
}

fn check_level(level: u8) -> Result<()> {
    if level <= HIGHEST_LEVEL {
        return Ok(());
    }
    let message = format!("an optimization level is 0 to {HIGHEST_LEVEL}, and is given as {level}");
    Err(get_invalid(message))
}

fn check_fits(num_qubits: usize, target: &Target) -> Result<()> {
    if num_qubits <= target.qubits.len() {
        return Ok(());
    }
    let message = format!(
        "the circuit has {num_qubits} qubits, and the target {}",
        target.qubits.len()
    );
    Err(get_invalid(message))
}

fn check_has_no_calibration(program: &Program) -> Result<()> {
    for statement in &program.statements {
        if matches!(
            statement.kind,
            StatementKind::CalibrationStatement { .. }
                | StatementKind::CalibrationDefinition { .. }
        ) {
            let message = "a circuit with 'cal' or 'defcal' is not fitted to a target: its gates \
                           are the pulses it gives them";
            return Err(Error::new(ErrorKind::Unsupported, message));
        }
    }
    Ok(())
}

fn check_layout(layout: &[usize], num_qubits: usize, target: &Target) -> Result<()> {
    if layout.len() != num_qubits {
        let message = format!(
            "the initial layout places {} qubits, and the circuit has {num_qubits}",
            layout.len()
        );
        return Err(get_invalid(message));
    }
    for (qubit, place) in layout.iter().enumerate() {
        if !target.qubits.contains(place) {
            let message = format!("the initial layout uses qubit {place}, which the target lacks");
            return Err(get_invalid(message));
        }
        if layout[..qubit].contains(place) {
            let message = format!("the initial layout uses qubit {place} twice");
            return Err(get_invalid(message));
        }
    }
    Ok(())
}

/// The place that each qubit starts on for a level.
fn get_layout(
    pairs: &[(usize, usize)],
    num_qubits: usize,
    target: &Target,
    couplings: &Couplings,
    level: u8,
) -> Result<Vec<usize>> {
    let num_trials = match level {
        0 => return Ok(target.qubits[..num_qubits].to_vec()),
        1 => 1,
        2 => 8,
        _ => 64,
    };
    match choose_layout(pairs, num_qubits, &target.qubits, couplings, num_trials) {
        Some(layout) => Ok(layout),
        None => Err(get_invalid(
            "no places are found on the target for the qubits of the circuit that couplings join \
             where they meet",
        )),
    }
}

/// Refuses a layout with two qubits that meet where no couplings join them.
fn check_can_meet(pairs: &[(usize, usize)], layout: &[usize], couplings: &Couplings) -> Result<()> {
    for (qubit1, qubit2) in pairs {
        let (place1, place2) = (layout[*qubit1], layout[*qubit2]);
        if couplings.distances[place1][place2] == UNREACHABLE {
            let message = format!(
                "qubits {qubit1} and {qubit2} of the circuit meet, and no couplings of the \
                 target join qubits {place1} and {place2}, which they start on"
            );
            return Err(get_invalid(message));
        }
    }
    Ok(())
}

/// `$0` and up, each a register of its own.
fn get_hardware_qubits(count: usize) -> Vec<Register> {
    let mut registers = Vec::with_capacity(count);
    for number in 0..count {
        registers.push(Register {
            name: format!("${number}"),
            size: 1,
            is_indexed: false,
        });
    }
    registers
}

fn get_invalid(message: impl Into<String>) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
