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

//! What states and counts are expected to measure of Pauli operators.

use std::collections::BTreeMap;
use std::f64::consts::FRAC_1_SQRT_2;

use num_complex::Complex64;
use qrace_control::ErrorKind;

use crate::observables::{
    SparsePauliOp, apply_operator, get_expectation_value_of_amplitudes,
    get_expectation_value_of_counts,
};

const CLOSE: f64 = 1e-12;
const ZERO: Complex64 = Complex64::ZERO;
const ROOT_HALF: Complex64 = Complex64::new(FRAC_1_SQRT_2, 0.0);
const ROOT_HALF_I: Complex64 = Complex64::new(0.0, FRAC_1_SQRT_2);

/// What a state is expected to measure of one Pauli string.
fn get_mean(state: &[Complex64], label: &str) -> f64 {
    let operator = SparsePauliOp::from_list(&[(label, 1.0)]).expect("a Pauli string");
    get_expectation_value_of_amplitudes(state, &operator).expect("a state of the operator's qubits")
}

fn count(pairs: &[(&str, u64)]) -> BTreeMap<String, u64> {
    pairs
        .iter()
        .map(|(key, count)| ((*key).to_owned(), *count))
        .collect()
}

#[test]
fn a_state_measures_1_of_the_pauli_it_is_the_plus_state_of() {
    let cases = [
        ("Z", [Complex64::ONE, ZERO], [1.0, 0.0, 0.0]),
        ("-Z", [ZERO, Complex64::ONE], [-1.0, 0.0, 0.0]),
        ("X", [ROOT_HALF, ROOT_HALF], [0.0, 1.0, 0.0]),
        ("-X", [ROOT_HALF, -ROOT_HALF], [0.0, -1.0, 0.0]),
        ("Y", [ROOT_HALF, ROOT_HALF_I], [0.0, 0.0, 1.0]),
        ("-Y", [ROOT_HALF, -ROOT_HALF_I], [0.0, 0.0, -1.0]),
    ];

    for (name, state, [z, x, y]) in cases {
        assert!((get_mean(&state, "Z") - z).abs() < CLOSE, "{name}: Z");
        assert!((get_mean(&state, "X") - x).abs() < CLOSE, "{name}: X");
        assert!((get_mean(&state, "Y") - y).abs() < CLOSE, "{name}: Y");
        assert!((get_mean(&state, "I") - 1.0).abs() < CLOSE, "{name}: I");
    }
}

#[test]
fn the_last_letter_of_a_pauli_string_is_qubit_0() {
    // Qubit 0 is 1 and qubit 1 is 0: the amplitude at index 1.
    let state = [ZERO, Complex64::ONE, ZERO, ZERO];

    assert_eq!(get_mean(&state, "IZ"), -1.0);
    assert_eq!(get_mean(&state, "ZI"), 1.0);
    assert_eq!(get_mean(&state, "ZZ"), -1.0);
}

#[test]
fn a_bell_pair_agrees_in_x_and_z_and_disagrees_in_y() {
    let bell = [ROOT_HALF, ZERO, ZERO, ROOT_HALF];
    let energy =
        SparsePauliOp::from_list(&[("XX", 0.5), ("YY", 0.25), ("ZZ", 2.0), ("ZI", 7.0)]).unwrap();

    assert!((get_mean(&bell, "XX") - 1.0).abs() < CLOSE);
    assert!((get_mean(&bell, "YY") + 1.0).abs() < CLOSE);
    assert!((get_mean(&bell, "ZZ") - 1.0).abs() < CLOSE);
    assert!(get_mean(&bell, "ZI").abs() < CLOSE);
    let value = get_expectation_value_of_amplitudes(&bell, &energy).unwrap();
    assert!((value - 2.25).abs() < CLOSE, "{value}");
}

#[test]
fn an_operator_flips_and_signs_the_values_of_a_state() {
    let (one, i) = (Complex64::ONE, Complex64::I);
    // Qubit 0 at 1 and qubit 1 at 0, and both at 1 with a phase.
    let state = [0.0 * one, 0.6 * one, 0.0 * one, 0.8 * i];
    let operator = SparsePauliOp::from_list(&[("IY", 1.0), ("ZX", 2.0)]).unwrap();

    let applied = apply_operator(&state, &operator).unwrap();

    // Y takes 1 to -i times 0, and X takes 1 to 0. Z signs qubit 1 at 1.
    let expected = [
        0.6 * -i + 1.2 * one,
        0.0 * one,
        0.8 * one - 1.6 * i,
        0.0 * one,
    ];
    for (amplitude, wanted) in applied.iter().zip(expected) {
        assert!((amplitude - wanted).norm() < 1e-12, "{applied:?}");
    }
}

