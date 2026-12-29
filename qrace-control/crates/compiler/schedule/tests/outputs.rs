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

//! Tests of bits that are given a value, which is known while a program is converted, of bits

//! `output` variables: what they come to for the bits a run measured, and what is refused.

use std::collections::BTreeMap;

use qrace_control_error::{ErrorKind, Result};
use qrace_control_qasm::parse;
use qrace_control_schedule::{
    ConversionOptions, OutputResult, OutputType, OutputValues, Outputs,
    convert_to_schedule_with_outputs,
};

fn convert(program: &str) -> Result<Outputs> {
    let tree = parse(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    convert_to_schedule_with_outputs(&tree, &ConversionOptions::default())
        .map(|(_, outputs)| outputs)
}

/// The outputs of a program for shots in which the measurements into each bit label came to
/// these, one after the other.
fn compute(program: &str, shots: &[&[(&str, &[u8])]]) -> BTreeMap<String, OutputResult> {
    let outputs = convert(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    outputs
        .compute(shots.len() as u32, |label, index, count, shot| {
            let shot = shots[shot as usize];
            let (_, bits) = shot.iter().find(|(name, _)| *name == label).unwrap();
            assert_eq!(bits.len(), count as usize, "{program}: {label}");
            Ok(bits[index as usize] == 1)
        })
        .unwrap_or_else(|error| panic!("{program}: {error}"))
}

fn get_ints(result: &OutputResult) -> &[i64] {
    match &result.values {
        OutputValues::Int(values) => values,
        values => panic!("{values:?}"),
    }
}

fn get_bools(result: &OutputResult) -> Vec<u8> {
    match &result.values {
        OutputValues::Bool(values) => values.iter().map(|value| u8::from(*value)).collect(),
        values => panic!("{values:?}"),
    }
}

fn get_floats(result: &OutputResult) -> &[f64] {
    match &result.values {
        OutputValues::Float(values) => values,
        values => panic!("{values:?}"),
    }
}

#[test]
fn an_output_of_each_type_is_worked_out_for_every_shot() {
    let program = "qubit[3] q; bit[3] c; c = measure q; \
        output bool parity; parity = bool(c[0] ^ c[1] ^ c[2]); \
        output int[8] signed; signed = 2 - int[8](c); \
        output uint[3] number; number = uint[3](c); \
        output float mean; mean = popcount(c) / 4.0; \
        output angle phase; phase = pi * float(int(c[0])); \
        output bool big; big = int(c) >= 4 && c[2] == 1; \
        output bit[3] flipped; flipped = ~c; \
        output bit first; first = c[0]; \
        output int constant; constant = 3 * 4;";
    let shots: [&[(&str, &[u8])]; 2] = [
        &[("c[0]", &[1]), ("c[1]", &[0]), ("c[2]", &[1])],
        &[("c[0]", &[0]), ("c[1]", &[1]), ("c[2]", &[0])],
    ];
    let results = compute(program, &shots);
    assert_eq!(get_bools(&results["parity"]), [0, 1]);
    assert_eq!(get_ints(&results["signed"]), [-3, 0]);
    assert_eq!(get_ints(&results["number"]), [5, 2]);
    assert_eq!(get_floats(&results["mean"]), [0.5, 0.25]);
    assert_eq!(get_floats(&results["phase"]), [std::f64::consts::PI, 0.0]);
    assert_eq!(get_bools(&results["big"]), [1, 0]);
    assert_eq!(get_bools(&results["flipped"]), [0, 1, 0, 1, 0, 1]);
    assert_eq!(get_bools(&results["first"]), [1, 0]);
    assert_eq!(get_ints(&results["constant"]), [12, 12]);
    assert_eq!(results["number"].kind, OutputType::Uint);
    assert_eq!(results["number"].width, Some(3));
    assert_eq!(results["flipped"].shape, [3]);
    assert!(results["parity"].shape.is_empty());
}

#[test]
fn what_is_added_up_over_measurements_of_one_bit_takes_each_of_them() {
    let program = "qubit q; bit c; output int count; count = 0; \
        output int[4] word; word = 0; output array[int, 3] seen; \
        for int i in [0:2] { c = measure q; count += int(c); word[i] = c; seen[i] = count; }";
    let shots: [&[(&str, &[u8])]; 2] = [&[("c", &[1, 0, 1])], &[("c", &[0, 0, 1])]];
    let results = compute(program, &shots);
    assert_eq!(get_ints(&results["count"]), [2, 1]);
    assert_eq!(get_ints(&results["word"]), [5, 4]);
    assert_eq!(get_ints(&results["seen"]), [1, 1, 2, 0, 0, 1]);
    assert_eq!(results["seen"].shape, [3]);
}

#[test]
fn a_bit_that_was_copied_or_worked_out_is_in_the_output_of_it() {
    let program = "qubit[2] q; bit[2] c = measure q; output bit[2] d; d[0] = c[1]; \
        d[1] = c[0] & c[1]; bit[2] e = d; output bit[2] f; f = e; f ^= 3; \
        output bit unused;";
    let results = compute(program, &[&[("c[0]", &[1]), ("c[1]", &[1])]]);
    assert_eq!(get_bools(&results["d"]), [1, 1]);
    assert_eq!(get_bools(&results["f"]), [0, 0]);
    assert_eq!(get_bools(&results["unused"]), [0]);
}

#[test]
fn an_output_that_cannot_be_worked_out_is_refused() {
    let cases = [
        (
            "output int n;",
            ErrorKind::InvalidInput,
            "the output 'n' is given no value",
        ),
        (
            "output array[int, 2] a; a[0] = 1;",
            ErrorKind::InvalidInput,
            "the output 'a' is given no value",
        ),
        (
            "output duration d;",
            ErrorKind::Unsupported,
            "an 'output' is bits, a bool",
        ),
        (
            "qubit q; bit c = measure q; output bool b; b = int(c);",
            ErrorKind::InvalidInput,
            "is a number, not true or false",
        ),
        (
            "qubit q; bit c = measure q; output int n; if (c) { n = 1; }",
            ErrorKind::Unsupported,
            "a value given to 'n' in an 'if' on what is measured",
        ),
        (
            "qubit q; bit c = measure q; output int n; n = int(c); rx(n) q;",
            ErrorKind::Unsupported,
            "a value from 'n' is not converted yet",
        ),
        (
            "qubit q; bit c = measure q; array[int, 2] a; a[0] = int(c); rx(a[0]) q;",
            ErrorKind::Unsupported,
            "a value from 'a' is not converted yet",
        ),
    ];
    for (program, kind, message) in cases {
        let error = convert(program).expect_err(program);
        assert_eq!(error.kind, kind, "{program}: {error}");
        assert!(error.message.contains(message), "{program}: {error}");
    }
}

#[test]
fn a_shot_that_has_no_value_is_refused() {
    let cases = [
        (
            "qubit q; bit c = measure q; output int n; n = 1 / int(c);",
            ErrorKind::InvalidInput,
            "the output 'n' in shot 1: division by zero",
        ),
        (
            "qubit q; bit c = measure q; output uint[2] n; n = 4 - int(c);",
            ErrorKind::InvalidInput,
            "does not fit in uint[2]",
        ),
        (
            "qubit[2] q; bit[2] c; c[0] = measure q[0]; \
             if (c[0]) { c[1] = measure q[1]; } output int n; n = int(c);",
            ErrorKind::Unsupported,
            "was measured into in an 'if'",
        ),
    ];
    for (program, kind, message) in cases {
        let outputs = convert(program).unwrap_or_else(|error| panic!("{program}: {error}"));
        let error = outputs
            .compute(2, |_, _, _, shot| Ok(shot == 0))
            .expect_err(program);
        assert_eq!(error.kind, kind, "{program}: {error}");
        assert!(error.message.contains(message), "{program}: {error}");
    }
}

#[test]
fn a_side_that_does_not_decide_is_not_looked_at() {
    let program = "qubit q; bit c = measure q; output bool b; \
        b = bool(c) && 1 / int(c) == 1;";
    let results = compute(program, &[&[("c", &[0])], &[("c", &[1])]]);
    assert_eq!(get_bools(&results["b"]), [0, 1]);
}
