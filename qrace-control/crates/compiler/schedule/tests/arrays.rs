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

//! Tests of arrays: their elements, their parts, `sizeof`, and arrays as arguments.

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
fn an_array_has_the_elements_it_is_given() {
    assert_eq!(
        get_operations(
            "qubit[4] q;
array[float, 3] turns = {pi, pi / 2, pi / 4};
array[int, 2, 3] places = {{0, 1, 2}, {3, 2, 1}};
array[duration, 2] waits = {20ns, 40ns};
array[bool, 2] flags = {true, false};
rx(turns[1]) q[places[1][0]];
rx(turns[-1]) q[places[0, 2]];
delay[waits[1]] q[0];
if (flags[0] && !flags[1]) x q[places[-1][-1]];"
        ),
        ["Rxy q3 90", "Rxy q2 45", "IdlePulse 0.00000004", "X q1"]
    );
}

#[test]
fn an_element_is_given_a_value() {
    assert_eq!(
        get_operations(
            "qubit[8] q;
array[int, 3] a;
a[0] = 1; a[1] = a[0] + 1; a[2] = 4; a[2] += a[1]; a[-1] <<= 0;
x q[a[0]]; x q[a[1]]; x q[a[2]];
array[int[8], 2, 2] m = {{1, 2}, {3, 4}};
m[1][0] = m[0, 1] * 3; m[0, 0] -= 1;
y q[m[1][0]]; y q[m[0][0]];
array[int, 3] b = a;
a[2] = 5;
z q[b[2]]; z q[a[2]];
b = a; a[2] = 0; z q[b[2] + 2];"
        ),
        [
            "X q1", "X q2", "X q6", "Y q6", "Y q0", "Z q6", "Z q5", "Z q7"
        ]
    );
}

#[test]
fn a_for_runs_over_an_array_of_one_dimension_or_a_part_that_has_one() {
    let arrays = "qubit[8] q;
array[int, 4] a = {3, 1, 2, 0};
array[int, 2, 3] m = {{0, 1, 2}, {5, 6, 7}};
array[float, 2] turns = {pi, pi / 2};";
    let cases: [(&str, &[&str]); 9] = [
        (
            "for int i in a { x q[i]; }",
            &["X q3", "X q1", "X q2", "X q0"],
        ),
        ("for int i in a[1:2] { x q[i]; }", &["X q1", "X q2"]),
        ("for int i in a[0:2:3] { x q[i]; }", &["X q3", "X q2"]),
        ("for int i in a[::2] { x q[i]; }", &["X q3", "X q1", "X q2"]),
        (
            "for int i in a[3:-1:0] { x q[i]; }",
            &["X q0", "X q2", "X q1", "X q3"],
        ),
        ("for int i in a[2:] { x q[i]; }", &["X q2", "X q0"]),
        ("for int i in m[1] { x q[i]; }", &["X q5", "X q6", "X q7"]),
        ("for int i in m[:, 2] { x q[i]; }", &["X q2", "X q7"]),
        (
            "for float t in turns { rx(t) q[0]; }",
            &["Rxy q0 180", "Rxy q0 90"],
        ),
    ];
    for (statement, expected) in cases {
        let program = format!("{arrays}\n{statement}");
        assert_eq!(get_operations(&program), expected, "{statement}");
    }
    // The loop has the values the array had when it started.
    assert_eq!(
        get_operations(
            "qubit[4] q; array[int, 2] a = {0, 1}; for int i in a { a[1] = 3; x q[i]; } x q[a[1]];"
        ),
        ["X q0", "X q1", "X q3"]
    );
}

