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

//! The loops that touch every amplitude of a state. They are written for speed first: a
//! simulation spends nearly all of its time here.
//!
//! The amplitude of a basis state is at the index whose bit `q` is the value of qubit `q`. A
//! mask has the bit of each qubit it names.
//!
//! A large state is cut into pieces that several threads work on. How it is cut does not depend
//! on how many threads there are, so neither does the least digit of any number.

use num_complex::Complex64;

use crate::evaluator::Matrix;
use crate::simulator::state::threads::share_out;

/// How many amplitudes a piece of a large state has: 1 MiB of them.
const PIECE_SIZE: usize = 1 << 16;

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
///
/// A block is twice the target's bit long: its first half has the target at 0, and its second
/// half has it at 1.
pub(super) fn apply_matrix(
    amplitudes: &mut [Complex64],
    matrix: &Matrix,
    target: usize,
    controls: Controls,
) {
    let block_size = 2 << target;
    if amplitudes.len() <= PIECE_SIZE {
        apply_to_blocks(amplitudes, 0, matrix, 1 << target, controls);
        return;
    }
    if block_size <= PIECE_SIZE {
        // A piece is one block or more.
        let pieces = amplitudes.chunks_mut(PIECE_SIZE).enumerate();
        share_out(pieces, |(place, piece)| {
            apply_to_blocks(piece, place * PIECE_SIZE, matrix, 1 << target, controls);
        });
        return;
    }
    // A piece is a part of the first half of a block, with that of the second half it goes with.
    let mut pieces = Vec::new();
    for (index, block) in amplitudes.chunks_exact_mut(block_size).enumerate() {
        let (zeros, ones) = block.split_at_mut(block_size / 2);
        let parts = zeros
            .chunks_mut(PIECE_SIZE)
            .zip(ones.chunks_mut(PIECE_SIZE));
        for (place, halves) in parts.enumerate() {
            pieces.push((index * block_size + place * PIECE_SIZE, halves));
        }
    }
    share_out(pieces.into_iter(), |(start, halves)| {
        apply_to_halves(halves, start, matrix, controls);
    });
}

/// Makes two qubits change places, where the controls allow it. One thread does it: a swap is
/// rare, and moves half of the amplitudes only.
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
    let pieces = amplitudes.chunks_mut(PIECE_SIZE);
    share_out(pieces, |piece: &mut [Complex64]| {
        for amplitude in piece {
            *amplitude *= factor;
        }
    });
}

/// How likely a qubit is to be measured as 1.
pub(super) fn get_probability_of_one(amplitudes: &[Complex64], qubit: usize) -> f64 {
    if amplitudes.len() <= PIECE_SIZE {
        // A small state is measured often: it is spared the list.
        return add_up_ones(amplitudes, 0, qubit);
    }
    let num_pieces = amplitudes.len().div_ceil(PIECE_SIZE);
    let mut probabilities = vec![0.0; num_pieces];
    let pieces = amplitudes.chunks(PIECE_SIZE).zip(&mut probabilities);
    share_out(pieces.enumerate(), |(place, (piece, probability))| {
        *probability = add_up_ones(piece, place * PIECE_SIZE, qubit);
    });
    // Always added in this order: another one rounds otherwise.
    probabilities.iter().sum()
}

/// The sum of the products of some amplitudes, conjugated, and of `others` with a matrix applied
/// to one qubit, over the basis states where the controls allow it.
pub(super) fn get_overlap_with_applied(
    amplitudes: &[Complex64],
    others: &[Complex64],
    matrix: &Matrix,
    target: usize,
    controls: Controls,
) -> Complex64 {
    let target_bit = 1 << target;
    let num_pieces = amplitudes.len().div_ceil(PIECE_SIZE);
    let mut overlaps = vec![Complex64::ZERO; num_pieces];
    let pieces = amplitudes.chunks(PIECE_SIZE).zip(&mut overlaps);
    share_out(pieces.enumerate(), |(place, (piece, overlap))| {
        for (offset, amplitude) in piece.iter().enumerate() {
            let index = place * PIECE_SIZE + offset;
            if controls.is_applied_at(index) {
                let row = matrix[index >> target & 1];
                let (at_zero, at_one) = (others[index & !target_bit], others[index | target_bit]);
                *overlap += amplitude.conj() * (row[0] * at_zero + row[1] * at_one);
            }
        }
    });
    overlaps.iter().sum()
}

