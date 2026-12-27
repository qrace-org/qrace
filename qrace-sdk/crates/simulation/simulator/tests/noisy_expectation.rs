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

//! What an operator is expected to measure on noisy qubits, against what the noise is known to do.

mod utils;

use alqontrol_observables::SparsePauliOp;
use alqontrol_simulator::{
    NoiseModel, Relaxation, SimulationOptions, estimate_expectation_value, get_expectation_value,
};
use utils::parse;

const SHOTS: u64 = 20_000;
/// Five times the spread of a mean of that many shots, each of which is from -1 to 1.
const TOLERANCE: f64 = 0.036;

fn estimate(program: &str, list: &[(&str, f64)], noise: &NoiseModel) -> f64 {
    let operator = SparsePauliOp::from_list(list).unwrap();
    let options = SimulationOptions {
        shots: SHOTS,
        seed: Some(7),
        noise: noise.clone(),
        ..SimulationOptions::default()
    };
    estimate_expectation_value(&parse(program), &operator, &options).unwrap()
}

fn assert_is_near(value: f64, expected: f64) {
    assert!(
        (value - expected).abs() < TOLERANCE,
        "{value}, not {expected}"
    );
}

#[test]
fn without_noise_it_is_exact() {
    let text = "qubit[2] q; ry(0.4) q[0]; cx q[0], q[1]; rz(0.3) q[1];";
    let list = [("XX", 0.7), ("YX", -1.3), ("ZI", 0.2)];
    let operator = SparsePauliOp::from_list(&list).unwrap();

    let exact = get_expectation_value(&parse(text), &operator).unwrap();

    assert!((estimate(text, &list, &NoiseModel::default()) - exact).abs() < 1e-12);
}

#[test]
fn flips_shrink_the_paulis_they_disagree_with() {
    let noise = NoiseModel {
        phase_flip: 0.1,
        ..NoiseModel::default()
    };

    assert_is_near(estimate("qubit q; h q;", &[("X", 1.0)], &noise), 0.8);
    assert_is_near(estimate("qubit q; sx q;", &[("Y", 1.0)], &noise), -0.8);
    assert_is_near(estimate("qubit q; x q;", &[("Z", 1.0)], &noise), -1.0);
}

#[test]
fn relaxing_fades_x_as_t2_says_and_z_as_t1_says() {
    let relaxation = Relaxation {
        t1: 50e-6,
        t2: 30e-6,
        gate_seconds: 0.0,
    };
    let noise = NoiseModel {
        relaxation: Some(relaxation),
        ..NoiseModel::default()
    };

    let x = estimate("qubit q; h q; delay[20us] q;", &[("X", 1.0)], &noise);
    let z = estimate("qubit q; x q; delay[20us] q;", &[("Z", 1.0)], &noise);

    assert_is_near(x, (-20.0_f64 / 30.0).exp());
    assert_is_near(z, 1.0 - 2.0 * (-20.0_f64 / 50.0).exp());
}

#[test]
fn a_wrong_reading_counts_for_each_qubit_of_a_string() {
    for (as_1, as_0) in [(0.05, 0.2), (0.2, 0.05)] {
        let noise = NoiseModel {
            readout_0_as_1: as_1,
            readout_1_as_0: as_0,
            ..NoiseModel::default()
        };
        // What a qubit at 0 and one at 1 are read as, on average.
        let (zero, one) = (1.0 - 2.0 * as_1, 2.0 * as_0 - 1.0);

        assert_is_near(
            estimate("qubit[2] q; x q[0];", &[("ZZ", 1.0)], &noise),
            zero * one,
        );
        assert_is_near(estimate("qubit[2] q; x q[0];", &[("IZ", 1.0)], &noise), one);
        assert_is_near(
            estimate("qubit[2] q; h q[0];", &[("IX", 1.0)], &noise),
            zero,
        );
        assert_is_near(estimate("qubit[2] q; x q;", &[("II", 0.5)], &noise), 0.5);
    }
}

#[test]
fn it_is_of_the_state_after_what_a_shot_measures() {
    let quiet = NoiseModel::default();
    let looped = "qubit q; bit c; h q; c = measure q; while (c) { h q; c = measure q; }";
    let corrected = "qubit[2] q; bit c; h q[0]; c = measure q[0]; if (c) x q[0]; h q[0];";

    assert_is_near(
        estimate("qubit q; bit c; h q; c = measure q;", &[("X", 1.0)], &quiet),
        0.0,
    );
    assert_is_near(estimate(looped, &[("Z", 1.0)], &quiet), 1.0);
    assert_is_near(estimate(corrected, &[("IX", 1.0)], &quiet), 1.0);
}

#[test]
fn a_large_clifford_circuit_has_one_with_noise() {
    let text = "qubit[60] q; h q[0]; for int i in [0:58] cx q[i], q[i + 1];";
    let noise = NoiseModel {
        bit_flip: 0.1,
        ..NoiseModel::default()
    };
    let operator = SparsePauliOp::from_list(&[(&format!("{}ZZ", "I".repeat(58)), 1.0)]).unwrap();
    let options = SimulationOptions {
        shots: 2000,
        seed: Some(3),
        noise,
        ..Default::default()
    };

    let value = estimate_expectation_value(&parse(text), &operator, &options).unwrap();

    // The gates after the first are two on qubit 1, and one more on qubit 0. A flip of qubit 0 after
    // its `h` changes nothing, and one after the `cx` is one of three that part the two.
    assert!((value - 0.8_f64.powi(3)).abs() < 0.1, "{value}");
}

#[test]
fn an_operator_on_other_qubits_and_no_shots_are_refused() {
    let operator = SparsePauliOp::from_list(&[("Z", 1.0)]).unwrap();
    let options = SimulationOptions::default();
    let no_shots = SimulationOptions {
        shots: 0,
        ..SimulationOptions::default()
    };

    assert!(estimate_expectation_value(&parse("qubit[2] q;"), &operator, &options).is_err());
    assert!(estimate_expectation_value(&parse("qubit q;"), &operator, &no_shots).is_err());
}
