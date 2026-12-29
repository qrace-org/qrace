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

//! When each statement of a program starts: as soon as what it is on is free.

//! Tests of the conversion of subroutines, which are done where they are called while a
//! program is converted.

use qrace_control_error::{Error, ErrorKind};
use qrace_control_qasm::parse;
use qrace_control_schedule::convert_to_schedule;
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
fn a_subroutine_is_its_body_on_what_it_is_given() {
    assert_eq!(
        get_operations(
            "def prepare(qubit q, float theta) { reset q; rx(theta) q; }
qubit[2] q; prepare(q[1], pi / 2); prepare(q[0], pi);"
        ),
        ["Reset q1", "Rxy q1 90", "Reset q0", "Rxy q0 180"]
    );
    // A register, and a part of one.
    assert_eq!(
        get_operations(
            "def pair(qubit[2] r) { cz r[0], r[1]; x r; }
qubit[3] q; pair(q[1:2]); let a = q[0] ++ q[2]; pair(a);"
        ),
        ["CZ q1 q2", "X q1", "X q2", "CZ q0 q2", "X q0", "X q2"]
    );
    // No arguments, and a hardware qubit.
    assert_eq!(
        get_operations("def flip() { x $1; } flip(); flip();"),
        ["X q1", "X q1"]
    );
    // The size of a register is of the constants of the program.
    assert_eq!(
        get_operations("const int n = 2; def all(qubit[n] r) { h r; } qubit[2] q; all(q);"),
        ["H q0", "H q1"]
    );
}

#[test]
fn a_subroutine_returns_a_value() {
    assert_eq!(
        get_operations(
            "def double(int n) -> int { return 2 * n; }
qubit[9] q; int m = double(3); x q[m]; m = double(m - 2); x q[m]; m -= double(2); x q[m];
const int k = double(1); x q[k];"
        ),
        ["X q6", "X q8", "X q4", "X q2"]
    );
    assert_eq!(
        get_operations(
            "def half(angle a) -> angle { return a / 2; }
def wait(int n) -> duration { return n * 20ns; }
def is_odd(int n) -> bool { return n % 2 == 1; }
qubit q; angle t = half(pi); rx(t) q; duration d = wait(2); delay[d] q;
bool odd = is_odd(3); if (odd) x q;"
        ),
        ["Rxy q0 90", "IdlePulse 0.00000004", "X q0"]
    );
    // What it returns is of the type it says: a whole number is a float here.
    assert_eq!(
        get_operations(
            "def one() -> float { return 1; } qubit q; float t = one(); rx(t / 2 * pi) q;"
        ),
        ["Rxy q0 90"]
    );
    // A value that is returned and not kept.
    assert_eq!(
        get_operations("def both(qubit q) -> int { x q; return 1; } qubit q; both(q);"),
        ["X q0"]
    );
}

#[test]
fn a_subroutine_is_called_in_a_gate_definition_and_in_a_size() {
    let cases = [
        (
            "def half(float t) -> float { return t / 2; } gate g(t) a { rx(half(t)) a; }
             qubit[2] q; g(pi) q[0]; inv @ g(pi) q[0]; pow(2) @ g(pi) q[1];",
            vec!["Rxy q0 90", "Rxy q0 -90", "Rxy q1 90", "Rxy q1 90"],
        ),
        // A definition that uses one that calls is done gate by gate too.
        (
            "def two() -> int { return 2; } gate g a { rx(pi / two()) a; } gate h a { g a; x a; }
             qubit q; h q;",
            vec!["Rxy q0 90", "X q0"],
        ),
        (
            "def two() -> int { return 2; } qubit[two()] q; bit[two()] c; int[4 * two()] n = 1;
             array[int, two()] a = {0, 1}; c[1] = 1; if (c[1] && uint[two()](3) == 3) x q[a[n]];",
            vec!["X q1"],
        ),
    ];
    for (program, operations) in cases {
        let converted = get_operations(program);
        let converted: Vec<&str> = converted.iter().map(|name| name.trim()).collect();
        assert_eq!(converted, operations, "{program}");
    }
}

