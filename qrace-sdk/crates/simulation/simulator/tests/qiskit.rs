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

//! The simulator gives what Qiskit does for circuits that Qiskit wrote as OpenQASM 3. The
//! fixtures are written by `tests/reference/qiskit_fixtures.py`.

mod utils;

use alqontrol_simulator::{Complex64, NoiseModel, Relaxation};
use serde_json::Value;

use crate::utils::{count_with_noise, get_state};

const STATES: &str = include_str!("fixtures/qiskit_states.json");
const NOISE: &str = include_str!("fixtures/qiskit_noise.json");
/// The fixtures have 12 decimals.
const CLOSE: f64 = 1e-10;
const SHOTS: u64 = 40_000;

fn read_cases(text: &str) -> Vec<Value> {
    serde_json::from_str(text).expect("a list of cases")
}

fn read_numbers(value: &Value) -> Vec<f64> {
    let numbers = value.as_array().expect("a list of numbers");
    numbers.iter().filter_map(Value::as_f64).collect()
}

/// The amplitudes of a state, each given as its real and its imaginary part.
fn read_amplitudes(value: &Value) -> Vec<Complex64> {
    let pairs = value.as_array().expect("a list of amplitudes");
    pairs
        .iter()
        .map(|pair| {
            let parts = read_numbers(pair);
            Complex64::new(parts[0], parts[1])
        })
        .collect()
}

/// The noise of a case, which has only what is not 0.
fn read_noise(noise: &Value) -> NoiseModel {
    let get = |name: &str| noise[name].as_f64().unwrap_or(0.0);
    let relaxation = noise["t1"].as_f64().map(|t1| Relaxation {
        t1,
        t2: get("t2"),
        gate_seconds: get("gate_seconds"),
    });
    NoiseModel {
        bit_flip: get("bit_flip"),
        phase_flip: get("phase_flip"),
        depolarizing: get("depolarizing"),
        depolarizing_two_qubit: get("depolarizing_two_qubit"),
        relaxation,
        readout_0_as_1: get("readout_0_as_1"),
        readout_1_as_0: get("readout_1_as_0"),
        ..NoiseModel::default()
    }
}

/// The phase that `state` has beside `expected`, as a number of length 1. No measurement sees it,
/// and Qiskit leaves the phase of a gate out of the definition it writes.
fn get_phase_beside(state: &[Complex64], expected: &[Complex64]) -> Complex64 {
    let mut overlap = Complex64::ZERO;
    for (amplitude, wanted) in state.iter().zip(expected) {
        overlap += wanted.conj() * amplitude;
    }
    overlap / overlap.norm()
}

#[test]
fn every_circuit_leaves_the_state_qiskit_says() {
    for case in read_cases(STATES) {
        let state = get_state(case["program"].as_str().expect("a program"));

        let expected = read_amplitudes(&case["amplitudes"]);
        assert_eq!(state.len(), expected.len(), "{}", case["name"]);
        let phase = get_phase_beside(&state, &expected);
        for (amplitude, wanted) in state.iter().zip(expected) {
            let distance = (amplitude - wanted * phase).norm();
            assert!(distance < CLOSE, "{}: {amplitude} {wanted}", case["name"]);
        }
    }
}

#[test]
fn noisy_circuits_count_what_qiskit_makes_likely() {
    for case in read_cases(NOISE) {
        let program = case["program"].as_str().expect("a program");

        let counts = count_with_noise(program, SHOTS, 5, &read_noise(&case["noise"]));

        for (value, probability) in read_numbers(&case["probabilities"]).iter().enumerate() {
            let count = counts.get(&format!("{value:03b}")).copied().unwrap_or(0);
            let expected = probability * SHOTS as f64;
            // Five times the spread of chance.
            let allowed = 5.0 * (expected * (1.0 - probability)).sqrt() + 1.0;
            let difference = count as f64 - expected;
            assert!(
                difference.abs() < allowed,
                "{}: {value:03b} {count} {expected}",
                case["name"]
            );
        }
    }
}