#[test]
fn a_part_of_an_array_is_given_to_an_array_of_its_shape() {
    let cases = [
        // A range, a set of indexes, and what is left when a dimension has an index.
        (
            "qubit[6] q; array[int, 4] a = {0, 1, 2, 3}; array[int, 2] b = a[1:2]; x q[b[0]]; x q[b[1]];",
            vec!["X q1", "X q2"],
        ),
        (
            "qubit[6] q; array[int, 4] a = {0, 1, 2, 3}; array[int, 3] b = a[{3, 0, 3}]; x q[b[0]]; x q[b[1]]; x q[b[2]];",
            vec!["X q3", "X q0", "X q3"],
        ),
        (
            "qubit[6] q; array[int, 2, 3] m = {{0, 1, 2}, {3, 4, 5}}; array[int, 3] row = m[1]; array[int, 2] column; column = m[:, 2]; x q[row[0]]; x q[column[0]]; x q[column[1]];",
            vec!["X q3", "X q2", "X q5"],
        ),
        (
            "qubit[6] q; array[int, 2, 3] m = {{0, 1, 2}, {3, 4, 5}}; array[int, 2, 2] part = m[:][{0, 2}]; x q[part[1, 0]]; x q[part[1, 1]];",
            vec!["X q3", "X q5"],
        ),
        // A part is given a part, and keeps what it is not given.
        (
            "qubit[6] q; array[int, 2, 3] m = {{0, 1, 2}, {3, 4, 5}}; array[int, 3] row = {5, 5, 5}; m[0] = row; m[1, 0:1] = m[0, 1:2]; x q[m[0, 0]]; x q[m[1, 0]]; x q[m[1, 2]];",
            vec!["X q5", "X q5", "X q5"],
        ),
        (
            "qubit[6] q; array[int, 4] a = {0, 1, 2, 3}; a[{0, 3}] = a[1:2]; x q[a[0]]; x q[a[3]]; x q[a[1]];",
            vec!["X q1", "X q2", "X q1"],
        ),
        // A 'for' runs over a set of indexes too.
        (
            "qubit[6] q; array[int, 4] a = {0, 1, 2, 3}; for int i in a[{3, 0}] x q[i];",
            vec!["X q3", "X q0"],
        ),
    ];
    for (program, operations) in cases {
        let converted = get_operations(program);
        let converted: Vec<&str> = converted.iter().map(|name| name.trim()).collect();
        assert_eq!(converted, operations, "{program}");
    }
}

#[test]
fn sizeof_is_how_many_elements_a_dimension_has() {
    assert_eq!(
        get_operations(
            "qubit[8] q; array[int, 2, 5] m; array[float, 3] a;
x q[sizeof(m)]; x q[sizeof(m, 0)]; x q[sizeof(m, 1)]; x q[sizeof(a)];
for int i in [0:sizeof(a) - 1] { y q[i]; }"
        ),
        ["X q2", "X q2", "X q5", "X q3", "Y q0", "Y q1", "Y q2"]
    );
}

#[test]
fn an_array_of_a_block_ends_with_it_and_hides_one_outside() {
    assert_eq!(
        get_operations(
            "qubit[8] q; array[int, 2] a = {1, 2}; int n = 7;
{ array[int, 1] a = {5}; x q[a[0]]; array[int, 1] n = {6}; x q[n[0]]; }
x q[a[1]]; x q[n];
{ int a = 4; x q[a]; }
if (true) { a[0] = 3; }
x q[a[0]];"
        ),
        ["X q5", "X q6", "X q2", "X q7", "X q4", "X q3"]
    );
}

#[test]
fn a_subroutine_is_given_an_array_to_read_or_to_change() {
    assert_eq!(
        get_operations(
            "def total(readonly array[int, #dim = 1] values) -> int {
  int sum = 0;
  for int value in values { sum += value; }
  return sum;
}
def fill(mutable array[int, 3] values, int with) {
  for int i in [0:sizeof(values) - 1] { values[i] = with + i; }
}
def corner(readonly array[int, 2, 2] grid) -> int { return grid[1][1]; }
qubit[16] q;
array[int, 3] a = {1, 2, 3};
array[int, 2, 2] g = {{0, 1}, {2, 9}};
x q[total(a)];
fill(a, 3);
x q[total(a)]; x q[a[0]];
x q[corner(g)];"
        ),
        ["X q6", "X q12", "X q3", "X q9"]
    );
}

