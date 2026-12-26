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

//! What an operator is expected to measure: its mean over many shots.

use std::collections::BTreeMap;

use num_complex::Complex64;
use rfqontrol_error::{Error, ErrorKind, Result};

use crate::pauli::{SparsePauliOp, Term};

/// What a state is expected to measure of an operator.
///
/// `amplitudes` has the amplitude of each value of the qubits, at the index whose bit `q` is
/// the value of qubit `q`.
pub fn get_expectation_value(amplitudes: &[Complex64], operator: &SparsePauliOp) -> Result<f64> {
    check_is_state_of(amplitudes.len(), operator.num_qubits())?;
    let mut value = 0.0;
    for term in operator.get_terms() {
        value += term.coefficient * get_mean_in_state(amplitudes, term);
    }
    Ok(value)
}

/// What the counts of a circuit give as the expected measurement of an operator: its mean
/// over the shots that were counted.
///
/// The operator is of `I` and `Z` only, since a count says what each qubit was and nothing of
/// its phase. The bit a qubit was measured into has the place of its letter: qubit 0 is the
/// last character of a key and the last letter of a Pauli string.
pub fn get_expectation_value_of_counts(
    counts: &BTreeMap<String, u64>,
    operator: &SparsePauliOp,
) -> Result<f64> {
    check_is_counted(operator)?;
    let mut shots = 0;
    let mut sums = vec![0.0; operator.get_terms().len()];
    for (key, count) in counts {
        let bits = get_bits(key, operator.num_qubits())?;
        shots += count;
        for (sum, term) in sums.iter_mut().zip(operator.get_terms()) {
            *sum += get_sign(bits, term.signs) * *count as f64;
        }
    }
    if shots == 0 {
        return Err(get_invalid("counts of no shots have no mean".to_owned()));
    }
    let mut value = 0.0;
    for (sum, term) in sums.iter().zip(operator.get_terms()) {
        value += term.coefficient * sum / shots as f64;
    }
    Ok(value)
}

/// The mean of one Pauli string in a state.
///
/// The string takes the basis state at an index to the one at `index ^ flips`, times 1 or -1
/// for the qubits at 1 among its Z and Y, times i for each Y.
fn get_mean_in_state(amplitudes: &[Complex64], term: &Term) -> f64 {
    let mut total = Complex64::ZERO;
    for (index, amplitude) in amplitudes.iter().enumerate() {
        let flipped = amplitudes[index ^ term.flips as usize];
        total += flipped.conj() * amplitude * get_sign(index as u64, term.signs);
    }
    (total * Complex64::I.powu(term.y_count)).re
}

/// 1 if an even number of the qubits a mask names are at 1, and -1 if an odd number are.
fn get_sign(bits: u64, mask: u64) -> f64 {
    if (bits & mask).count_ones() % 2 == 0 {
        1.0
    } else {
        -1.0
    }
}

/// The bits of a key as one number: its last character is bit 0. The spaces between
/// registers are passed over.
fn get_bits(key: &str, num_qubits: usize) -> Result<u64> {
    let mut bits: u64 = 0;
    let mut bit_count = 0;
    for character in key.chars() {
        let bit = match character {
            ' ' => continue,
            '0' => 0,
            '1' => 1,
            _ => {
                let message = format!("a key of counts is of 0 and 1, and not '{key}'");
                return Err(get_invalid(message));
            }
        };
        // A key with more bits than the number holds loses its first here, and is refused
        // below, since no operator is on as many qubits.
        bits = bits << 1 | bit;
        bit_count += 1;
    }
    if bit_count != num_qubits {
        let message = format!(
            "the operator is on {num_qubits} qubits, and the key '{key}' has {bit_count} bits"
        );
        return Err(get_invalid(message));
    }
    Ok(bits)
}

fn check_is_state_of(amplitude_count: usize, num_qubits: usize) -> Result<()> {
    let is_of_qubits = u32::try_from(num_qubits)
        .is_ok_and(|shift| 1_usize.checked_shl(shift) == Some(amplitude_count));
    if is_of_qubits {
        return Ok(());
    }
    let message = format!(
        "the operator is on {num_qubits} qubits, and the state has {amplitude_count} amplitudes"
    );
    Err(get_invalid(message))
}

fn check_is_counted(operator: &SparsePauliOp) -> Result<()> {
    for term in operator.get_terms() {
        if term.flips != 0 {
            let message = format!(
                "counts give the mean of I and Z only, and '{}' has an X or a Y: turn the qubit \
                 before it is measured, or ask the state",
                term.label
            );
            return Err(get_invalid(message));
        }
    }
    Ok(())
}

fn get_invalid(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