#[test]
fn counts_give_the_mean_of_z_over_their_shots() {
    let counts = count(&[("00", 600), ("01", 100), ("11", 300)]);
    let cases = [
        (vec![("IZ", 1.0)], 0.2),
        (vec![("ZI", 1.0)], 0.4),
        (vec![("ZZ", 1.0)], 0.8),
        (vec![("II", 3.0), ("ZZ", -0.5)], 2.6),
    ];

    for (list, expected) in cases {
        let operator = SparsePauliOp::from_list(&list).unwrap();

        let value = get_expectation_value_of_counts(&counts, &operator).unwrap();

        assert!((value - expected).abs() < CLOSE, "{list:?}: {value}");
    }
}

#[test]
fn counts_whose_sum_is_past_the_largest_number_have_a_mean() {
    let counts = count(&[("00", u64::MAX), ("01", u64::MAX), ("10", u64::MAX)]);
    let operator = SparsePauliOp::from_list(&[("ZZ", 1.0)]).unwrap();

    let value = get_expectation_value_of_counts(&counts, &operator).unwrap();

    assert!((value + 1.0 / 3.0).abs() < CLOSE, "{value}");
}

#[test]
fn the_registers_of_a_key_are_read_as_one_row_of_bits() {
    let counts = count(&[("1 01", 10)]);
    let operator = SparsePauliOp::from_list(&[("ZIZ", 1.0)]).unwrap();

    assert_eq!(
        get_expectation_value_of_counts(&counts, &operator).unwrap(),
        1.0
    );
}

#[test]
fn counts_of_many_qubits_give_the_mean_of_all_of_them() {
    let zeros = "0".repeat(99);
    // Qubit 99 is at 1 in half the shots, and qubit 0 in the others.
    let counts = count(&[(&format!("1{zeros}"), 50), (&format!("{zeros}1"), 50)]);
    let on_all = "Z".repeat(100);
    let on_the_last = format!("Z{}", "I".repeat(99));
    let operator = SparsePauliOp::from_list(&[(&on_all, 1.0), (&on_the_last, 0.5)]).unwrap();

    let value = get_expectation_value_of_counts(&counts, &operator).unwrap();

    assert_eq!(value, -1.0);
}

#[test]
fn an_operator_keeps_its_strings_and_numbers() {
    let operator = SparsePauliOp::from_list(&[("XYZ", 0.5), ("III", -1.0)]).unwrap();

    assert_eq!(operator.num_qubits(), 3);
    assert_eq!(
        operator.to_list(),
        [("XYZ".to_owned(), 0.5), ("III".to_owned(), -1.0)]
    );
}

#[test]
fn an_operator_that_is_no_sum_of_pauli_strings_is_refused() {
    let long = "Z".repeat(10_001);
    let cases: [(&[(&str, f64)], &str); 6] = [
        (&[], "an operator has one Pauli string or more"),
        (
            &[("", 1.0)],
            "a Pauli string is on 1 to 10000 qubits, and not 0",
        ),
        (
            &[(&long, 1.0)],
            "a Pauli string is on 1 to 10000 qubits, and not 10001",
        ),
        (
            &[("ZZ", 1.0), ("Z", 1.0)],
            "the Pauli strings of an operator are as long as one another, and 'Z' is not of 2",
        ),
        (
            &[("ZA", 1.0)],
            "a Pauli string is of I, X, Y and Z, and 'ZA' has 'A'",
        ),
        (
            &[("Z", f64::INFINITY)],
            "the number of 'Z' is inf, which is no number",
        ),
    ];

    for (list, message) in cases {
        let error = SparsePauliOp::from_list(list).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput);
        assert_eq!(error.message, message);
    }
}

#[test]
fn a_state_or_counts_that_are_not_of_the_operator_are_refused() {
    let on_two = SparsePauliOp::from_list(&[("ZZ", 1.0)]).unwrap();
    let with_x = SparsePauliOp::from_list(&[("ZX", 1.0)]).unwrap();
    let state = [Complex64::ONE, ZERO];

    let messages = [
        get_expectation_value_of_amplitudes(&state, &on_two)
            .unwrap_err()
            .message,
        get_expectation_value_of_counts(&count(&[("0", 1)]), &on_two)
            .unwrap_err()
            .message,
        get_expectation_value_of_counts(&count(&[("0x", 1)]), &on_two)
            .unwrap_err()
            .message,
        get_expectation_value_of_counts(&count(&[]), &on_two)
            .unwrap_err()
            .message,
        get_expectation_value_of_counts(&count(&[("00", 1)]), &with_x)
            .unwrap_err()
            .message,
    ];

    assert_eq!(
        messages,
        [
            "the operator is on 2 qubits, and the state has 2 amplitudes",
            "the operator is on 2 qubits, and the key '0' has 1 bits",
            "a key of counts is of 0 and 1, and not '0x'",
            "counts of no shots have no mean",
            "counts give the mean of I and Z only, and 'ZX' has an X or a Y: turn the qubit before it is measured, or ask the state",
        ]
    );
}
