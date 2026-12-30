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

//! A string of Pauli matrices, one for each qubit, with a sign.

use crate::simulator::stabilizers::clifford::{Images, SignedPauli};

const BITS_PER_WORD: usize = u64::BITS as usize;

/// An X, a Y, a Z or nothing on each qubit. A bit of `xs` and one of `zs` say which: a Y has
/// both. The bits are kept 64 in a number, so that two strings are multiplied 64 qubits at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PauliString {
    xs: Vec<u64>,
    zs: Vec<u64>,
    pub(super) is_negative: bool,
}

impl PauliString {
    pub(super) fn identity(num_qubits: usize) -> Self {
        let num_words = num_qubits.div_ceil(BITS_PER_WORD);
        Self {
            xs: vec![0; num_words],
            zs: vec![0; num_words],
            is_negative: false,
        }
    }

    pub(super) fn x_on(qubit: usize, num_qubits: usize) -> Self {
        let mut string = Self::identity(num_qubits);
        set_bit(&mut string.xs, qubit, true);
        string
    }

    pub(super) fn z_on(qubit: usize, num_qubits: usize) -> Self {
        let mut string = Self::identity(num_qubits);
        set_bit(&mut string.zs, qubit, true);
        string
    }

    /// The string that a text writes, of the letters I, X, Y and Z with qubit 0 last.
    pub(crate) fn from_label(label: &str) -> Self {
        let mut string = Self::identity(label.len());
        for (qubit, letter) in label.chars().rev().enumerate() {
            set_bit(&mut string.xs, qubit, matches!(letter, 'X' | 'Y'));
            set_bit(&mut string.zs, qubit, matches!(letter, 'Z' | 'Y'));
        }
        string
    }

    /// Whether two strings are each other's negative when multiplied the other way round: where
    /// their matrices differ on an odd number of qubits, those without a matrix aside.
    pub(super) fn anticommutes_with(&self, other: &Self) -> bool {
        let mut is_odd = false;
        for word in 0..self.xs.len() {
            let differing = (self.xs[word] & other.zs[word]) ^ (self.zs[word] & other.xs[word]);
            is_odd ^= differing.count_ones() % 2 == 1;
        }
        is_odd
    }

    /// Whether the string has an X or a Y on a qubit, so that it anticommutes with its Z.
    pub(super) fn has_x(&self, qubit: usize) -> bool {
        get_bit(&self.xs, qubit)
    }

    /// Whether the string flips any qubit.
    pub(super) fn has_any_x(&self) -> bool {
        self.xs.iter().any(|word| *word != 0)
    }

    /// Becomes what a gate on one qubit makes of it.
    pub(super) fn turn(&mut self, qubit: usize, images: &Images) {
        let image = match (get_bit(&self.xs, qubit), get_bit(&self.zs, qubit)) {
            (false, false) => return,
            (true, false) => images.of_x,
            (true, true) => images.of_y,
            (false, true) => images.of_z,
        };
        self.put(qubit, image);
    }

    fn put(&mut self, qubit: usize, pauli: SignedPauli) {
        set_bit(&mut self.xs, qubit, pauli.has_x);
        set_bit(&mut self.zs, qubit, pauli.has_z);
        self.is_negative ^= pauli.is_negative;
    }

    /// Becomes what a `cx` makes of it: an X on the control is one on the target too, and a Z on
    /// the target one on the control.
    pub(super) fn do_controlled_x(&mut self, control: usize, target: usize) {
        let (control_x, control_z) = (get_bit(&self.xs, control), get_bit(&self.zs, control));
        let (target_x, target_z) = (get_bit(&self.xs, target), get_bit(&self.zs, target));
        set_bit(&mut self.xs, target, target_x ^ control_x);
        set_bit(&mut self.zs, control, control_z ^ target_z);
        // X and Z together become the negative of Y and Y, and so do Y and Y become -X and Z.
        self.is_negative ^= control_x && target_z && target_x == control_z;
    }

    pub(super) fn swap(&mut self, first: usize, second: usize) {
        for bits in [&mut self.xs, &mut self.zs] {
            let (first_bit, second_bit) = (get_bit(bits, first), get_bit(bits, second));
            set_bit(bits, first, second_bit);
            set_bit(bits, second, first_bit);
        }
    }

    /// Becomes `other` times itself. The sign is right for two that commute.
    pub(super) fn multiply_by(&mut self, other: &Self) {
        let mut quarter_turns = 0;
        for word in 0..self.xs.len() {
            let (other_x, other_z) = (other.xs[word], other.zs[word]);
            let (own_x, own_z) = (self.xs[word], self.zs[word]);
            quarter_turns += count_quarter_turns([other_x, other_z], [own_x, own_z]);
            self.xs[word] ^= other_x;
            self.zs[word] ^= other_z;
        }
        // Half a turn is a sign.
        let is_turned = quarter_turns.rem_euclid(4) == 2;
        self.is_negative ^= other.is_negative ^ is_turned;
    }
}

/// How often a product of Pauli matrices gives an `i`, less how often it gives a `-i`, over 64
/// qubits. X·Y, Y·Z and Z·X are `i` times the third, and the other way round `-i` times it.
fn count_quarter_turns([left_x, left_z]: [u64; 2], [right_x, right_z]: [u64; 2]) -> i32 {
    let (x, y, z) = (left_x & !left_z, left_x & left_z, !left_x & left_z);
    let by_x = right_x & !right_z;
    let by_y = right_x & right_z;
    let by_z = !right_x & right_z;
    let forward = (x & by_y) | (y & by_z) | (z & by_x);
    let backward = (y & by_x) | (z & by_y) | (x & by_z);
    forward.count_ones() as i32 - backward.count_ones() as i32
}

fn get_bit(words: &[u64], place: usize) -> bool {
    words[place / BITS_PER_WORD] >> (place % BITS_PER_WORD) & 1 == 1
}

fn set_bit(words: &mut [u64], place: usize, is_one: bool) {
    let bit = 1 << (place % BITS_PER_WORD);
    if is_one {
        words[place / BITS_PER_WORD] |= bit;
    } else {
        words[place / BITS_PER_WORD] &= !bit;
    }
}
