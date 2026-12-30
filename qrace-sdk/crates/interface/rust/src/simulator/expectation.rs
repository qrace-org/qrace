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

//! What an operator is expected to measure of the state a program leaves.

use qrace_control::qasm::ast::Program;
use qrace_control::{Error, ErrorKind, Result};

use crate::evaluator::{Evaluation, Runner, evaluate, get_registers, get_size};
use crate::observables::{SparsePauliOp, get_expectation_value_of_amplitudes};
use crate::simulator::noise::{check_noise, is_quiet};
use crate::simulator::random::{Random, get_fresh_seed};
use crate::simulator::shots;
use crate::simulator::simulate::{
    SimulationOptions, check_has_one_state, check_has_shots, check_has_state, get_circuit,
    get_device, get_device_of_amplitudes, is_for_stabilizers,
};
use crate::simulator::stabilizers::{PauliString, StabilizerState};

/// What an operator is expected to measure of the state a program leaves: its mean over many
/// shots, exactly.
///
/// The program is one that [`get_statevector`](crate::simulator::get_statevector) takes, or one of
/// Clifford gates alone on up to 10,000 qubits.
pub(crate) fn get_expectation_value(program: &Program, operator: &SparsePauliOp) -> Result<f64> {
    let evaluation = evaluate(program)?;
    check_is_on_qubits(operator, get_size(&evaluation.qregs))?;
    check_has_one_state(&evaluation)?;
    if is_for_stabilizers(&evaluation, &SimulationOptions::default()) {
        let state = shots::play_clifford_gates(&evaluation);
        return Ok(get_value_of_stabilizers(&state, operator));
    }
    check_has_state(&evaluation)?;
    let state = shots::play_gates(&evaluation)?;
    get_expectation_value_of_amplitudes(state.amplitudes(), operator)
}

/// What an operator is expected to measure of the state that a program leaves on noisy qubits: the
/// mean of what each shot of the options leaves, which is as close as the shots are many.
///
/// The program may measure and reset as it goes. What it leaves is then the state after that.
pub(crate) fn estimate_expectation_value(
    program: &Program,
    operator: &SparsePauliOp,
    options: &SimulationOptions,
) -> Result<f64> {
    check_has_shots(options.shots)?;
    check_noise(&options.noise)?;
    let registers = get_registers(program)?;
    check_is_on_qubits(operator, get_size(&registers.qregs))?;
    let random = Random::new(options.seed.unwrap_or_else(get_fresh_seed));
    match get_circuit(program, options)? {
        Some(circuit) => estimate_for_circuit(&circuit, operator, options, random),
        None => estimate_for_program(program, operator, options, random),
    }
}

fn estimate_for_circuit(
    circuit: &Evaluation,
    operator: &SparsePauliOp,
    options: &SimulationOptions,
    random: Random,
) -> Result<f64> {
    let is_every_shot_alike = is_quiet(&options.noise) && check_has_one_state(circuit).is_ok();
    let shots = if is_every_shot_alike {
        1
    } else {
        options.shots
    };
    let mut device = get_device(circuit, options, random)?;
    let mut total = 0.0;
    for _ in 0..shots {
        device.clear();
        shots::run_shot(&mut device, circuit);
        total += device.read_operator(operator)?;
    }
    Ok(total / shots as f64)
}

/// Does as [`estimate_for_circuit`] for a program whose gates depend on what it measures.
fn estimate_for_program(
    program: &Program,
    operator: &SparsePauliOp,
    options: &SimulationOptions,
    random: Random,
) -> Result<f64> {
    let runner = Runner::new(program)?;
    let mut device = get_device_of_amplitudes(&get_registers(program)?.qregs, options, random)?;
    let mut total = 0.0;
    for _ in 0..options.shots {
        device.clear();
        runner.run(&mut device)?;
        total += device.read_operator(operator)?;
    }
    Ok(total / options.shots as f64)
}

/// Refuses an operator that is not on the qubits of the circuit, every one of them.
pub(crate) fn check_is_on_qubits(operator: &SparsePauliOp, num_qubits: usize) -> Result<()> {
    if operator.num_qubits() == num_qubits {
        return Ok(());
    }
    let message = format!(
        "the operator is on {} qubits, and the circuit on {num_qubits}",
        operator.num_qubits()
    );
    Err(Error::new(ErrorKind::InvalidInput, message))
}

/// The mean of an operator in a state that Clifford gates leave.
pub(crate) fn get_value_of_stabilizers(state: &StabilizerState, operator: &SparsePauliOp) -> f64 {
    let mut value = 0.0;
    for (label, coefficient) in operator.to_list() {
        value += coefficient * state.get_mean(&PauliString::from_label(&label));
    }
    value
}
