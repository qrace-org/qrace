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

//! Sums and products of the numbers that registers of qubits hold.

use alqontrol_circuit::QuantumCircuit;
use rfqontrol_error::{Error, ErrorKind, Result};

/// The names of the registers: the two numbers, what comes out, and a qubit to work with.
const FIRST_NAME: &str = "a";
const SECOND_NAME: &str = "b";
const CARRY_NAME: &str = "carry";
const PRODUCT_NAME: &str = "product";
const HELPER_NAME: &str = "helper";
/// The most qubits of a number that is added. The gates grow as their count.
const MAX_ADDER_QUBITS: usize = 10_000;
/// The most qubits of a number that is multiplied. The gates grow as their square.
const MAX_MULTIPLIER_QUBITS: usize = 128;

/// Adds a number to another: `b` becomes `a + b`, and `a` stays.
///
/// The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
/// `carry`, one qubit that is flipped where the sum is too large for `b`, and `helper`, one
/// qubit that has to be 0 and is 0 again after. The [`inverse`](QuantumCircuit::inverse) of it
/// subtracts.
pub fn adder(num_state_qubits: usize) -> Result<QuantumCircuit> {
    check_size(num_state_qubits, MAX_ADDER_QUBITS)?;
    let mut circuit = QuantumCircuit::new(0, 0)?;
    circuit.add_quantum_register(num_state_qubits, FIRST_NAME)?;
    circuit.add_quantum_register(num_state_qubits, SECOND_NAME)?;
    circuit.add_quantum_register(1, CARRY_NAME)?;
    circuit.add_quantum_register(1, HELPER_NAME)?;

    let get_a = |bit: usize| bit;
    let get_b = |bit: usize| num_state_qubits + bit;
    let carry_out = 2 * num_state_qubits;
    let helper = carry_out + 1;
    // The carry into each bit is kept in `a` of the bit before, and into the first in `helper`.
    let get_carry_in = |bit: usize| if bit == 0 { helper } else { get_a(bit - 1) };
    for bit in 0..num_state_qubits {
        carry(&mut circuit, get_carry_in(bit), get_b(bit), get_a(bit))?;
    }
    circuit.cx(get_a(num_state_qubits - 1), carry_out)?;
    for bit in (0..num_state_qubits).rev() {
        uncarry_and_add(&mut circuit, get_carry_in(bit), get_b(bit), get_a(bit))?;
    }
    Ok(circuit)
}

/// Multiplies two numbers: `product` becomes `a * b`, and `a` and `b` stay.
///
/// The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
/// `product`, twice as long, and `helper`, one qubit. The last two have to be 0, and `helper`
/// is 0 again after.
pub fn multiplier(num_state_qubits: usize) -> Result<QuantumCircuit> {
    check_size(num_state_qubits, MAX_MULTIPLIER_QUBITS)?;
    let mut circuit = QuantumCircuit::new(0, 0)?;
    circuit.add_quantum_register(num_state_qubits, FIRST_NAME)?;
    circuit.add_quantum_register(num_state_qubits, SECOND_NAME)?;
    circuit.add_quantum_register(2 * num_state_qubits, PRODUCT_NAME)?;
    circuit.add_quantum_register(1, HELPER_NAME)?;

    // As on paper: `b`, moved up by a place for each bit of `a`, is added where that bit is 1.
    let add_if = adder(num_state_qubits)?.control(1)?;
    for bit in 0..num_state_qubits {
        let first_place = 2 * num_state_qubits + bit;
        let mut qubits = vec![bit];
        qubits.extend(num_state_qubits..2 * num_state_qubits);
        qubits.extend(first_place..=first_place + num_state_qubits);
        qubits.push(4 * num_state_qubits);
        circuit = circuit.compose(&add_if, &qubits, &[])?;
    }
    Ok(circuit)
}

fn check_size(num_state_qubits: usize, most: usize) -> Result<()> {
    if num_state_qubits == 0 {
        let message = "a number has 1 qubit or more";
        return Err(Error::new(ErrorKind::InvalidInput, message));
    }
    if num_state_qubits > most {
        let message = format!("a number has at most {most} qubits here, not {num_state_qubits}");
        return Err(Error::new(ErrorKind::Unsupported, message));
    }
    Ok(())
}

/// Makes `a` the carry out of a bit: 1 where two or more of the three are.
fn carry(circuit: &mut QuantumCircuit, carry_in: usize, b: usize, a: usize) -> Result<()> {
    circuit.cx(a, b)?;
    circuit.cx(a, carry_in)?;
    circuit.ccx(carry_in, b, a)
}

/// Undoes [`carry`], but for `b`, which becomes the bit of the sum.
fn uncarry_and_add(
    circuit: &mut QuantumCircuit,
    carry_in: usize,
    b: usize,
    a: usize,
) -> Result<()> {
    circuit.ccx(carry_in, b, a)?;
    circuit.cx(a, carry_in)?;
    circuit.cx(carry_in, b)
}
