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

//! The quantum Fourier transform.

use std::f64::consts::PI;

use qrace_control_error::{Error, ErrorKind, Result};
use qrace_sdk_circuit::QuantumCircuit;

/// The gates of a transform grow as the square of its qubits: these have half a million.
const MAX_QUBITS: usize = 1024;

/// The Fourier transform of a state of `num_qubits` qubits: the amplitude of each number `y`
/// becomes the sum of `e^(2πi·x·y/N)/√N` times the amplitude of `x`, over all `N` numbers `x`.
/// Qubit 0 is the lowest bit of a number. Its [`inverse`](QuantumCircuit::inverse) undoes it.
pub fn qft(num_qubits: usize) -> Result<QuantumCircuit> {
    check_size(num_qubits)?;
    let mut circuit = QuantumCircuit::new(num_qubits, 0)?;
    for target in (0..num_qubits).rev() {
        circuit.h(target)?;
        turn_by_lower_qubits(&mut circuit, target)?;
    }
    reverse_qubits(&mut circuit)?;
    Ok(circuit)
}

fn check_size(num_qubits: usize) -> Result<()> {
    if num_qubits <= MAX_QUBITS {
        return Ok(());
    }
    let message =
        format!("a Fourier transform is of at most {MAX_QUBITS} qubits, not {num_qubits}");
    Err(Error::new(ErrorKind::Unsupported, message))
}

/// Turns the phase of a qubit by a quarter if the qubit below it is 1, by an eighth if the one
/// below that is, and so on.
fn turn_by_lower_qubits(circuit: &mut QuantumCircuit, target: usize) -> Result<()> {
    let mut angle = PI / 2.0;
    for control in (0..target).rev() {
        circuit.cp(angle, control, target)?;
        angle /= 2.0;
    }
    Ok(())
}

/// Swaps the first qubit with the last, the second with the one before the last, and so on.
fn reverse_qubits(circuit: &mut QuantumCircuit) -> Result<()> {
    let num_qubits = circuit.num_qubits();
    for qubit in 0..num_qubits / 2 {
        circuit.swap(qubit, num_qubits - 1 - qubit)?;
    }
    Ok(())
}
