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
use rfqontrol_error::Result;

use crate::noise::{NoiseModel, disturb, is_quiet, read_qubit, relax};
use crate::random::Random;
use crate::state::State;

/// A state of qubits, the random numbers its measurements are picked with, and its noise.
pub(crate) struct SimulatedDevice {
    state: State,
    random: Random,
    noise: NoiseModel,
}

impl SimulatedDevice {
    /// A device with every qubit at 0. An error if there is no memory for its state.
    pub(crate) fn new(num_qubits: usize, random: Random, noise: NoiseModel) -> Result<Self> {
        Ok(Self {
            state: State::new(num_qubits)?,
            random,
            noise,
        })
    }

    /// Puts every qubit back to 0, for the next shot.
    pub(crate) fn clear(&mut self) {
        self.state.clear();
    }
}

// `impl Device for` gives the type the methods the `Device` trait lists, so that the evaluator
// can run a program on it.
impl Device for SimulatedDevice {
    fn apply(&mut self, gate: &Gate) {
        self.state.apply(gate);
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
                &mut self.state,
                *qubit,
                gate_size,
                &mut self.random,
            );
        }
    }

    fn add_phase(&mut self, angle: f64) {
        self.state.add_phase(angle);
    }

    fn measure(&mut self, qubit: usize) -> bool {
        let is_one = self.state.measure(qubit, &mut self.random);
        read_qubit(&self.noise, is_one, &mut self.random)
    }

    fn reset(&mut self, qubit: usize) {
        self.state.reset(qubit, &mut self.random);
    }

    /// A qubit that waits relaxes, if the noise says that qubits do.
    fn delay(&mut self, qubits: &[usize], seconds: f64) {
        for qubit in qubits {
            relax(
                &self.noise,
                &mut self.state,
                *qubit,
                seconds,
                &mut self.random,
            );
        }
    }
}