#[test]
fn a_subroutine_is_given_bits_as_it_is_given_any_value() {
    let cases = [
        // Bits that are known, and values that bits are given.
        (
            "def f(bit b, qubit a) { if (b) x a; else y a; } qubit q; bit c = 1; f(c, q); f(0, q); f(true, q);",
            vec!["X q0", "Y q0", "X q0"],
        ),
        (
            "def f(bit[2] b, qubit a) { if (b[1]) x a; if (b == 2) y a; } qubit q; bit[3] c = \"101\"; f(c[1:2], q); f(1, q); f(\"10\", q);",
            vec!["X q0", "Y q0", "X q0", "Y q0"],
        ),
        // What the body gives its bit is not given to the one of the call.
        (
            "def f(bit b) { b = 0; } qubit q; bit c = 1; f(c); if (c) x q;",
            vec!["X q0"],
        ),
        // A bit that was measured into is played on in the body.
        (
            "def f(bit b, qubit a) { if (b) x a; } qubit q; bit c = measure q; f(c, q);",
            vec!["Measure q0 c", "ConditionalOperation"],
        ),
        (
            "def f(bit[2] b, qubit a) { if (b[0] && b[1]) x a; } qubit[3] q; bit[2] c = measure q[0:1]; f(c, q[2]);",
            vec!["Schedule", "ConditionalOperation"],
        ),
    ];
    for (program, operations) in cases {
        let converted = get_operations(program);
        let converted: Vec<&str> = converted.iter().map(|name| name.trim()).collect();
        assert_eq!(converted, operations, "{program}");
    }
}

#[test]
fn a_subroutine_returns_bits_that_are_not_a_measurement() {
    let cases = [
        (
            "def f() -> bit { return 1; } qubit q; bit c = f(); if (c) x q; if (f()) y q; int n = f() + 1; rx(n * pi / 2) q;",
            vec!["X q0", "Y q0", "Rxy q0 180"],
        ),
        (
            "def f(bit b) -> bit { return !b; } qubit q; bit c; c = f(0); if (c && !f(c)) x q;",
            vec!["X q0"],
        ),
        (
            "def f(int n) -> bit[3] { return n; } qubit q; bit[3] c = f(5); if (c[2] && !c[1] && f(4) == 4) x q;",
            vec!["X q0"],
        ),
        (
            "def f() -> bit[2] { bit[2] d = \"10\"; return d; } qubit q; bit[4] c; c[2:3] = f(); if (c[3] && !c[2]) x q;",
            vec!["X q0"],
        ),
        // A bit that was measured into is returned as what it is: the result is under the
        // bit that the subroutine measured into.
        (
            "def f(qubit a) -> bit { bit d = measure a; return d; } qubit q; bit c = f(q); if (c) x q;",
            vec!["Measure q0 d", "ConditionalOperation"],
        ),
        (
            "def f(bit b) -> bit { return b; } qubit q; bit c = measure q; bit d = f(c); if (d) x q;",
            vec!["Measure q0 c", "ConditionalOperation"],
        ),
    ];
    for (program, operations) in cases {
        let converted = get_operations(program);
        let converted: Vec<&str> = converted.iter().map(|name| name.trim()).collect();
        assert_eq!(converted, operations, "{program}");
    }
}

