// This code is part of rfqontrol.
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

//! Tests of bits that are given a value, which is known while a program is converted, of bits
//! that a block declares, and of the bits of a whole number.

use rfqontrol_error::ErrorKind;
use rfqontrol_qasm::parse;
use rfqontrol_schedule::convert_to_schedule;
use serde_json::Value;

/// Each operation of a program as its name and the label it acquires under, if any.
fn get_operations(program: &str) -> Vec<String> {
    let tree = parse(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    let schedule = convert_to_schedule(&tree).unwrap_or_else(|error| panic!("{program}: {error}"));
    let schedule = serde_json::to_value(schedule).unwrap();
    let operations = schedule["operations"].as_array().unwrap();
    let get_text = |operation: &Value| {
        let name = operation["name"].as_str().unwrap();
        match operation.get("acq_label").and_then(Value::as_str) {
            Some(label) => format!("{name} {label}"),
            None => name.to_owned(),
        }
    };
    operations.iter().map(get_text).collect()
}

fn get_refusal(program: &str) -> (ErrorKind, String) {
    let tree = parse(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    let error = convert_to_schedule(&tree).expect_err(program);
    let shown = error.to_string();
    let (_, text) = shown.split_once(": ").unwrap();
    (error.kind, text.to_owned())
}

#[test]
fn a_bit_that_is_given_a_value_is_known_while_converting() {
    let cases = [
        ("qubit q; bit c = 1; if (c) x q; else y q;", "X"),
        ("qubit q; bit c = 0; if (c) x q; else y q;", "Y"),
        ("qubit q; bit c; c = true; if (c == 1) x q;", "X"),
        ("qubit q; bit c = 1; c ^= 1; if (!c) x q;", "X"),
        (
            "qubit q; bit c = 1; bool b = c; int n = c; if (b && n == 1) x q;",
            "X",
        ),
        ("qubit q; bit c = 1; let a = c; if (a) x q;", "X"),
        ("qubit q; if (bit(1) && bit[2](3) == 3) x q;", "X"),
        (
            "def f() -> int { return 1; } qubit q; bit c; c = f(); if (c) x q;",
            "X",
        ),
    ];
    for (program, operation) in cases {
        assert_eq!(get_operations(program), [operation], "{program}");
    }
}

#[test]
fn a_register_of_bits_is_a_whole_number_whose_first_bit_is_the_lowest() {
    let cases = [
        "qubit q; bit[4] c = \"0101\"; if (c[0] && !c[1] && c[2] && c == 5) x q;",
        "qubit q; bit[4] c = 5; c[1] = 1; if (c == 7) x q;",
        "qubit q; bit[4] c = 1; c[1:2] = 3; if (c == 7) x q;",
        "qubit q; bit[2] c = 2; bit[2] d = 3; if ((c & d) == 2) x q;",
        "qubit q; bit[4] c; for int i in [0:3] { c[i] = 1; } if (c == 15) x q;",
        "qubit q; bit[4] c = \"0011\"; if (c[2:3] == 0 && c[{0, 1}] == 3) x q;",
        "qubit q; bit[2] c = 2; let a = c[1]; if (a) x q;",
        "qubit q; bit[2] c = 2; switch (c) { case 2 { x q; } default { y q; } }",
    ];
    for program in cases {
        assert_eq!(get_operations(program), ["X"], "{program}");
    }
    assert_eq!(
        get_operations("qubit q; bit[2] c = 1; while (c != 3) { c = c + 1; x q; }"),
        ["X", "X"]
    );
}

#[test]
fn a_bit_is_what_it_was_last_given_or_measured_into() {
    // What is measured is not known here, so the cluster plays on it.
    assert_eq!(
        get_operations("qubit q; bit c = 1; c = measure q; if (c) x q;"),
        ["Measure c", "ConditionalOperation"]
    );
    assert_eq!(
        get_operations("qubit q; bit c; c = measure q; c = 0; if (c) x q; y q;"),
        ["Measure c", "Y"]
    );
}

#[test]
fn a_bit_that_is_given_another_is_what_that_one_was() {
    // Known bits are given one by one, however many they are.
    assert_eq!(
        get_operations(
            "qubit q; bit[70] big; big[69] = 1; big[0] = 0; bit[70] c = big; bit d = c[69];
             if (d && !c[0]) x q; else y q;"
        ),
        ["X"]
    );
    // A bit that is given one that was measured into is played on as that one is: the result
    // is under the bit that was measured into.
    assert_eq!(
        get_operations("qubit q; bit c = measure q; bit d = c; c = 0; if (d) x q;"),
        ["Measure c", "ConditionalOperation"]
    );
    // It keeps what it was given when the other is given something else.
    assert_eq!(
        get_operations("qubit q; bit c = 1; bit d = c; c = 0; if (d && !c) x q;"),
        ["X"]
    );
    // Bits that hold one measurement are one result: a condition on both is on one label.
    let program = "qubit q; bit c = measure q; bit d = c; if (c && d) x q; if (c != d) y q;";
    let tree = parse(program).unwrap();
    let schedule = serde_json::to_value(convert_to_schedule(&tree).unwrap()).unwrap();
    let operations = schedule["operations"].as_array().unwrap();
    assert_eq!(operations.len(), 2);
    assert_eq!(operations[1]["feedback_trigger_label"], "q0");
    assert_eq!(operations[1].get("other_feedback_trigger_labels"), None);
}

#[test]
fn bits_of_a_block_end_with_it_and_are_returned_under_their_name() {
    assert_eq!(
        get_operations("qubit q; for int i in [0:1] { bit b = measure q; }"),
        ["Measure b", "Measure b"]
    );
    assert_eq!(get_operations("qubit q; { bit b = 1; if (b) x q; }"), ["X"]);
    // The bit of the second block is another one, with no value.
    assert_eq!(
        get_operations("qubit q; { bit b = 1; } { bit b; b = measure q; if (b) x q; }"),
        ["Measure b", "ConditionalOperation"]
    );
    assert_eq!(
        get_operations(
            "def f(qubit q) -> int { bit b = 1; if (b) { x q; } return 1; } qubit q; f(q);"
        ),
        ["X"]
    );
}

#[test]
fn bits_declared_while_others_of_their_name_are_in_use_are_returned_with_a_number() {
    assert_eq!(
        get_operations(
            "def f(qubit q, int n) { bit b = measure q; if (n > 0) { f(q, n - 1); } } \
             qubit q; f(q, 1);"
        ),
        ["Measure b", "Measure b#2"]
    );
    assert_eq!(
        get_operations("qubit q; bit b; def f(qubit q) { bit[2] b; b[1] = measure q; } f(q);"),
        ["Measure b#2[1]"]
    );
}

#[test]
fn a_bit_of_a_whole_number_is_read_and_given_a_value() {
    let cases = [
        "qubit q; int n = 5; n[1] = 1; if (n == 7 && n[0] && !n[3]) x q;",
        "qubit q; uint[4] n = 0; n[3] = 1; if (n == 8) x q;",
        // The highest bit of an int is its sign.
        "qubit q; int[4] n = 0; n[3] = 1; if (n == -8) x q;",
        "qubit q; int[4] n = 0; n[-1] = 1; n[0] |= 1; if (n == -7) x q;",
    ];
    for program in cases {
        assert_eq!(get_operations(program), ["X"], "{program}");
    }
}

#[test]
fn a_value_that_is_no_bit_is_invalid_input_with_its_place() {
    let cases = [
        (
            "bit c = 2;",
            "line 1, column 9: the value that 'c' is given is 2, and a bit is 0 or 1",
        ),
        (
            "bit c = 1.5;",
            "line 1, column 9: the value that 'c' is given is a number, not a bit",
        ),
        (
            "bit[2] c = \"011\";",
            "line 1, column 12: the value that 'c' is given is a string of 3 bits, not 2 bits",
        ),
        (
            "bit[2] c = 4;",
            "line 1, column 12: the value that 'c' is given is 4, which does not fit in 2 bits",
        ),
        (
            "bit[2] c = true;",
            "line 1, column 12: the value that 'c' is given is true or false, not a whole \
             number or a string of bits, which 2 bits are given",
        ),
        (
            "bit[3] d = 1; bit[2] c = d;",
            "line 1, column 26: the value that 'c' is given is 3 bits, not 2 bits",
        ),
        ("bit c; c ^= 1;", "line 1, column 8: 'c' has no value yet"),
        (
            "bit[2] c = 1; int n = c[5];",
            "line 1, column 25: 'c' has 2 members; there is no 5",
        ),
        (
            "qubit q; bit c; if (c) x q;",
            "line 1, column 21: an 'if' on 'c', which was given no value and nothing was \
             measured into",
        ),
        (
            "int n = 1; n[70] = 1;",
            "line 1, column 14: 'n' has 64 bits, and no bit 70",
        ),
        (
            "float f = 1.0; f[0] = 1;",
            "line 1, column 16: 'f' is a float, which has no bits to index",
        ),
        (
            "int n = 1; n[0] = 2;",
            "line 1, column 12: the value that a bit of 'n' is given is 2, and a bit is 0 or 1",
        ),
        ("int n; n[0] = 1;", "line 1, column 8: 'n' has no value yet"),
        (
            "const int n = 1; n[0] = 1;",
            "line 1, column 18: 'n' is a constant, and is given no other value",
        ),
    ];
    for (program, message) in cases {
        assert_eq!(
            get_refusal(program),
            (ErrorKind::InvalidInput, message.to_owned()),
            "{program}"
        );
    }
}

#[test]
fn a_value_from_what_is_measured_is_unsupported_with_its_place() {
    let cases = [
        (
            "qubit q; bit c; bit d; c = measure q; d = !c;",
            "line 1, column 44: a value from 'c' is not converted yet: what is measured is not \
             known before the program is run",
        ),
        (
            "qubit q; bit c = measure q; c ^= 1;",
            "line 1, column 29: a value from 'c' is not converted yet: what is measured is not \
             known before the program is run",
        ),
        (
            "qubit q; bit c = measure q; bit d = 0; if (c) { d = 1; }",
            "line 1, column 49: a value given to 'd' in an 'if' on what is measured is not \
             converted yet",
        ),
        (
            "bit[70] c = 1;",
            "line 1, column 13: a whole number given to more than 63 bits is not converted \
             yet: give a string of bits",
        ),
        (
            "int n = 1; n[0:1] = 1;",
            "line 1, column 12: several bits of 'n' at once are not converted yet: a bit of it \
             is 'n[0]'",
        ),
        (
            "qubit q; { bit c = 1; { bit c = 0; } }",
            "line 1, column 29: 'c' hides a qubit, a bit or an alias, which is not converted yet",
        ),
    ];
    for (program, message) in cases {
        assert_eq!(
            get_refusal(program),
            (ErrorKind::Unsupported, message.to_owned()),
            "{program}"
        );
    }
}
