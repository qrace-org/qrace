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

//! The qubits of a simulation, in either of the two ways that their state is kept.

use qrace_control::Result;
use qrace_control::gates::one_qubit::X;

use crate::evaluator::{Gate, Matrix};
use crate::observables::{SparsePauliOp, get_expectation_value_of_amplitudes};
use crate::simulator::expectation::get_value_of_stabilizers;
use crate::simulator::random::Random;
use crate::simulator::stabilizers::StabilizerState;
use crate::simulator::state::State;

pub(crate) enum Qubits {
    /// An amplitude for each value: any gate, on few qubits.
    Amplitudes(State),
    /// The Pauli strings the state agrees with: Clifford gates alone, on many qubits.
    Stabilizers(StabilizerState),
}

impl Qubits {
    /// Puts every qubit back to 0, for the next shot.
    pub(crate) fn clear(&mut self) {
        match self {
            Self::Amplitudes(state) => state.clear(),
            Self::Stabilizers(state) => state.clear(),
        }
    }

    pub(crate) fn apply(&mut self, gate: &Gate) {
        match self {
            Self::Amplitudes(state) => state.apply(gate),
            Self::Stabilizers(state) => state.apply(gate),
        }
    }

    /// A matrix on one qubit, as a gate without controls.
    pub(crate) fn apply_matrix(&mut self, matrix: &Matrix, qubit: usize) {
        match self {
            Self::Amplitudes(state) => state.apply_matrix(matrix, qubit),
            Self::Stabilizers(state) => state.apply_matrix(matrix, qubit),
        }
    }

    /// `gphase(angle)`. No measurement sees it, and stabilizers do not know it.
    pub(crate) fn add_phase(&mut self, angle: f64) {
        if let Self::Amplitudes(state) = self {
            state.add_phase(angle);
        }
    }

    /// Measures a qubit. True for 1.
    pub(crate) fn measure(&mut self, qubit: usize, random: &mut Random) -> bool {
        match self {
            Self::Amplitudes(state) => state.measure(qubit, random),
            Self::Stabilizers(state) => state.measure(qubit, random),
        }
    }

    /// Puts a qubit back to 0: measures it, and flips it if it was 1.
    pub(crate) fn reset(&mut self, qubit: usize, random: &mut Random) {
        if self.measure(qubit, random) {
            self.apply_matrix(&X, qubit);
        }
    }

    /// The mean of an operator in the state, exactly.
    pub(crate) fn get_mean(&self, operator: &SparsePauliOp) -> Result<f64> {
        match self {
            Self::Amplitudes(state) => {
                get_expectation_value_of_amplitudes(state.amplitudes(), operator)
            }
            Self::Stabilizers(state) => Ok(get_value_of_stabilizers(state, operator)),
        }
    }

    /// Lets a qubit at 1 fall to 0 with a chance. It leaves no state that stabilizers can say,
    /// so noise with a relaxation is refused for them before.
    pub(crate) fn decay(&mut self, qubit: usize, decay_chance: f64, random: &mut Random) {
        if let Self::Amplitudes(state) = self {
            state.decay(qubit, decay_chance, random);
        }
    }
}
