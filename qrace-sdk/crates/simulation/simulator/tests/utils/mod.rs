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

//! What the tests of the simulator share: programs run from their text.

// Each test file is its own crate and uses only some of this.
#![allow(dead_code)]

use qrace_control::qasm::ast::Program;
use qrace_sdk_simulator::{
    Complex64, Counts, NoiseModel, SimulationOptions, get_statevector, simulate,
};

/// How close two amplitudes are to be the same: gates are computed to about 1e-16.
pub const CLOSE: f64 = 1e-12;

pub fn parse(text: &str) -> Program {
    qrace_control::qasm::parse(text).expect("a program that parses")
}

/// What `shots` shots of a program count, from a seed.
pub fn count(text: &str, shots: u64, seed: u64) -> Counts {
    count_with_noise(text, shots, seed, &NoiseModel::default())
}

/// What `shots` shots of a program count on noisy qubits, from a seed.
pub fn count_with_noise(text: &str, shots: u64, seed: u64, noise: &NoiseModel) -> Counts {
    let options = SimulationOptions {
        shots,
        seed: Some(seed),
        noise: noise.clone(),
        ..SimulationOptions::default()
    };
    simulate(&parse(text), &options)
        .expect("a circuit that is simulated")
        .counts
}

/// The counts as pairs, to compare with what is expected.
pub fn list(counts: &Counts) -> Vec<(&str, u64)> {
    counts
        .iter()
        .map(|(key, count)| (key.as_str(), *count))
        .collect()
}

/// The state a program leaves.
pub fn get_state(text: &str) -> Vec<Complex64> {
    get_statevector(&parse(text))
        .expect("a circuit with one state")
        .into_amplitudes()
}

pub fn assert_is_close(state: &[Complex64], expected: &[Complex64], program: &str) {
    assert_eq!(state.len(), expected.len(), "{program}");
    for (amplitude, wanted) in state.iter().zip(expected) {
        assert!(
            (amplitude - wanted).norm() < CLOSE,
            "{program}\n{state:?}\n{expected:?}"
        );
    }
}
