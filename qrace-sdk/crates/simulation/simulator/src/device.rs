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

use crate::random::Random;
use crate::state::State;

/// A state of qubits, and the random numbers its measurements are picked with.
pub(crate) struct SimulatedDevice {
    pub(crate) state: State,
    pub(crate) random: Random,
}

// `impl Device for` gives the type the methods the `Device` trait lists, so that the evaluator
// can run a program on it.
impl Device for SimulatedDevice {
    fn apply(&mut self, gate: &Gate) {
        self.state.apply(gate);
    }

    fn add_phase(&mut self, angle: f64) {
        self.state.add_phase(angle);
    }

    fn measure(&mut self, qubit: usize) -> bool {
        self.state.measure(qubit, &mut self.random)
    }

    fn reset(&mut self, qubit: usize) {
        self.state.reset(qubit, &mut self.random);
    }

    /// Nothing happens to a qubit that waits: the gates are exact, and so is waiting.
    fn delay(&mut self, _qubits: &[usize], _seconds: f64) {}
}
