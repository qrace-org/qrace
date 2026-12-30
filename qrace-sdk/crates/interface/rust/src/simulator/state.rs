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

//! The state of the qubits of a circuit: an amplitude for each value they can be measured as.

mod kernels;
mod threads;

use num_complex::Complex64;
use qrace_control::gates::one_qubit::X;
use qrace_control::{Error, ErrorKind, Result};

use crate::evaluator::{Gate, Matrix, Operation};
use crate::simulator::random::Random;
use crate::simulator::state::kernels::Controls;

const ZERO: Complex64 = Complex64::ZERO;
const ONE: Complex64 = Complex64::ONE;

pub(crate) struct State {
    amplitudes: Vec<Complex64>,
}

impl State {
    /// Every qubit at 0. An error if there is no memory for it.
    pub(crate) fn new(num_qubits: usize) -> Result<Self> {
        let size = 1_usize << num_qubits;
        let mut amplitudes = Vec::new();
        // `try_reserve_exact` gives an error where `vec![…; size]` would end the program.
        if amplitudes.try_reserve_exact(size).is_err() {
            let message = format!("there is no memory for a state of {num_qubits} qubits");
            return Err(Error::new(ErrorKind::Unsupported, message));
        }
        amplitudes.resize(size, Complex64::ZERO);
        amplitudes[0] = Complex64::ONE;
        Ok(Self { amplitudes })
    }

    /// Puts every qubit back to 0, for the next shot.
    pub(crate) fn clear(&mut self) {
        self.amplitudes.fill(Complex64::ZERO);
        self.amplitudes[0] = Complex64::ONE;
    }

    pub(crate) fn apply(&mut self, gate: &Gate) {
        let controls = get_controls(gate);
        match (gate.operation, gate.targets.as_slice()) {
            (Operation::Unitary(matrix), &[target]) => {
                kernels::apply_matrix(&mut self.amplitudes, &matrix, target, controls);
            }
            (Operation::Swap, &[first, second]) => {
                kernels::swap(&mut self.amplitudes, first, second, controls);
            }
            // The evaluator gives a matrix one target and a swap two.
            _ => {}
        }
    }

    /// A matrix on one qubit, as a gate without controls.
    pub(crate) fn apply_matrix(&mut self, matrix: &Matrix, qubit: usize) {
        kernels::apply_matrix(&mut self.amplitudes, matrix, qubit, Controls::NONE);
    }

    /// How much of `other`, once a gate with one target is applied to it, is in this state: the
    /// sum of the products of their amplitudes, where the controls allow the gate.
    pub(crate) fn get_overlap_with_applied(&self, other: &Self, gate: &Gate) -> Complex64 {
        let (Operation::Unitary(matrix), &[target]) = (gate.operation, gate.targets.as_slice())
        else {
            return ZERO;
        };
        let (amplitudes, others) = (&self.amplitudes, &other.amplitudes);
        kernels::get_overlap_with_applied(amplitudes, others, &matrix, target, get_controls(gate))
    }

    /// `gphase(angle)`
    pub(crate) fn add_phase(&mut self, angle: f64) {
        kernels::scale(&mut self.amplitudes, Complex64::from_polar(1.0, angle));
    }

    /// Measures a qubit: picks 0 or 1 as likely as the state makes each, and leaves the state
    /// that agrees with it. True for 1.
    pub(crate) fn measure(&mut self, qubit: usize, random: &mut Random) -> bool {
        let probability_of_one = kernels::get_probability_of_one(&self.amplitudes, qubit);
        let is_one = random.get_fraction() < probability_of_one;
        let probability = if is_one {
            probability_of_one
        } else {
            1.0 - probability_of_one
        };
        kernels::collapse(&mut self.amplitudes, qubit, is_one, probability);
        is_one
    }

    /// Lets a qubit lose its energy: one at 1 falls to 0 with `decay_chance`. A qubit that is
    /// seen not to fall is less likely to have been at 1, so the state changes then too.
    pub(crate) fn decay(&mut self, qubit: usize, decay_chance: f64, random: &mut Random) {
        let probability_of_one = kernels::get_probability_of_one(&self.amplitudes, qubit);
        let fall_chance = decay_chance * probability_of_one;
        if fall_chance <= 0.0 {
            return;
        }
        if random.get_fraction() < fall_chance {
            kernels::collapse(&mut self.amplitudes, qubit, true, probability_of_one);
            self.apply_matrix(&X, qubit);
            return;
        }
        let kept_at_one = Complex64::from((1.0 - decay_chance).sqrt());
        self.apply_matrix(&[[ONE, ZERO], [ZERO, kept_at_one]], qubit);
        let length = (1.0 - fall_chance).sqrt();
        kernels::scale(&mut self.amplitudes, Complex64::from(1.0 / length));
    }

    /// How likely each value of the qubits is, by the number the value is.
    pub(crate) fn get_probabilities(&self) -> Vec<f64> {
        self.amplitudes.iter().map(Complex64::norm_sqr).collect()
    }

    pub(crate) fn amplitudes(&self) -> &[Complex64] {
        &self.amplitudes
    }

    pub(crate) fn into_amplitudes(self) -> Vec<Complex64> {
        self.amplitudes
    }
}

impl From<Vec<Complex64>> for State {
    fn from(amplitudes: Vec<Complex64>) -> Self {
        Self { amplitudes }
    }
}

fn get_controls(gate: &Gate) -> Controls {
    let ones = get_mask(&gate.controls);
    Controls {
        mask: ones | get_mask(&gate.open_controls),
        ones,
    }
}

/// The bits of some qubits, in one number.
fn get_mask(qubits: &[usize]) -> usize {
    let mut mask = 0;
    for qubit in qubits {
        mask |= 1 << qubit;
    }
    mask
}