/// Leaves only the amplitudes where a qubit has the value it was measured as, scaled so that
/// the state has length 1 again. `probability` is how likely that value was.
pub(super) fn collapse(amplitudes: &mut [Complex64], qubit: usize, is_one: bool, probability: f64) {
    let factor = 1.0 / probability.sqrt();
    let pieces = amplitudes.chunks_mut(PIECE_SIZE).enumerate();
    share_out(pieces, |(place, piece)| {
        for (offset, amplitude) in piece.iter_mut().enumerate() {
            let index = place * PIECE_SIZE + offset;
            let is_kept = (index >> qubit & 1 == 1) == is_one;
            if is_kept {
                *amplitude *= factor;
            } else {
                *amplitude = Complex64::ZERO;
            }
        }
    });
}

/// Applies a matrix to some whole blocks, the first amplitude of them at the index `start`.
fn apply_to_blocks(
    amplitudes: &mut [Complex64],
    start: usize,
    matrix: &Matrix,
    target_bit: usize,
    controls: Controls,
) {
    for block in (0..amplitudes.len()).step_by(2 * target_bit) {
        for zero in block..block + target_bit {
            if !controls.is_applied_at(start + zero) {
                continue;
            }
            let one = zero | target_bit;
            let (at_zero, at_one) = (amplitudes[zero], amplitudes[one]);
            amplitudes[zero] = matrix[0][0] * at_zero + matrix[0][1] * at_one;
            amplitudes[one] = matrix[1][0] * at_zero + matrix[1][1] * at_one;
        }
    }
}

/// Applies a matrix to the amplitudes with the target at 0, the first of them at the index
/// `start`, and those with it at 1.
fn apply_to_halves(
    (zeros, ones): (&mut [Complex64], &mut [Complex64]),
    start: usize,
    matrix: &Matrix,
    controls: Controls,
) {
    for (offset, (zero, one)) in zeros.iter_mut().zip(ones).enumerate() {
        if controls.is_applied_at(start + offset) {
            let (at_zero, at_one) = (*zero, *one);
            *zero = matrix[0][0] * at_zero + matrix[0][1] * at_one;
            *one = matrix[1][0] * at_zero + matrix[1][1] * at_one;
        }
    }
}

/// The probability of a qubit at 1 in some amplitudes, the first of them at the index `start`.
fn add_up_ones(amplitudes: &[Complex64], start: usize, qubit: usize) -> f64 {
    let mut probability = 0.0;
    for (offset, amplitude) in amplitudes.iter().enumerate() {
        if (start + offset) >> qubit & 1 == 1 {
            probability += amplitude.norm_sqr();
        }
    }
    probability
}

#[cfg(test)]
mod tests {
    use qrace_control::gates::one_qubit::get_matrix;

    use super::*;

    /// Enough for a state of several pieces, which threads share.
    const NUM_QUBITS: usize = 19;

    /// Amplitudes that are each another number.
    fn get_state() -> Vec<Complex64> {
        let length = (1_u64 << NUM_QUBITS) as f64;
        (0..1 << NUM_QUBITS)
            .map(|index| Complex64::from_polar(length.sqrt().recip(), f64::from(index)))
            .collect()
    }

    #[test]
    fn pieces_come_to_what_the_whole_does() {
        let matrix = get_matrix("u3", &[0.3, 0.7, -1.1]).unwrap();
        let controls = Controls {
            mask: 1 << 3 | 1 << 17,
            ones: 1 << 17,
        };
        // A block of qubit 15 is one piece, and one of a higher qubit is several.
        for target in [0, 14, 15, 16, 18] {
            for controls in [Controls::NONE, controls] {
                let mut whole = get_state();
                let mut pieces = whole.clone();

                apply_to_blocks(&mut whole, 0, &matrix, 1 << target, controls);
                apply_matrix(&mut pieces, &matrix, target, controls);

                assert!(whole == pieces, "qubit {target}, {controls:?}");
            }
        }
    }

    #[test]
    fn a_large_state_is_measured_as_a_small_one_is() {
        for qubit in [0, 15, 16, 18] {
            let mut state = get_state();
            let probability = get_probability_of_one(&state, qubit);

            collapse(&mut state, qubit, true, probability);

            assert!((probability - 0.5).abs() < 1e-9, "{probability}");
            assert!((get_probability_of_one(&state, qubit) - 1.0).abs() < 1e-9);
            let length: f64 = state.iter().map(Complex64::norm_sqr).sum();
            assert!((length - 1.0).abs() < 1e-9, "{length}");
        }
    }
}
