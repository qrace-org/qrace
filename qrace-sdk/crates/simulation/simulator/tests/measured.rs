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

mod utils;

use std::collections::BTreeMap;

use qrace_control_error::Result;
use qrace_sdk_simulator::{Counts, get_counts_of_shots};
use utils::{list, parse};

/// Counts the shots of a program from the values each of its bits was measured as.
fn count_shots(program: &str, measured: &[(&str, &[f64])]) -> Result<Counts> {
    let evaluation = qrace_sdk_evaluator::evaluate(&parse(program)).unwrap();
    let mut values = BTreeMap::new();
    for (name, bits) in measured {
        values.insert((*name).to_owned(), bits.to_vec());
    }
    get_counts_of_shots(&evaluation, &values)
}

fn assert_is_refused(program: &str, measured: &[(&str, &[f64])], message: &str) {
    let error = count_shots(program, measured).unwrap_err();
    assert!(error.message.contains(message), "{error}");
}

#[test]
fn the_shots_of_every_bit_are_counted_together() {
    let counts = count_shots(
        "qubit[2] q; bit[2] c; bit flag; c[0] = measure q[0]; flag = measure q[1];",
        &[("c[0]", &[1.0, 0.0, 1.0]), ("flag", &[0.0, 0.0, 1.0])],
    );

    assert_eq!(
        list(&counts.unwrap()),
        [("0 00", 1), ("0 01", 1), ("1 01", 1)]
    );
}

#[test]
fn a_bit_measured_twice_has_what_was_measured_last() {
    let counts = count_shots(
        "qubit q; bit c; c = measure q; x q; c = measure q;",
        &[("c", &[0.0, 1.0, 1.0, 0.0, 0.0, 1.0])],
    );

    assert_eq!(list(&counts.unwrap()), [("0", 1), ("1", 2)]);
}

#[test]
fn a_bit_the_program_sets_has_that_value() {
    let counts = count_shots(
        "qubit q; bit[3] c; c[2] = 1; c[0] = measure q; c[1] = measure q; c[1] = 0;",
        &[("c[0]", &[1.0]), ("c[1]", &[1.0]), ("unknown", &[0.5])],
    );

    assert_eq!(list(&counts.unwrap()), [("101", 1)]);
}

#[test]
fn a_circuit_that_measures_nothing_counts_nothing() {
    assert!(count_shots("qubit q; bit c;", &[]).unwrap().is_empty());
}

#[test]
fn values_that_are_not_those_of_the_circuit_are_refused() {
    let pair = "qubit[2] q; bit[2] c; c = measure q;";
    let twice = "qubit q; bit c; c = measure q; c = measure q;";

    let some: &[f64] = &[0.0, 1.0];
    assert_is_refused(pair, &[("c[0]", some)], "'c[1]', and it has no values");
    let fewer = [("c[0]", some), ("c[1]", &[0.0][..])];
    assert_is_refused(pair, &fewer, "'c[1]' was measured in 1 shots");
    assert_is_refused(twice, &[("c", &[0.0, 1.0, 1.0])], "has 3 values");
    let missed = "'c' has the value NaN";
    assert_is_refused(
        "qubit q; bit c; c = measure q;",
        &[("c", &[f64::NAN])],
        missed,
    );
}
