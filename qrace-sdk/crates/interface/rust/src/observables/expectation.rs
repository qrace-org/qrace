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

//! What an operator is expected to measure: its mean over many shots.

use std::collections::BTreeMap;

use num_complex::Complex64;
use qrace_control::{Error, ErrorKind, Result};

use crate::observables::pauli::{BITS_PER_WORD, SparsePauliOp, Term};

/// What a state is expected to measure of an operator.
///
/// `amplitudes` has the amplitude of each value of the qubits, at the index whose bit `q` is
/// the value of qubit `q`.
pub(crate) fn get_expectation_value_of_amplitudes(
    amplitudes: &[Complex64],
    operator: &SparsePauliOp,
) -> Result<f64> {
    check_is_state_of(amplitudes.len(), operator.num_qubits())?;
    let mut value = 0.0;
    for term in operator.get_terms() {
        value += term.coefficient * get_mean_in_state(amplitudes, term);
    }
    Ok(value)
}

/// What an operator makes of a state: the sum of what its strings do. It is no state itself, as
/// its length is not 1.
pub(crate) fn apply_operator(
    amplitudes: &[Complex64],
    operator: &SparsePauliOp,
) -> Result<Vec<Complex64>> {
    check_is_state_of(amplitudes.len(), operator.num_qubits())?;
    let mut applied = vec![Complex64::ZERO; amplitudes.len()];
    for term in operator.get_terms() {
        let factor = term.coefficient * Complex64::I.powu(term.y_count);
        let (flips, signs) = get_masks(term);
        for (index, amplitude) in amplitudes.iter().enumerate() {
            let sign = get_sign(index as u64, signs);
            applied[index ^ flips] += factor * sign * amplitude;
        }
    }
    Ok(applied)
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
    let outcomes = get_outcomes(counts, operator.num_qubits())?;
    let shots = count_shots(&outcomes);
    if shots == 0.0 {
        return Err(get_invalid("counts of no shots have no mean".to_owned()));
    }
    let mut value = 0.0;
    for term in operator.get_terms() {
        value += term.coefficient * sum_signs(&outcomes, &term.signs) / shots;
    }
    Ok(value)
}

/// The mean of one Pauli string in a state.
///
/// The string takes the basis state at an index to the one at `index ^ flips`, times 1 or -1
/// for the qubits at 1 among its Z and Y, times i for each Y.
fn get_mean_in_state(amplitudes: &[Complex64], term: &Term) -> f64 {
    let (flips, signs) = get_masks(term);
    let mut total = Complex64::ZERO;
    for (index, amplitude) in amplitudes.iter().enumerate() {
        let flipped = amplitudes[index ^ flips];
        total += flipped.conj() * amplitude * get_sign(index as u64, signs);
    }
    (total * Complex64::I.powu(term.y_count)).re
}

/// The bits a string flips in an index of a state, and those that change the sign. No state
/// has 64 qubits, so they are in the first number of each.
fn get_masks(term: &Term) -> (usize, u64) {
    (term.flips[0] as usize, term.signs[0])
}

/// What the qubits were, as bits that are 64 to a number, and how many shots found them so.
struct Outcome {
    bits: Vec<u64>,
    count: u64,
}

fn get_outcomes(counts: &BTreeMap<String, u64>, num_qubits: usize) -> Result<Vec<Outcome>> {
    let mut outcomes = Vec::with_capacity(counts.len());
    for (key, count) in counts {
        let bits = get_bits(key, num_qubits)?;
        outcomes.push(Outcome {
            bits,
            count: *count,
        });
    }
    Ok(outcomes)
}

/// How many shots were counted. A sum of large counts does not fit in a `u64`.
fn count_shots(outcomes: &[Outcome]) -> f64 {
    let mut shots = 0.0;
    for outcome in outcomes {
        shots += outcome.count as f64;
    }
    shots
}

/// The shots a string of `I` and `Z` is 1 in, less those it is -1 in.
fn sum_signs(outcomes: &[Outcome], signs: &[u64]) -> f64 {
    let mut sum = 0.0;
    for outcome in outcomes {
        let mut sign = 1.0;
        for (bits, mask) in outcome.bits.iter().zip(signs) {
            sign *= get_sign(*bits, *mask);
        }
        sum += sign * outcome.count as f64;
    }
    sum
}

/// 1 if an even number of the qubits a mask names are at 1, and -1 if an odd number are.
fn get_sign(bits: u64, mask: u64) -> f64 {
    if (bits & mask).count_ones().is_multiple_of(2) {
        1.0
    } else {
        -1.0
    }
}

/// The bits of a key, 64 to a number: its last character is bit 0. The spaces between
/// registers are passed over.
fn get_bits(key: &str, num_qubits: usize) -> Result<Vec<u64>> {
    let mut bits = vec![0; num_qubits.div_ceil(BITS_PER_WORD)];
    let mut bit_count = 0;
    for character in key.chars().rev() {
        match character {
            ' ' => continue,
            '0' => {}
            // A key that is too long is refused below.
            '1' if bit_count >= num_qubits => {}
            '1' => bits[bit_count / BITS_PER_WORD] |= 1 << (bit_count % BITS_PER_WORD),
            _ => {
                let message = format!("a key of counts is of 0 and 1, and not '{key}'");
                return Err(get_invalid(message));
            }
        }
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
    if count_amplitudes(num_qubits) == Some(amplitude_count) {
        return Ok(());
    }
    let message = format!(
        "the operator is on {num_qubits} qubits, and the state has {amplitude_count} amplitudes"
    );
    Err(get_invalid(message))
}

fn check_is_counted(operator: &SparsePauliOp) -> Result<()> {
    for term in operator.get_terms() {
        if term.flips.iter().any(|word| *word != 0) {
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

/// How many amplitudes a state of some qubits has. None if a `usize` cannot count them.
fn count_amplitudes(num_qubits: usize) -> Option<usize> {
    let shift = u32::try_from(num_qubits).ok()?;
    1_usize.checked_shl(shift)
}
