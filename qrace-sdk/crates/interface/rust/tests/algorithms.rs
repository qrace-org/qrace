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

//! Ready-made circuits do what the mathematics of each algorithm says.

use std::f64::consts::{PI, TAU};

use alqontrol::{Complex64, ErrorKind, QuantumCircuit, get_statevector, phase_estimation, qft};

/// A circuit that leaves its qubits as the number `value`, qubit 0 its lowest bit.
fn get_number_circuit(num_qubits: usize, value: usize) -> QuantumCircuit {
    let mut circuit = QuantumCircuit::new(num_qubits, 0).unwrap();
    for qubit in 0..num_qubits {
        if value >> qubit & 1 == 1 {
            circuit.x(qubit).unwrap();
        }
    }
    circuit
}

/// How likely each number is that the first `count` qubits make.
fn get_probabilities_of_first(circuit: &QuantumCircuit, count: usize) -> Vec<f64> {
    let mut probabilities = vec![0.0; 1 << count];
    let state = get_statevector(circuit).unwrap();
    for (value, probability) in state.probabilities().iter().enumerate() {
        probabilities[value % (1 << count)] += probability;
    }
    probabilities
}

#[test]
fn a_fourier_transform_has_the_amplitudes_of_its_definition() {
    for num_qubits in 1..=5 {
        let size = 1 << num_qubits;
        for value in 0..size {
            let circuit = get_number_circuit(num_qubits, value)
                .compose(&qft(num_qubits).unwrap(), &[], &[])
                .unwrap();

            let state = get_statevector(&circuit).unwrap();

            for (index, amplitude) in state.amplitudes().iter().enumerate() {
                let angle = TAU * (value * index) as f64 / size as f64;
                let expected = Complex64::from_polar(1.0 / (size as f64).sqrt(), angle);
                assert!(
                    (amplitude - expected).norm() < 1e-12,
                    "{num_qubits} qubits at {value}: {amplitude} at {index}, not {expected}"
                );
            }
        }
    }
}

#[test]
fn a_fourier_transform_too_large_to_write_is_refused() {
    assert_eq!(qft(1_000_000).unwrap_err().kind, ErrorKind::Unsupported);
}

#[test]
fn a_phase_that_the_evaluation_qubits_can_hold_is_measured_for_sure() {
    for number in 0..16 {
        let mut turn = QuantumCircuit::new(1, 0).unwrap();
        turn.p(TAU * number as f64 / 16.0, 0).unwrap();
        let mut circuit = QuantumCircuit::new(5, 0).unwrap();
        circuit.x(4).unwrap();

        let circuit = circuit
            .compose(&phase_estimation(4, &turn).unwrap(), &[], &[])
            .unwrap();

        let probabilities = get_probabilities_of_first(&circuit, 4);
        assert!((probabilities[number] - 1.0).abs() < 1e-9, "{number}");
    }
}

/// `rz` turns the state 1 by half its angle: a phase of the whole circuit, which shows once it
/// is controlled.
#[test]
fn a_phase_between_two_numbers_is_most_likely_one_of_them() {
    let mut turn = QuantumCircuit::new(1, 0).unwrap();
    turn.rz(2.0 * TAU * 0.3, 0).unwrap();
    let mut circuit = QuantumCircuit::new(6, 0).unwrap();
    circuit.x(5).unwrap();

    let circuit = circuit
        .compose(&phase_estimation(5, &turn).unwrap(), &[], &[])
        .unwrap();

    // 0.3 of a turn is 9.6 of 32.
    let probabilities = get_probabilities_of_first(&circuit, 5);
    assert!(probabilities[10] > 0.5, "{probabilities:?}");
    assert!(probabilities[9] + probabilities[10] > 8.0 / (PI * PI));
}

#[test]
fn phase_estimation_needs_an_evaluation_qubit_and_a_circuit_that_can_be_controlled() {
    let mut measuring = QuantumCircuit::new(1, 1).unwrap();
    measuring.measure(0, 0).unwrap();

    for refused in [
        phase_estimation(0, &qft(1).unwrap()),
        phase_estimation(31, &qft(1).unwrap()),
        phase_estimation(2, &measuring),
    ] {
        assert_eq!(refused.unwrap_err().kind, ErrorKind::InvalidInput);
    }
}