#[test]
fn bits_that_a_subroutine_is_not_given_or_does_not_return_are_invalid_input() {
    let cases = [
        (
            "def f(bit[2] b) { } f(5);",
            "line 1, column 23: the argument 'b' of 'f' is 5, which does not fit in 2 bits",
        ),
        (
            "def f(bit[2] b) { } bit[3] c; f(c);",
            "line 1, column 33: the argument 'b' of 'f' is 3 bits, not 2 bits",
        ),
        (
            "def f(bit b) { } f(2.5);",
            "line 1, column 20: the argument 'b' of 'f' is a number, not a bit",
        ),
        (
            "def f(bit[0] b) { } f(1);",
            "line 1, column 10: a size is between 1 and",
        ),
        (
            "def f() -> bit[2] { return 1; } bit c = f();",
            "line 1, column 41: 'f' returns 2 bits, and 1 bit is given them",
        ),
        (
            "def f() -> bit { return 2; } bit c = f();",
            "line 1, column 25: what 'f' returns is 2, and a bit is 0 or 1",
        ),
        (
            "def f() -> bit[2] { return \"101\"; } bit[2] c = f();",
            "line 1, column 28: what 'f' returns is a string of 3 bits, not 2 bits",
        ),
        (
            "def f() -> bit { } bit c = f();",
            "line 1, column 28: the subroutine 'f' ended without the bits it returns",
        ),
        (
            "def f(bit b, qubit a) { if (b) x a; } qubit q; bit c; f(c, q);",
            "line 1, column 29: an 'if' on 'b', which was given no value and nothing was measured into",
        ),
    ];
    for (program, expected) in cases {
        let (kind, message) = get_refusal(program);
        assert_eq!(kind, ErrorKind::InvalidInput, "{program}: {message}");
        assert!(message.contains(expected), "{program}: {message}");
    }
}

#[test]
fn a_return_leaves_the_subroutine_through_its_loops() {
    assert_eq!(
        get_operations(
            "def first(int limit, qubit[8] r) -> int {
    for int i in [0:7] {
        while (true) {
            if (i * i > limit) return i;
            x r[i];
            break;
        }
    }
    return -1;
}
qubit[8] q; int n = first(5, q); y q[n]; int none = first(100, q[0:7]);"
        ),
        [
            "X q0", "X q1", "X q2", "Y q3", "X q0", "X q1", "X q2", "X q3", "X q4", "X q5", "X q6",
            "X q7"
        ]
    );
    // A return of nothing, and what follows the call is done.
    assert_eq!(
        get_operations(
            "def some(int n, qubit q) { if (n == 0) return; x q; }
qubit q; some(0, q); some(1, q); y q;"
        ),
        ["X q0", "Y q0"]
    );
}

#[test]
fn a_subroutine_returns_a_measurement_into_the_bits_it_is_assigned_to() {
    assert_eq!(
        get_operations(
            "def parity(qubit a, qubit b) -> bit { cx a, b; return measure b; }
qubit[2] q; bit c; bit[2] r;
c = parity(q[0], q[1]);
r[1] = parity(q[1], q[0]);
bit d = parity(q[0], q[1]);"
        ),
        [
            "CNOT q0 q1",
            "Measure q1 c",
            "CNOT q1 q0",
            "Measure q0 r[1]",
            "CNOT q0 q1",
            "Measure q1 d"
        ]
    );
    // Called on its own, it measures into no bit.
    let operations =
        get_operations("def read(qubit q) -> bit { return measure q; } qubit q; read(q);");
    assert_eq!(operations.len(), 1);
    assert!(operations[0].starts_with("Measure q0"), "{operations:?}");
    assert!(!operations[0].contains("c"), "{operations:?}");
}

#[test]
fn subroutines_call_one_another_and_themselves() {
    assert_eq!(
        get_operations(
            "def count(int n, qubit q) { if (n == 0) return; x q; count(n - 1, q); }
def twice(qubit q) { count(2, q); }
qubit q; twice(q);"
        ),
        ["X q0", "X q0"]
    );
    assert_eq!(
        get_operations(
            "def factorial(int n) -> int {
    if (n <= 1) { return 1; }
    int rest = factorial(n - 1);
    return n * rest;
}
qubit[25] q; int n = factorial(4); x q[n];"
        ),
        ["X q24"]
    );
}

#[test]
fn a_subroutine_sees_its_arguments_and_the_constants_of_the_program() {
    // An argument is a copy: what the body gives it does not reach the caller.
    assert_eq!(
        get_operations(
            "def bump(int n, qubit[3] r) { n += 1; x r[n]; }
qubit[3] q; int m = 0; bump(m, q); bump(m, q); y q[m];"
        ),
        ["X q1", "X q1", "Y q0"]
    );
    // A constant of the program is seen, and a name inside hides one outside.
    assert_eq!(
        get_operations(
            "const float turn = pi; qubit q; bit c;
def spin(qubit q) { int c = 2; rx(turn / c) q; }
spin(q);"
        ),
        ["Rxy q0 90"]
    );
    // An end in a subroutine ends the program.
    assert_eq!(
        get_operations("def stop(qubit q) { x q; end; } qubit q; stop(q); y q;"),
        ["X q0"]
    );
}

