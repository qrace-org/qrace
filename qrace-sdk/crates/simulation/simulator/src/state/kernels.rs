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

//! The loops that touch every amplitude of a state. They are written for speed first: a
//! simulation spends nearly all of its time here.
//!
//! The amplitude of a basis state is at the index whose bit `q` is the value of qubit `q`. A
//! mask has the bit of each qubit it names.

use alqontrol_evaluator::Matrix;
use num_complex::Complex64;

/// The qubits that decide whether a gate is applied.
#[derive(Debug, Clone, Copy)]
pub(super) struct Controls {
    /// The bit of every control.
    pub(super) mask: usize,
    /// The bit of every control that must be 1. The others must be 0.
    pub(super) ones: usize,
}

impl Controls {
    pub(super) const NONE: Controls = Controls { mask: 0, ones: 0 };

    /// Whether the gate is applied to the basis state at an index.
    fn is_applied_at(self, index: usize) -> bool {
        index & self.mask == self.ones
    }
}

/// Applies a matrix to one qubit, where the controls allow it.
pub(super) fn apply_matrix(
    amplitudes: &mut [Complex64],
    matrix: &Matrix,
    target: usize,
    controls: Controls,
) {
    let target_bit = 1 << target;
    // Blocks of twice the target's bit: in each, the first half has the target at 0, and the
    // amplitude with the target at 1 is `target_bit` further on.
    for block in (0..amplitudes.len()).step_by(2 * target_bit) {
        for zero in block..block + target_bit {
            if !controls.is_applied_at(zero) {
                continue;
            }
            let one = zero | target_bit;
            let (at_zero, at_one) = (amplitudes[zero], amplitudes[one]);
            amplitudes[zero] = matrix[0][0] * at_zero + matrix[0][1] * at_one;
            amplitudes[one] = matrix[1][0] * at_zero + matrix[1][1] * at_one;
        }
    }
}

/// Makes two qubits change places, where the controls allow it.
pub(super) fn swap(amplitudes: &mut [Complex64], first: usize, second: usize, controls: Controls) {
    let (first_bit, second_bit) = (1 << first, 1 << second);
    for index in 0..amplitudes.len() {
        let is_first_alone_set = index & first_bit != 0 && index & second_bit == 0;
        if is_first_alone_set && controls.is_applied_at(index) {
            amplitudes.swap(index, index ^ first_bit ^ second_bit);
        }
    }
}

/// Multiplies every amplitude by one number.
pub(super) fn scale(amplitudes: &mut [Complex64], factor: Complex64) {
    for amplitude in amplitudes {
        *amplitude *= factor;
    }
}

/// How likely a qubit is to be measured as 1.
pub(super) fn get_probability_of_one(amplitudes: &[Complex64], qubit: usize) -> f64 {
    let bit = 1 << qubit;
    let mut probability = 0.0;
    for (index, amplitude) in amplitudes.iter().enumerate() {
        if index & bit != 0 {
            probability += amplitude.norm_sqr();
        }
    }
    probability
}

/// Leaves only the amplitudes where a qubit has the value it was measured as, scaled so that
/// the state has length 1 again. `probability` is how likely that value was.
pub(super) fn collapse(amplitudes: &mut [Complex64], qubit: usize, is_one: bool, probability: f64) {
    let bit = 1 << qubit;
    let factor = 1.0 / probability.sqrt();
    for (index, amplitude) in amplitudes.iter_mut().enumerate() {
        let is_kept = (index & bit != 0) == is_one;
        if is_kept {
            *amplitude *= factor;
        } else {
            *amplitude = Complex64::ZERO;
        }
    }
}
