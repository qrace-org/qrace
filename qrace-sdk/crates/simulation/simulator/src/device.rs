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

//! The simulator as the device a program is run on.

use alqontrol_evaluator::{Device, Gate};
use alqontrol_observables::SparsePauliOp;
use rfqontrol_error::Result;

use crate::noise::{NoiseModel, disturb, is_quiet, misread_operator, read_qubit, relax};
use crate::qubits::Qubits;
use crate::random::Random;

/// Qubits, the random numbers its measurements are picked with, and its noise.
pub(crate) struct SimulatedDevice {
    qubits: Qubits,
    random: Random,
    noise: NoiseModel,
}

impl SimulatedDevice {
    pub(crate) fn new(qubits: Qubits, random: Random, noise: NoiseModel) -> Self {
        Self {
            qubits,
            random,
            noise,
        }
    }

    /// Puts every qubit back to 0, for the next shot.
    pub(crate) fn clear(&mut self) {
        self.qubits.clear();
    }

    /// The mean of an operator in the state of the qubits, read as wrongly as the noise says.
    /// Only its mean over many shots is what the noise makes of it.
    pub(crate) fn read_operator(&mut self, operator: &SparsePauliOp) -> Result<f64> {
        let misread = misread_operator(&self.noise, operator, &mut self.random)?;
        self.qubits.get_mean(&misread)
    }
}

// `impl Device for` gives the type the methods the `Device` trait lists, so that the evaluator
// can run a program on it.
impl Device for SimulatedDevice {
    fn apply(&mut self, gate: &Gate) {
        self.qubits.apply(gate);
        if is_quiet(&self.noise) {
            return;
        }
        let gate_size = gate.controls.len() + gate.open_controls.len() + gate.targets.len();
        let qubits = gate
            .controls
            .iter()
            .chain(&gate.open_controls)
            .chain(&gate.targets);
        for qubit in qubits {
            disturb(
                &self.noise,
                &mut self.qubits,
                *qubit,
                gate_size,
                &mut self.random,
            );
        }
    }

    fn add_phase(&mut self, angle: f64) {
        self.qubits.add_phase(angle);
    }

    fn measure(&mut self, qubit: usize) -> bool {
        let is_one = self.qubits.measure(qubit, &mut self.random);
        read_qubit(&self.noise, is_one, &mut self.random)
    }

    fn reset(&mut self, qubit: usize) {
        self.qubits.reset(qubit, &mut self.random);
    }

    /// A qubit that waits relaxes, if the noise says that qubits do.
    fn delay(&mut self, qubits: &[usize], seconds: f64) {
        for qubit in qubits {
            relax(
                &self.noise,
                &mut self.qubits,
                *qubit,
                seconds,
                &mut self.random,
            );
        }
    }
}