#[test]
fn a_call_that_makes_no_sense_is_invalid_input_with_its_place() {
    let cases = [
        (
            "def f(int n) { } f();",
            "line 1, column 18: 'f' takes 1 argument, not 0",
        ),
        (
            "def f(int n) { } f(1.5);",
            "line 1, column 20: the value of the argument 'n' is not a whole number",
        ),
        (
            "def f(qubit a) { } qubit[2] q; f(q);",
            "line 1, column 34: 'a' is given one qubit, not a register",
        ),
        (
            "def f(qubit[2] a) { } qubit[3] q; f(q);",
            "line 1, column 37: 'a' is given a register of 2 qubits, not one of 3",
        ),
        (
            "def f(qubit[2] a) { } qubit[3] q; f(q[0]);",
            "line 1, column 37: 'a' is given a register of 2 qubits, not one qubit",
        ),
        (
            "g();",
            "line 1, column 1: there is no subroutine named 'g': one is defined before it is called",
        ),
        // In an expression too.
        (
            "qubit q; rx(foo(1)) q;",
            "line 1, column 13: there is no function or subroutine named 'foo': a subroutine is defined before it is called",
        ),
        (
            "int n = later(); def later() -> int { return 1; }",
            "line 1, column 9: there is no function or subroutine named 'later': a subroutine is defined before it is called",
        ),
        (
            "f();\ndef f() { x $0; }",
            "line 1, column 1: there is no subroutine named 'f': one is defined before it is called",
        ),
        (
            "int n = 1; n();",
            "line 1, column 12: there is no subroutine named 'n': one is defined before it is called",
        ),
        (
            "gate g a { x a; } g($0);",
            "line 1, column 19: 'g' is a gate, which is written with its qubits: 'g q;'",
        ),
        (
            "def f(qubit a) { } bit c; f(c);",
            "line 1, column 29: 'a' is given qubits, not bits",
        ),
        (
            "def f(qubit a, qubit b) { } qubit[2] q; f(q[0], q[0]);",
            "line 1, column 41: 'f' is given one qubit twice",
        ),
        (
            "def f(qubit a) { } f(1);",
            "line 1, column 22: the argument 'a' of 'f' is a qubit or a register of qubits",
        ),
        (
            "def f() { return 1; } f();",
            "line 1, column 11: the subroutine 'f' returns nothing",
        ),
        (
            "def f() -> int { return; } f();",
            "line 1, column 18: the subroutine 'f' returns a value",
        ),
        (
            "def f(int n) -> int { if (n > 0) return 1; } int m = f(0);",
            "line 1, column 54: the subroutine 'f' ended without the value it returns",
        ),
        (
            "def f() -> int { return 1.5; } int m = f();",
            "line 1, column 25: what 'f' returns is not a whole number",
        ),
        (
            "def f() { } int m = f();",
            "line 1, column 21: the subroutine 'f' returns no value",
        ),
        (
            "def f(qubit q) -> int { return measure q; } qubit q; f(q);",
            "line 1, column 25: a measurement is returned as a bit",
        ),
        (
            "def f(qubit[2] r) -> bit { return measure r; } qubit[2] q; bit c; c = f(q);",
            "line 1, column 28: 2 qubits are measured into 1 bit",
        ),
        (
            "float t = pi; def f(qubit q) { rx(t) q; } qubit q; f(q);",
            "line 1, column 35: 't' is not seen here: a gate definition, a calibration and a subroutine see only the constants of the program",
        ),
        (
            "qubit q; def f() { x q; } f();",
            "line 1, column 22: 'q' is not seen here: a subroutine sees its arguments and the constants of the program",
        ),
        (
            "qubit q; bit c; def f(qubit a) { c = measure a; } f(q);",
            "line 1, column 34: 'c' is not seen here: a subroutine sees its arguments and the constants of the program",
        ),
        (
            "def f() { } def f() { }",
            "line 1, column 17: 'f' is declared twice",
        ),
        (
            "gate f a { } def f() { }",
            "line 1, column 18: 'f' is declared twice",
        ),
        (
            "def f(int a, qubit a) { }",
            "line 1, column 20: the subroutine 'f' has 'a' twice",
        ),
        (
            "def f(int n) { int n = 1; } f(1);",
            "line 1, column 20: 'n' is declared twice",
        ),
        (
            "def f() { } for int i in [1:600000] { f(); }",
            "the bodies of the loops and subroutines of the program are run more than 1000000 times",
        ),
    ];
    let mut differences = Vec::new();
    for (program, expected) in cases {
        let (kind, message) = get_refusal(program);
        if kind != ErrorKind::InvalidInput || !message.contains(expected) {
            differences.push(format!(
                "{program}\n  expected {expected}\n  actual   {kind:?} {message}"
            ));
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn a_call_that_is_not_converted_yet_is_unsupported_with_its_place() {
    let cases = [
        // What a subroutine measures is not known before the program is run.
        (
            "def mm(qubit r) -> bit { return measure r; } qubit q; int v = mm(q);",
            "line 1, column 63: a value from what 'mm' measures is not converted yet: what is measured is not known before the program is run",
        ),
        (
            "def mm(qubit r) -> bit { return measure r; } qubit q; if (mm(q)) { }",
            "line 1, column 59: a value from what 'mm' measures is not converted yet",
        ),
        (
            "def mm(qubit r) -> bit { return measure r; } qubit q; rx(mm(q)) q;",
            "line 1, column 58: a value from what 'mm' measures is not converted yet",
        ),
        (
            "def f(int n) -> int { return n; } gate g a { rx(f(1)) a; } qubit q; pow(0.5) @ g q;",
            "line 1, column 49: a call of the subroutine 'f' is not converted yet here: in the size of an argument, or in a gate that is worked out as one gate, with a power that is not a whole number or more controls than a gate has",
        ),
        (
            "def f(int n) -> int { return n; } def g(qubit[f(2)] r) { } qubit[2] q; g(q);",
            "line 1, column 46: a call of the subroutine 'f' is not converted yet here",
        ),
        (
            "def f(qubit r) -> bit { bit d = measure r; return d; } qubit q; if (f(q)) { }",
            "line 1, column 69: a value from the bits that 'f' returns is not converted yet when they are measured, or more than a whole number holds. Give them to bits first, as 'c = f(...);' does",
        ),
        (
            "def f() { f(); } f();",
            "subroutines that call one another more than 64 deep",
        ),
        (
            "def f() -> complex { return 1.0; } f();",
            "line 1, column 12: what 'f' returns is not a float, an angle, an int, a uint, a bool or a duration",
        ),
        (
            "extern f(int) -> int;",
            "line 1, column 1: 'extern f' is not of a built-in function: only those, such as the ones that make waveforms and captures, can be declared",
        ),
        (
            "qubit q; bit c; c = measure q; def f(int n) { } f(int(c));",
            "line 1, column 55: a value from 'c' is not converted yet",
        ),
    ];
    let mut differences = Vec::new();
    for (program, expected) in cases {
        let (kind, message) = get_refusal(program);
        if kind != ErrorKind::Unsupported || !message.contains(expected) {
            differences.push(format!(
                "{program}\n  expected {expected}\n  actual   {kind:?} {message}"
            ));
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn a_call_in_an_expression_is_done_before_the_expression_is_worked_out() {
    let subroutines = "def double(int n) -> int { return 2 * n; }
def half(float t) -> float { return t / 2; }
qubit[4] q;";
    let cases: [(&str, &[&str]); 9] = [
        ("rx(half(pi)) q[double(1)];", &["Rxy q2 90"]),
        (
            "int n = double(1) + double(2); if (n == 6) x q[0];",
            &["X q0"],
        ),
        ("if (double(3) == 6 && half(1.0) < 1) x q[0];", &["X q0"]),
        ("for int i in [1:double(1)] { x q[i]; }", &["X q1", "X q2"]),
        (
            "for int i in {double(0), double(1)} { x q[i]; }",
            &["X q0", "X q2"],
        ),
        (
            "int n = 0; while (double(n) < 4) { n += 1; } x q[n];",
            &["X q2"],
        ),
        (
            "switch (double(1)) { case 1 { x q[0]; } case double(1) { y q[0]; } }",
            &["Y q0"],
        ),
        ("delay[double(10) * 1ns] q[0];", &["IdlePulse 0.00000002"]),
        ("x q[double(double(1)) - double(1)];", &["X q2"]),
    ];
    for (statements, expected) in cases {
        let program = format!("{subroutines}\n{statements}");
        assert_eq!(get_operations(&program), expected, "{statements}");
    }
    // A call in the argument of a call, in a gate modifier and in what is returned.
    assert_eq!(
        get_operations(
            "def double(int n) -> int { return 2 * n; }
def fib(int n) -> int { if (n < 2) { return n; } return fib(n - 1) + fib(n - 2); }
qubit[4] q;
if (fib(double(5)) == 55) x q[0];
pow(double(1)) @ rx(pi / 4) q[1];"
        ),
        ["X q0", "Rxy q1 45", "Rxy q1 45"]
    );
}

#[test]
fn the_calls_of_an_expression_are_done_in_the_order_they_are_written() {
    let subroutines = "def first(qubit a) -> int { x a; return 1; }
def second(qubit a) -> int { y a; return 2; }
def noisy(qubit a) -> bool { z a; return true; }
qubit[2] q;";
    let cases: [(&str, &[&str]); 6] = [
        ("int n = second(q[0]) - first(q[0]);", &["Y q0", "X q0"]),
        (
            "rx(first(q[0]) * pi) q[second(q[0]) - 1];",
            &["X q0", "Y q0", "Rxy q1 180"],
        ),
        // The right side of '&&' and '||' is not called when the left side decides.
        ("bool b = false && noisy(q[0]);", &[]),
        ("bool b = true || noisy(q[0]);", &[]),
        ("bool b = true && noisy(q[0]);", &["Z q0"]),
        (
            "bool b = (first(q[0]) > 1 || noisy(q[1])) && second(q[0]) == 2;",
            &["X q0", "Z q1", "Y q0"],
        ),
    ];
    for (statements, expected) in cases {
        let program = format!("{subroutines}\n{statements}");
        assert_eq!(get_operations(&program), expected, "{statements}");
    }
    // An 'end' in a subroutine that an expression calls ends the program there.
    assert_eq!(
        get_operations(
            "def stop(qubit a) -> int { z a; end; }
qubit q; x q; rx(stop(q)) q; y q;"
        ),
        ["X q0", "Z q0"]
    );
}

#[test]
fn a_call_in_an_expression_that_gives_no_value_is_invalid_input() {
    let cases = [
        (
            "def f(qubit a) { x a; } qubit q; rx(f(q)) q;",
            "line 1, column 37: the subroutine 'f' returns no value",
        ),
        (
            "def f(int n) -> int { if (n > 0) { return n; } } qubit q; rx(1 + f(0)) q;",
            "line 1, column 66: the subroutine 'f' ended without the value it returns",
        ),
        (
            "def f(int n) -> int { return n; } qubit q; rx(f(1.5) + 1) q;",
            "line 1, column 49: the value of the argument 'n' is not a whole number",
        ),
        (
            "def f(int n) -> int { return f(n) + 1; } int m = 1 + f(1);",
            "line 1, column 30: subroutines that call one another more than 64 deep",
        ),
    ];
    for (program, expected) in cases {
        let (kind, text) = get_refusal(program);
        assert!(text.starts_with(expected), "{program}\n  {text}");
        let is_deep = expected.contains("64 deep");
        let wanted = if is_deep {
            ErrorKind::Unsupported
        } else {
            ErrorKind::InvalidInput
        };
        assert_eq!(kind, wanted, "{program}: {text}");
    }
}
