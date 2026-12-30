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

//! The state of the qubits of a circuit of Clifford gates, on many more qubits than have a
//! vector: it is kept as the Pauli strings it is the one state to agree with.
//!
//! Every qubit at 0 agrees with a Z on each: measured again and again, the Z of a qubit is 1.
//! After a gate the state agrees with what the gate makes of each string. So `n` strings, its
//! stabilizers, say all there is of a state of `n` qubits. This is the method of Aaronson and
//! Gottesman, "Improved simulation of stabilizer circuits" (2004).

mod clifford;
mod pauli_string;

use crate::evaluator::{Gate, Matrix};

use crate::simulator::random::Random;
use crate::simulator::stabilizers::clifford::{Step, get_steps, get_turn};

pub(crate) use clifford::has_clifford_gates_only;
pub(crate) use pauli_string::PauliString;

pub(crate) struct StabilizerState {
    /// The strings the state agrees with: an operator that leaves it as it is.
    stabilizers: Vec<PauliString>,
    /// For each stabilizer a string that anticommutes with it, and commutes with all the others.
    /// They tell which stabilizers make up a string that the state agrees with.
    partners: Vec<PauliString>,
}

impl StabilizerState {
    /// Every qubit at 0.
    pub(crate) fn new(num_qubits: usize) -> Self {
        let mut stabilizers = Vec::with_capacity(num_qubits);
        let mut partners = Vec::with_capacity(num_qubits);
        for qubit in 0..num_qubits {
            stabilizers.push(PauliString::z_on(qubit, num_qubits));
            partners.push(PauliString::x_on(qubit, num_qubits));
        }
        Self {
            stabilizers,
            partners,
        }
    }

    /// Puts every qubit back to 0, for the next shot.
    pub(crate) fn clear(&mut self) {
        *self = Self::new(self.stabilizers.len());
    }

    /// Does a gate, if it is a Clifford gate.
    pub(crate) fn apply(&mut self, gate: &Gate) {
        for step in get_steps(gate).unwrap_or_default() {
            self.do_step(step);
        }
    }

    /// Does a matrix on one qubit, if it is a Clifford gate.
    pub(crate) fn apply_matrix(&mut self, matrix: &Matrix, qubit: usize) {
        if let Some(turn) = get_turn(matrix, qubit) {
            self.do_step(turn);
        }
    }

    fn do_step(&mut self, step: Step) {
        for string in self.stabilizers.iter_mut().chain(&mut self.partners) {
            match step {
                Step::Turn { qubit, images } => string.turn(qubit, &images),
                Step::ControlledX { control, target } => string.do_controlled_x(control, target),
                Step::Swap { first, second } => string.swap(first, second),
            }
        }
    }

    /// Measures a qubit, and leaves the state that agrees with what is found. True for 1.
    pub(crate) fn measure(&mut self, qubit: usize, random: &mut Random) -> bool {
        // The Z of the qubit is certain, unless a stabilizer anticommutes with it.
        let anticommuting = self
            .stabilizers
            .iter()
            .position(|string| string.has_x(qubit));
        match anticommuting {
            Some(place) => {
                let is_one = random.get_fraction() < 0.5;
                self.make_certain(qubit, is_one, place);
                is_one
            }
            None => self.get_certain_value(qubit),
        }
    }

    /// Makes the Z of a qubit, with the sign of what was measured, a stabilizer in the place of
    /// one that anticommutes with it.
    fn make_certain(&mut self, qubit: usize, is_one: bool, place: usize) {
        let replaced = self.stabilizers[place].clone();
        for string in self.stabilizers.iter_mut().chain(&mut self.partners) {
            // Two that anticommute with the Z commute with it as one.
            if string.has_x(qubit) {
                string.multiply_by(&replaced);
            }
        }
        let mut measured = PauliString::z_on(qubit, self.stabilizers.len());
        measured.is_negative = is_one;
        self.stabilizers[place] = measured;
        self.partners[place] = replaced;
    }

    /// The value of a qubit whose Z the state agrees with: the sign of the product of the
    /// stabilizers that make up that Z.
    fn get_certain_value(&self, qubit: usize) -> bool {
        self.is_product_negative(|partner| partner.has_x(qubit))
    }

    /// The mean of a string of Pauli matrices: 1 or -1 if the state agrees with it or with its
    /// negative, and 0 if it is as often the one as the other.
    pub(crate) fn get_mean(&self, string: &PauliString) -> f64 {
        let mut stabilizers = self.stabilizers.iter();
        if stabilizers.any(|stabilizer| stabilizer.anticommutes_with(string)) {
            return 0.0;
        }
        let is_negative = self.is_product_negative(|partner| partner.anticommutes_with(string));
        if is_negative == string.is_negative {
            1.0
        } else {
            -1.0
        }
    }

    /// Whether the product of some stabilizers is negative: those whose partner is chosen.
    fn is_product_negative(&self, is_chosen: impl Fn(&PauliString) -> bool) -> bool {
        let mut product = PauliString::identity(self.stabilizers.len());
        for (stabilizer, partner) in self.stabilizers.iter().zip(&self.partners) {
            if is_chosen(partner) {
                product.multiply_by(stabilizer);
            }
        }
        product.is_negative
    }

    /// Measures every qubit of the state, again and again.
    pub(crate) fn into_sampler(mut self, random: &mut Random) -> Sampler {
        let mut flips = self.stabilizers.clone();
        flips.retain(PauliString::has_any_x);
        let mut value = Vec::with_capacity(self.stabilizers.len());
        for qubit in 0..self.stabilizers.len() {
            value.push(self.measure(qubit, random));
        }
        Sampler { value, flips }
    }
}

/// Draws what the qubits of a state are measured as, all of them at once.
///
/// A stabilizer leaves the state as it is, and the Xs in it flip qubits. So from one value that
/// is measured, each as likely, the others come by the flips of any of the stabilizers.
pub(crate) struct Sampler {
    /// What each qubit is in one shot.
    value: Vec<bool>,
    flips: Vec<PauliString>,
}

impl Sampler {
    /// What each qubit is in one more shot.
    pub(crate) fn draw(&self, random: &mut Random) -> Vec<bool> {
        let mut flipped = PauliString::identity(self.value.len());
        for flip in &self.flips {
            if random.get_fraction() < 0.5 {
                flipped.multiply_by(flip);
            }
        }
        let mut drawn = self.value.clone();
        for (qubit, is_one) in drawn.iter_mut().enumerate() {
            *is_one ^= flipped.has_x(qubit);
        }
        drawn
    }
}
