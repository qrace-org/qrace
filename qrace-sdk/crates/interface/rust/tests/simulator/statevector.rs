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

//! A state that is made from a label, goes on through a circuit and is measured.

use qrace::{Statevector, evolve_statevector, get_statevector};
use qrace_control::ErrorKind;

use crate::utils::{assert_is_close, list, parse};

const INCLUDE: &str = "include \"stdgates.inc\"; qubit[2] q;";

#[test]
fn a_label_is_the_state_its_letters_say_qubit_0_last() {
    let cases = [
        ("00", ""),
        ("01", "x q[0];"),
        ("+1", "x q[0]; h q[1];"),
        ("-0", "x q[1]; h q[1];"),
        ("rl", "x q[0]; h q; s q;"),
    ];
    for (label, gates) in cases {
        let state = Statevector::from_label(label).unwrap();

        let expected = get_statevector(&parse(&format!("{INCLUDE} {gates}"))).unwrap();
        assert_is_close(state.amplitudes(), expected.amplitudes(), label);
    }
}

#[test]
fn a_label_with_another_letter_or_none_or_too_many_is_refused() {
    for label in ["", "0x", &"0".repeat(29)] {
        let error = Statevector::from_label(label).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{label}");
    }
}

#[test]
fn a_state_evolves_as_one_circuit_after_another() {
    let first = "ry(0.4) q[0]; cx q[0], q[1];";
    let second = "gphase(0.3); rx(1.1) q[1]; cp(0.7) q[1], q[0];";
    let state = get_statevector(&parse(&format!("{INCLUDE} {first}"))).unwrap();

    let evolved = evolve_statevector(&state, &parse(&format!("{INCLUDE} {second}"))).unwrap();

    let whole = get_statevector(&parse(&format!("{INCLUDE} {first} {second}"))).unwrap();
    assert_is_close(evolved.amplitudes(), whole.amplitudes(), second);
}

#[test]
fn a_state_evolves_through_gates_on_its_own_qubits_alone() {
    let state = Statevector::from_label("0").unwrap();

    let measured = "qubit q; bit c; c = measure q;";
    for text in [INCLUDE, measured, "qubit q; reset q;"] {
        assert_eq!(
            evolve_statevector(&state, &parse(text)).unwrap_err().kind,
            ErrorKind::InvalidInput
        );
    }
}

#[test]
fn samples_are_as_likely_as_the_state_makes_them() {
    let state = Statevector::from_label("1+").unwrap();

    let counts = state.sample_counts(4000, Some(3)).unwrap();

    let keys: Vec<&str> = list(&counts).into_iter().map(|(key, _)| key).collect();
    assert_eq!(keys, ["10", "11"]);
    assert!(counts["10"].abs_diff(2000) < 160, "{counts:?}");
    assert_eq!(state.sample_counts(4000, Some(3)).unwrap(), counts);
    assert!(state.sample_counts(0, None).is_err());
}

#[test]
fn a_measurement_leaves_the_state_that_agrees_with_it() {
    let bell = get_statevector(&parse(&format!("{INCLUDE} h q[0]; cx q[0], q[1];"))).unwrap();
    let mut values = Vec::new();
    for seed in 0..20 {
        let (value, after) = bell.measure(&[1], Some(seed)).unwrap();

        let same = Statevector::from_label(&value.repeat(2)).unwrap();
        assert_is_close(after.amplitudes(), same.amplitudes(), &value);
        assert_eq!(after.measure(&[], None).unwrap().0, value.repeat(2));
        values.push(value);
    }
    assert!(values.contains(&"0".to_owned()) && values.contains(&"1".to_owned()));
    assert!((bell.probabilities()[0] - 0.5).abs() < 1e-12);
}

#[test]
fn the_first_qubit_measured_is_written_last() {
    let state = Statevector::from_label("001").unwrap();

    assert_eq!(state.measure(&[0, 2], None).unwrap().0, "01");
    assert_eq!(state.measure(&[2, 0], None).unwrap().0, "10");
    assert!(state.measure(&[3], None).is_err());
}