#[test]
fn an_array_that_makes_no_sense_is_invalid_input_with_its_place() {
    let cases = [
        (
            "array[int, 3] a = {1, 2};",
            "line 1, column 19: 'a' has 3 here, and is given 2",
        ),
        (
            "array[int, 2, 2] a = {{1, 2}, {3}};",
            "line 1, column 31: 'a' has 2 here, and is given 1",
        ),
        (
            "array[int, 2, 2] a = {1, 2};",
            "line 1, column 23: 'a' is given a list of 2 in braces here, or an array of its shape",
        ),
        (
            "array[int, 2] a = 5;",
            "line 1, column 19: 'a' is given a list of 2 in braces here, or an array of its shape",
        ),
        (
            "array[int, 2] a = {1, 2.5};",
            "line 1, column 23: an element that 'a' is given is not a whole number",
        ),
        (
            "array[int[4], 2] a = {1, 8};",
            "line 1, column 26: an element that 'a' is given is 8, which does not fit in int[4]",
        ),
        (
            "array[int, 0] a;",
            "line 1, column 12: a dimension of an array is 1 or more",
        ),
        (
            "array[int, 300, 300] a;",
            "line 1, column 22: an array has at most 65536 elements, not 90000",
        ),
        (
            "array[int, 2] a; array[int, 3] b = a;",
            "line 1, column 36: 'b' is given an array of another shape: 2 elements, not 3 elements",
        ),
        (
            "array[int, 2, 3] m; array[int, 2] b = m[:, 0:1];",
            "line 1, column 39: 'b' is given an array of another shape: 2 by 2 elements, not 2 elements",
        ),
        (
            "array[int, 2, 2] m = {{1, 2}, {3, 4}}; int n = m[0];",
            "line 1, column 48: a part of 'm' is no value here: an element has an index for each dimension. A part is given to an array of its shape, or run over by a 'for'",
        ),
        (
            "array[int, 4] a = {1, 2, 3, 4}; int n = a[{0, 1}];",
            "line 1, column 41: a part of 'a' is no value here",
        ),
        (
            "array[int, 4] a; a[0:1] = 1;",
            "line 1, column 27: a part of 'a' is given an array, or a part of one, of its shape; an element has an index for each dimension",
        ),
        (
            "array[int, 4] a = {1, 2, 3, 4}; a[0:1] += a[2:3];",
            "line 1, column 33: a part of an array is given its elements with '=', or one at a time",
        ),
        (
            "array[int, 4] a = {1, 2, 3, 4}; array[int, 2] b = a[{1, 4}];",
            "line 1, column 57: the index 4 is not one of the 4 of 'a', which are 0 to 3 or -4 to -1",
        ),
        (
            "array[int[4], 2] a; array[int, 2] b = {1, 8}; a = b[{0, 1}];",
            "line 1, column 51: an element that 'a' is given is 8, which does not fit in int[4]",
        ),
        (
            "array[int, 2] a = {1, 2}; int n = a[2];",
            "line 1, column 37: the index 2 is not one of the 2 of 'a', which are 0 to 1 or -2 to -1",
        ),
        (
            "array[int, 2] a = {1, 2}; int n = a[-3];",
            "line 1, column 37: the index -3 is not one of the 2 of 'a'",
        ),
        (
            "array[int, 2] a = {1, 2}; int n = a[0][0];",
            "line 1, column 35: 'a' has 1 dimension, and is given 2 indexes",
        ),
        (
            "array[int, 2] a; int n = a[1];",
            "line 1, column 26: 'a[1]' has no value yet",
        ),
        (
            "array[int, 2, 2] a; a[0, 1] += 1;",
            "line 1, column 21: 'a[0, 1]' has no value yet",
        ),
        (
            "array[int, 2] a; qubit q; rx(a) q;",
            "line 1, column 30: 'a' is an array; an element of it is 'a[0]'",
        ),
        (
            "array[int, 2] a; array[int, 2] b; a += b;",
            "line 1, column 35: an array is given all its elements with '=', or one at a time",
        ),
        (
            "array[uint, 2] a; a[0] = -1;",
            "line 1, column 19: the value that 'a[0]' is given is -1, and a uint is not negative",
        ),
        (
            "array[int, 2] a; array[int, 2] a;",
            "line 1, column 32: 'a' is declared twice",
        ),
        (
            "int a; array[int, 2] a;",
            "line 1, column 22: 'a' is declared twice",
        ),
        (
            "array[int, 2] pi;",
            "line 1, column 15: 'pi' is a constant of the language, and nothing else is given its name",
        ),
        (
            "array[int, 2, 2] m = {{1, 2}, {3, 4}}; for int i in m { }",
            "line 1, column 53: a 'for' runs over an array of one dimension, or a part of an array that has one",
        ),
        (
            "array[int, 2] a; for int i in a { }",
            "line 1, column 31: an element of 'a' has no value yet",
        ),
        (
            "int n = 3; for int i in n { }",
            "line 1, column 25: a 'for' runs over a range, [0:3], a set, {0, 2}, or an array",
        ),
        (
            "array[int, 2] a; int n = sizeof(a, 1);",
            "line 1, column 36: the array has the dimensions 0 to 0, not 1",
        ),
        (
            "int n; int m = sizeof(n);",
            "line 1, column 23: 'sizeof' takes the name of an array",
        ),
        (
            "def f(readonly array[int, 2] a) { a[0] = 1; } array[int, 2] b = {1, 2}; f(b);",
            "line 1, column 35: 'a' is readonly, and is not changed",
        ),
        (
            "def f(readonly array[int, 3] a) { } array[int, 2] b; f(b);",
            "line 1, column 56: 'b' is not an array of the type and the shape of the argument 'a'",
        ),
        (
            "def f(readonly array[float, 2] a) { } array[int, 2] b; f(b);",
            "line 1, column 58: 'b' is not an array of the type and the shape of the argument 'a'",
        ),
        (
            "def f(readonly array[int, #dim = 2] a) { } array[int, 2] b; f(b);",
            "line 1, column 63: 'b' is not an array of the type and the shape of the argument 'a'",
        ),
        (
            "def f(readonly array[int, 2] a) { } f(3);",
            "line 1, column 39: the argument 'a' takes the name of an array",
        ),
        (
            "def f(mutable array[int, 2] a, mutable array[int, 2] b) { } array[int, 2] c; f(c, c);",
            "line 1, column 83: 'f' is given 'c' to change twice",
        ),
        (
            "def g(mutable array[int, 2] a) { } def f(readonly array[int, 2] a) { g(a); } array[int, 2] c; f(c);",
            "line 1, column 72: 'a' is readonly, and 'a' may be changed",
        ),
        (
            "array[float, 1] a = {0.1}; cal { port p; frame f = newframe(p, 1e9, 0.0); play(f, constant(a[0], 20ns)); }",
            "line 1, column 92: 'a' is not seen here",
        ),
        (
            "array[int, 2] a = {1, 2}; gate g q { rx(a[0]) q; } qubit q; g q;",
            "line 1, column 41: 'a' is not seen here",
        ),
        (
            "array[int, 2] a = {1, 2}; def f() -> int { return a[0]; } int n = f();",
            "line 1, column 51: 'a' is not seen here",
        ),
        // A name that is of nothing, with an index as without one.
        (
            "qubit q; { array[int, 2] a = {1, 2}; } rx(a[0]) q;",
            "line 1, column 43: 'a' is not a constant or a variable",
        ),
        (
            "int n = zz[0];",
            "line 1, column 9: 'zz' is not a constant or a variable",
        ),
        (
            "zz[0] = 1;",
            "line 1, column 1: 'zz' is not a constant or a variable",
        ),
        (
            "array[int, 2] a = {1, 2}; def f() { a[0] = 3; } f();",
            "line 1, column 37: 'a' is not seen here",
        ),
        (
            "array[int, 2] a = {1, 2}; gate g q { rx(sizeof(a)) q; } g $0;",
            "line 1, column 48: 'a' is not seen here",
        ),
        (
            "defcalgrammar \"openpulse\"; array[int, 2] a = {1, 2};\ncal { port p; frame f = newframe(p, 5e9 * sizeof(a), 0.0); }",
            "line 2, column 50: 'a' is not seen here",
        ),
        // A list where no list goes.
        (
            "array[int, 2] a = {{1}, {2}};",
            "line 1, column 20: a list in braces is the value of an array where it is declared, with a list in it for each dimension after the first",
        ),
        (
            "int a = {1};",
            "line 1, column 9: a list in braces is the value of an array where it is declared",
        ),
    ];
    let mut differences = Vec::new();
    for (program, expected) in cases {
        let (kind, text) = get_refusal(program);
        if kind != ErrorKind::InvalidInput || !text.starts_with(expected) {
            differences.push(format!(
                "{program}\n  expected {expected}\n  actual   {kind:?} {text}"
            ));
        }
    }
    assert!(differences.is_empty(), "\n{}", differences.join("\n"));
}

#[test]
fn what_of_an_array_is_not_converted_yet_is_unsupported_with_its_place() {
    let cases = [
        (
            "array[complex[float], 2] a;",
            "line 1, column 7: the elements of the array 'a' are not a float, an angle, an int, a uint, a bool or a duration",
        ),
        (
            "qubit q; bit[2] c; c[0] = measure q; for bit b in c { }",
            "line 1, column 51: a 'for' over 'c' is not converted yet: what is measured is not known before the program is run",
        ),
    ];
    let mut differences = Vec::new();
    for (program, expected) in cases {
        let (kind, text) = get_refusal(program);
        if kind != ErrorKind::Unsupported || !text.starts_with(expected) {
            differences.push(format!(
                "{program}\n  expected {expected}\n  actual   {kind:?} {text}"
            ));
        }
    }
    assert!(differences.is_empty(), "\n{}", differences.join("\n"));
}
