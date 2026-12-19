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

//! When each statement of a program starts: as soon as what it is on is free.

//! Tests of the conversion of `for` loops and `if` statements, which are worked out while a
//! program is converted.

use rfqontrol_error::{Error, ErrorKind};
use rfqontrol_qasm::parse;
use rfqontrol_schedule::convert_to_schedule;
use serde_json::Value;

/// Each operation of a program as its name and what it is on or how long or large it is.
fn get_operations(program: &str) -> Vec<String> {
    let tree = parse(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    let schedule = convert_to_schedule(&tree).unwrap_or_else(|error| panic!("{program}: {error}"));
    let schedule = serde_json::to_value(schedule).unwrap();
    let operations = schedule["operations"].as_array().unwrap();
    operations
        .iter()
        .map(|operation| {
            let name = operation["name"].as_str().unwrap();
            let detail = [
                "qubit",
                "qubits",
                "qC",
                "qT",
                "theta",
                "duration",
                "acq_label",
            ]
            .iter()
            .filter_map(|key| operation.get(*key))
            .map(|value| match value {
                Value::String(text) => text.clone(),
                Value::Array(items) => {
                    let names: Vec<&str> = items.iter().filter_map(Value::as_str).collect();
                    names.join(",")
                }
                Value::Number(number) => {
                    let rounded = (number.as_f64().unwrap() * 1e9).round() / 1e9;
                    rounded.to_string()
                }
                other => other.to_string(),
            });
            let detail: Vec<String> = detail.collect();
            format!("{name} {}", detail.join(" "))
        })
        .collect()
}

/// What an error says, with its place and without its kind.
fn get_text(error: &Error) -> String {
    let shown = error.to_string();
    let (_, text) = shown.split_once(": ").unwrap();
    text.to_owned()
}

fn get_refusal(program: &str) -> (ErrorKind, String) {
    let tree = parse(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    let error = convert_to_schedule(&tree).expect_err(program);
    (error.kind, get_text(&error))
}

#[test]
fn a_for_over_a_range_runs_its_body_for_each_number_to_the_end() {
    assert_eq!(
        get_operations("qubit[4] q; for int i in [0:3] { x q[i]; }"),
        ["X q0", "X q1", "X q2", "X q3"]
    );
    assert_eq!(
        get_operations("qubit[7] q; for uint[8] i in [0:3:6] x q[i];"),
        ["X q0", "X q3", "X q6"]
    );
    assert_eq!(
        get_operations("qubit[7] q; for int i in [6:-2:1] x q[i];"),
        ["X q6", "X q4", "X q2"]
    );
    // A range that does not reach its end is run no times.
    assert_eq!(
        get_operations("qubit[4] q; for int i in [3:0] x q[i]; y q[0];"),
        ["Y q0"]
    );
    assert_eq!(
        get_operations("qubit q; const int n = 2; for int i in [1:n] rx(pi / i) q;"),
        ["Rxy q0 180", "Rxy q0 90"]
    );
}

#[test]
fn a_for_over_a_set_runs_its_body_for_each_value() {
    assert_eq!(
        get_operations("qubit[4] q; for int i in {3, 0, 3} { x q[i]; }"),
        ["X q3", "X q0", "X q3"]
    );
    assert_eq!(
        get_operations("qubit q; for float t in {0.5, 1} rx(t * pi) q;"),
        ["Rxy q0 90", "Rxy q0 180"]
    );
    assert_eq!(
        get_operations("qubit q; for duration d in {20ns, 2 * 20ns} delay[d] q;"),
        ["IdlePulse 0.00000002", "IdlePulse 0.00000004"]
    );
    assert_eq!(
        get_operations("qubit q; for angle a in {pi} { rz(a) q; }"),
        ["Rz q0 180"]
    );
}

#[test]
fn loops_nest_and_their_variables_end_with_them() {
    assert_eq!(
        get_operations(
            "qubit[3] q; bit[3] c;
const int i = 2;
for int i in [0:1] {
    for int j in [i:1] { cz q[i], q[j + 1]; }
    const int k = i + 1;
    c[k] = measure q[k];
}
x q[i];"
        ),
        [
            "CZ q0 q1",
            "CZ q0 q2",
            "Measure q1 c[1]",
            "CZ q1 q2",
            "Measure q2 c[2]",
            // The constant of the program is the one that is left.
            "X q2",
        ]
    );
}

#[test]
fn an_end_in_a_loop_ends_the_program() {
    assert_eq!(
        get_operations(
            "qubit[3] q; for int i in [0:2] { x q[i]; if (i == 1) { end; } y q[i]; } z q[0];"
        ),
        ["X q0", "Y q0", "X q1"]
    );
}

#[test]
fn an_if_does_the_side_its_condition_picks() {
    let cases = [
        ("true", "x"),
        ("false", "y"),
        ("!false", "x"),
        ("n == 3", "x"),
        ("n != 3", "y"),
        ("n < 3", "y"),
        ("n <= 3", "x"),
        ("n > 2.5", "x"),
        ("n >= 4", "y"),
        ("n == 3.0", "x"),
        ("n > 2 && n < 3", "y"),
        ("n > 2 || n / 0 == 1", "x"),
        ("!(n > 2) || true", "x"),
        ("20ns < 1us", "x"),
        ("pi > 3 && pi < 4", "x"),
        ("n % 2 == 1", "x"),
    ];
    for (condition, expected) in cases {
        let program = format!("qubit q; const int n = 3; if ({condition}) x q; else y q;");
        let expected = format!("{} q0", expected.to_uppercase());
        assert_eq!(get_operations(&program), [expected], "{condition}");
    }
    // With no else, a condition that does not hold does nothing.
    assert_eq!(
        get_operations("qubit q; if (1 > 2) { x q; } z q;"),
        ["Z q0"]
    );
    // What a side declares ends with it.
    assert_eq!(
        get_operations(
            "qubit q; const float a = pi; if (true) { const float a = pi / 2; rx(a) q; } rx(a) q;"
        ),
        ["Rxy q0 90", "Rxy q0 180"]
    );
}

#[test]
fn a_loop_or_a_branch_that_makes_no_sense_is_invalid_input_with_its_place() {
    let cases = [
        (
            "qubit q; for int i in [0:0:3] x q;",
            "line 1, column 26: the step of a range is not 0",
        ),
        (
            "qubit q; for int i in [:3] x q;",
            "line 1, column 24: the range of a 'for' has a start and an end",
        ),
        (
            "qubit q; for int i in [0:] x q;",
            "line 1, column 24: the range of a 'for' has a start and an end",
        ),
        (
            "qubit q; for int i in [0:1.5] x q;",
            "line 1, column 26: expected a whole number",
        ),
        (
            "qubit[2] q; for int i in [0:2] x q[i];",
            "line 1, column 36: 'q' has 2 members; there is no 2",
        ),
        (
            "qubit q; for int i in [0:n] x q;",
            "line 1, column 26: 'n' is not a constant",
        ),
        (
            "qubit q; for int i in {0.5} x q;",
            "line 1, column 18: a value of the loop variable 'i' is not a whole number",
        ),
        (
            "qubit q; for uint i in {-1} x q;",
            "line 1, column 19: a value of the loop variable 'i' is -1, and a uint is not negative",
        ),
        (
            "qubit q; for int[2] i in [0:9] x q;",
            "line 1, column 21: a value of the loop variable 'i' is 2, which does not fit in int[2]",
        ),
        (
            "qubit q; for int i in [0:2000000] x q;",
            "line 1, column 10: a 'for' runs its body at most 1000000 times, not 2000001",
        ),
        (
            "qubit q; for int i in [1:1000] for int j in [1:1000] for int k in [1:2] { }",
            "the loops of the program run their bodies more than 1000000 times",
        ),
        (
            "qubit q; if (1ns < 2) x q;",
            "line 1, column 14: a duration is compared with a duration, not a number",
        ),
        (
            "qubit q; if (n > 2) x q;",
            "line 1, column 14: 'n' is not a constant",
        ),
        (
            "qubit q; if (true) { const int n = 1; } rx(n) q;",
            "line 1, column 44: 'n' is not a constant",
        ),
        (
            "qubit q; for int i in [0:1] { } rx(i) q;",
            "line 1, column 36: 'i' is not a constant",
        ),
        (
            "qubit q; for int i in [0:1] { const int i = 2; }",
            "line 1, column 41: 'i' is declared twice",
        ),
    ];
    for (program, message) in cases {
        let (kind, text) = get_refusal(program);
        assert_eq!(kind, ErrorKind::InvalidInput, "{program}: {text}");
        assert!(text.contains(message), "{program}: {text}");
    }
}

#[test]
fn what_is_not_worked_out_while_converting_is_unsupported_with_its_place() {
    let cases = [
        (
            "qubit q; bit c; c = measure q; if (c) x q;",
            "line 1, column 36: an 'if' on 'c' is not converted yet: a condition is of constants, not of what is measured",
        ),
        (
            "qubit q; bit[2] c; if (c[0] == 1) x q;",
            "line 1, column 24: an 'if' on 'c' is not converted yet",
        ),
        (
            "qubit q; bit[2] c; if (int(c) == 1) x q;",
            "line 1, column 28: an 'if' on 'c' is not converted yet",
        ),
        (
            "qubit q; if (1) x q;",
            "line 1, column 14: a condition is true, false, or a comparison of constants, with !, && and ||",
        ),
        ("qubit q; if (1 & 1 == 1) x q;", "line 1, column 14: "),
        ("qubit q; array[int, 2] a = {0, 1}; for int i in a x q;", ""),
        (
            "qubit q; bit[2] c; for bit b in c x q;",
            "line 1, column 33: a 'for' over an array or a register is not converted yet",
        ),
        (
            "qubit q; for bool b in {1} x q;",
            "line 1, column 14: the loop variable 'b' is not a float, an angle, an int, a uint or a duration",
        ),
        (
            "qubit q; for int q in [0:1] { }",
            "line 1, column 18: 'q' hides a qubit or a bit, which is not converted yet",
        ),
        (
            "qubit q; for int i in [0:1] { break; }",
            "line 1, column 31: 'break' is not converted yet",
        ),
        (
            "qubit q; for int i in [0:1] { continue; }",
            "line 1, column 31: 'continue' is not converted yet",
        ),
        (
            "qubit q; while (true) { x q; }",
            "line 1, column 10: 'while' is not converted yet",
        ),
        (
            "qubit q; for int i in [0:1] { bit b; }",
            "line 1, column 31: a bit that is declared in a block is not converted yet",
        ),
        (
            "qubit q; switch (1) { case 1 { x q; } }",
            "line 1, column 10: 'switch' is not converted yet",
        ),
    ];
    for (program, message) in cases {
        let (kind, text) = get_refusal(program);
        assert_eq!(kind, ErrorKind::Unsupported, "{program}: {text}");
        assert!(text.contains(message), "{program}: {text}");
    }
}
