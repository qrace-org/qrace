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

//! Tests of what a program is given when it is converted: the values of its inputs, and the
//! files it includes.

use std::collections::BTreeMap;

use rfqontrol_error::{Error, ErrorKind};
use rfqontrol_qasm::parse;
use rfqontrol_schedule::{ConversionOptions, Input, convert_to_schedule, convert_to_schedule_with};
use serde_json::Value;

fn get_options(inputs: &[(&str, Input)], includes: &[(&str, &str)]) -> ConversionOptions {
    let inputs = inputs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), value.clone()));
    let includes = includes
        .iter()
        .map(|(name, text)| ((*name).to_owned(), (*text).to_owned()));
    let mut options = ConversionOptions::default();
    options.inputs = inputs.collect();
    options.includes = includes.collect();
    options
}

/// Each operation of a program as its name and what it is on or how long or large it is.
fn get_operations(program: &str, options: &ConversionOptions) -> Vec<String> {
    let tree = parse(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    let schedule = convert_to_schedule_with(&tree, options)
        .unwrap_or_else(|error| panic!("{program}: {error}"));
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

fn get_refusal(program: &str, options: &ConversionOptions) -> Error {
    let tree = parse(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    convert_to_schedule_with(&tree, options).expect_err(program)
}

#[test]
fn an_input_is_a_constant_of_the_value_it_is_given() {
    let program = "input angle theta; input int n; input bool flip; input duration wait;
qubit[4] q;
rx(theta) q[n];
if (flip) x q[0];
delay[wait] q[0];";
    let inputs = [
        ("theta", Input::Float(std::f64::consts::FRAC_PI_2)),
        ("n", Input::Integer(3)),
        ("flip", Input::Bool(true)),
        ("wait", Input::Float(40e-9)),
    ];
    assert_eq!(
        get_operations(program, &get_options(&inputs, &[])),
        ["Rxy q3 90", "X q0", "IdlePulse 0.00000004"]
    );
    let inputs = [
        ("theta", Input::Integer(0)),
        ("n", Input::Integer(1)),
        ("flip", Input::Bool(false)),
        ("wait", Input::Integer(0)),
    ];
    assert!(get_operations(program, &get_options(&inputs, &[])).is_empty());
}

#[test]
fn an_input_that_is_an_array_is_given_a_list_for_each_dimension() {
    let program = "input array[int, 3] places; input array[float, 2, 2] turns;
input array[duration, 1] waits; input array[bool, 2] flips;
qubit[4] q;
for int place in places { x q[place]; }
rx(turns[1, 0] * pi) q[places[-1]];
delay[waits[0]] q[0];
if (flips[1] && !flips[0]) y q[sizeof(turns)];
array[int, 2] part = places[{2, 0}]; z q[part[0]];";
    let text = r#"{"inputs": {"places": [3, 1.0, 2], "turns": [[0, 0.25], [0.5, 1]],
        "waits": [4e-8], "flips": [false, true]}}"#;
    let options = ConversionOptions::from_json(text).unwrap();

    assert_eq!(
        get_operations(program, &options),
        [
            "X q3",
            "X q1",
            "X q2",
            "Rxy q2 90",
            "IdlePulse 0.00000004",
            "Y q2",
            "Z q2"
        ]
    );
    // It is built in code as it is read.
    let list =
        |values: &[i64]| Input::Array(values.iter().map(|value| Input::Integer(*value)).collect());
    let built = get_options(&[("a", list(&[1, 0]))], &[]);
    assert_eq!(
        get_operations("input array[int, 2] a; qubit[2] q; x q[a[0]];", &built),
        ["X q1"]
    );
    assert_eq!(
        serde_json::to_value(&built).unwrap()["inputs"]["a"],
        serde_json::json!([1, 0])
    );
}

#[test]
fn an_input_that_is_an_array_is_checked_as_one() {
    let list =
        |values: &[f64]| Input::Array(values.iter().map(|value| Input::Float(*value)).collect());
    let cases = [
        (
            "input array[int, 3] a;",
            list(&[1.0, 2.0]),
            "line 1, column 21: the input 'a' has 3 here, and is given 2",
        ),
        (
            "input array[int, 2] a;",
            Input::Integer(1),
            "line 1, column 21: the input 'a' is an array, and is given one value where it has a list of 2",
        ),
        (
            "input array[int, 2, 2] a;",
            list(&[1.0, 2.0]),
            "line 1, column 24: the input 'a' is an array, and is given one value where it has a list of 2",
        ),
        (
            "input array[int, 2] a;",
            list(&[1.0, 2.5]),
            "line 1, column 21: an element that the input 'a' is given is not a whole number",
        ),
        (
            "input array[uint[2], 2] a;",
            list(&[1.0, 4.0]),
            "line 1, column 25: an element that the input 'a' is given is 4, which does not fit in uint[2]",
        ),
        (
            "input array[int, 1] a;",
            Input::Array(vec![Input::Array(vec![Input::Integer(1)])]),
            "line 1, column 21: the value of the input 'a' is a list where it is one value",
        ),
        (
            "input int n;",
            list(&[1.0]),
            "line 1, column 11: the value of the input 'n' is a list where it is one value: a list is for an array",
        ),
        (
            "input array[int, 2] a; a[0] = 1;",
            list(&[1.0, 2.0]),
            "line 1, column 24: 'a' is readonly, and is not changed",
        ),
        (
            "input array[int, 2] a; array[int, 2] b = {0, 0}; a = b;",
            list(&[1.0, 2.0]),
            "line 1, column 50: 'a' is readonly, and is not changed",
        ),
    ];
    for (program, input, message) in cases {
        let error = get_refusal(
            program,
            &get_options(&[("a", input.clone()), ("n", input)], &[]),
        );
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{program}: {error}");
        assert!(error.to_string().contains(message), "{program}: {error}");
    }
}

#[test]
fn an_input_is_seen_where_a_constant_of_the_program_is() {
    let program = "input float theta; input int count;
gate turn q { rx(theta) q; }
def turns(qubit q) { for int i in [1:count] { turn q; } }
qubit q; turns(q);
const float half = theta / 2; rz(half) q;";
    let inputs = [
        ("theta", Input::Float(std::f64::consts::PI)),
        ("count", Input::Integer(2)),
    ];
    assert_eq!(
        get_operations(program, &get_options(&inputs, &[])),
        ["Rxy q0 180", "Rxy q0 180", "Rz q0 90"]
    );
}

#[test]
fn an_output_of_bits_is_a_declaration_of_them() {
    assert_eq!(
        get_operations(
            "qubit[2] q; output bit[2] c; output bit d; c[1] = measure q[0]; d = measure q[1];",
            &ConversionOptions::default()
        ),
        ["Measure q0 c[1]", "Measure q1 d"]
    );
}

#[test]
fn options_are_read_from_json() {
    let options = ConversionOptions::from_json(
        r#"{"inputs": {"theta": 0.5, "n": 2, "flip": true}, "includes": {"a.inc": "x $0;"}}"#,
    )
    .unwrap();
    let expected = get_options(
        &[
            ("theta", Input::Float(0.5)),
            ("n", Input::Integer(2)),
            ("flip", Input::Bool(true)),
        ],
        &[("a.inc", "x $0;")],
    );
    assert_eq!(options, expected);
    assert_eq!(
        ConversionOptions::from_json("{}").unwrap(),
        ConversionOptions::default()
    );
    // Written and read back, they are the same.
    let text = serde_json::to_string(&options).unwrap();
    assert_eq!(ConversionOptions::from_json(&text).unwrap(), options);

    for text in [
        "",
        "[]",
        r#"{"inputs": []}"#,
        r#"{"input": {}}"#,
        r#"{"includes": {"a": 1}}"#,
    ] {
        let error = ConversionOptions::from_json(text).expect_err(text);
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{text}");
        assert!(
            error
                .message
                .starts_with("the conversion options cannot be read: "),
            "{error}"
        );
        assert_eq!(error.position, None);
    }
}

#[test]
fn an_error_of_a_body_says_the_file_the_body_is_written_in() {
    let cal = "defcalgrammar \"openpulse\";\ncal { port p; frame fr = newframe(p, 5e9, 0.0); }\n";
    let cases = [
        // A subroutine of a file that the program calls, and one that another of it calls.
        (
            "include \"t.inc\";\nqubit q;\nrx(f()) q;",
            vec![("t.inc", "\n\ndef f() -> int { return 1/0; }")],
            "line 3, column 4: in 't.inc', line 3, column 25: division by zero",
        ),
        (
            "include \"t.inc\";\nqubit q;\nrx(g()) q;",
            vec![(
                "t.inc",
                "\n\ndef f() -> int { return 1/0; }\ndef g() -> int { return f(); }",
            )],
            "line 3, column 4: in 't.inc', line 3, column 25: division by zero",
        ),
        // A subroutine of the program that a file calls.
        (
            "def f(int n) -> int { return 1/n; }\ninclude \"t.inc\";",
            vec![("t.inc", "qubit q;\nrx(f(0)) q;")],
            "line 2, column 1: in 't.inc', line 2, column 4: in the program, line 1, column 30: division by zero",
        ),
        // A gate definition of a file, used by the program, by a file and by another file.
        (
            "include \"t.inc\";\nqubit q; g q;",
            vec![("t.inc", "gate h a {\n rx(1/0) a; }\ngate g a { h a; }")],
            "line 2, column 10: in 't.inc', line 2, column 5: division by zero",
        ),
        (
            "include \"t.inc\";",
            vec![("t.inc", "gate h a {\n rx(1/0) a; }\nqubit q;\nh q;")],
            "line 1, column 1: in 't.inc', line 2, column 5: division by zero",
        ),
        (
            "include \"a.inc\";\ninclude \"b.inc\";\nqubit q; g q;",
            vec![
                ("a.inc", "gate h a {\n rx(1/0) a; }"),
                ("b.inc", "\n\ngate g a { h a; }"),
            ],
            "line 3, column 10: in 'b.inc', line 3, column 12: in 'a.inc', line 2, column 5: division by zero",
        ),
        (
            "gate h a { rx(1/0) a; }\ninclude \"t.inc\";\nqubit q; g q;",
            vec![("t.inc", "gate g a {\n h a; }")],
            "line 3, column 10: in 't.inc', line 2, column 2: in the program, line 1, column 15: division by zero",
        ),
        // A body of the program that the program uses says its place alone.
        (
            "gate h a { rx(1/0) a; }\nqubit q; h q;",
            vec![],
            "line 1, column 15: division by zero",
        ),
    ];
    for (program, files, message) in cases {
        let error = get_refusal(program, &get_options(&[], &files));
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{program}");
        assert_eq!(
            error.to_string(),
            format!("invalid input: {message}"),
            "{program}"
        );
    }
    // A calibration of a file is done where a gate is.
    let program = format!("{cal}include \"t.inc\";\nx $0;");
    let files = [("t.inc", "defcal x $0 {\n play(fr, constant(1/0, 20ns)); }")];
    let error = get_refusal(&program, &get_options(&[], &files));
    assert_eq!(
        error.to_string(),
        "invalid input: line 4, column 1: in 't.inc', line 2, column 20: division by zero"
    );
}

#[test]
fn an_included_file_is_its_statements_where_it_is_included() {
    let files = [
        (
            "mygates.inc",
            "gate turn(theta) q { rx(theta) q; }\nconst float half = pi / 2;",
        ),
        (
            "prepare.inc",
            "include \"mygates.inc\";\ndef prepare(qubit q) { turn(half) q; }",
        ),
        ("body.qasm", "OPENQASM 3;\nprepare(q[1]);"),
    ];
    assert_eq!(
        get_operations(
            "include \"stdgates.inc\";\ninclude \"prepare.inc\";\nqubit[2] q;\nturn(pi) q[0];\n\
             include \"body.qasm\";\nx q[0];",
            &get_options(&[], &files)
        ),
        ["Rxy q0 180", "Rxy q1 90", "X q0"]
    );
    // An end in a file ends the program.
    assert_eq!(
        get_operations(
            "qubit q; x q; include \"stop.inc\"; y q;",
            &get_options(&[], &[("stop.inc", "end;")])
        ),
        ["X q0"]
    );
    // An input may be declared in a file.
    assert_eq!(
        get_operations(
            "include \"inputs.inc\"; qubit q; rx(theta) q;",
            &get_options(
                &[("theta", Input::Float(std::f64::consts::PI))],
                &[("inputs.inc", "input float theta;")]
            )
        ),
        ["Rxy q0 180"]
    );
}

#[test]
fn what_is_given_wrongly_is_invalid_input() {
    let pi = Input::Float(std::f64::consts::PI);
    let cases = [
        (
            "qubit q;\ninput float theta;\nrx(theta) q;",
            get_options(&[], &[]),
            Some((2, 13)),
            "the input 'theta' is given no value",
        ),
        (
            "qubit q; x q;",
            get_options(&[("theta", pi.clone())], &[]),
            None,
            "the program has no input 'theta'",
        ),
        (
            "input int n;",
            get_options(&[("n", Input::Float(1.5))], &[]),
            Some((1, 11)),
            "the value of the input 'n' is not a whole number",
        ),
        (
            "input uint[4] n;",
            get_options(&[("n", Input::Integer(16))], &[]),
            Some((1, 15)),
            "the value of the input 'n' is 16, which does not fit in uint[4]",
        ),
        (
            "input bool b;",
            get_options(&[("b", Input::Integer(1))], &[]),
            Some((1, 12)),
            "the value of the input 'b' is a number, not true or false",
        ),
        (
            "input float t;",
            get_options(&[("t", Input::Bool(true))], &[]),
            Some((1, 13)),
            "the value of the input 't' is true or false, not a number",
        ),
        (
            "input duration d;",
            get_options(&[("d", Input::Bool(true))], &[]),
            Some((1, 16)),
            "the value of the input 'd' is not a duration",
        ),
        (
            "input float t;",
            get_options(&[("t", Input::Float(f64::NAN))], &[]),
            Some((1, 13)),
            "the value of the input 't' is not a finite number",
        ),
        (
            "input float t; t = 1.0;",
            get_options(&[("t", pi.clone())], &[]),
            Some((1, 16)),
            "'t' is a constant, and is given no other value",
        ),
        (
            "input float t; input float t;",
            get_options(&[("t", pi.clone())], &[]),
            Some((1, 28)),
            "'t' is declared twice",
        ),
        (
            "if (true) { input float t; }",
            get_options(&[("t", pi.clone())], &[]),
            None,
            "",
        ),
        (
            "qubit q;\ninclude \"missing.inc\";",
            get_options(&[], &[("other.inc", "")]),
            Some((2, 1)),
            "the file 'missing.inc' is included and was not given: the files of a program are given with it, by name",
        ),
        (
            "qubit q;\ninclude \"bad.inc\";",
            get_options(&[], &[("bad.inc", "x q;\n\nfoo q;")]),
            Some((2, 1)),
            "in 'bad.inc', line 3, column 1: there is no gate named 'foo'",
        ),
        (
            "qubit q;\ninclude \"bad.inc\";",
            get_options(&[], &[("bad.inc", "x q")]),
            Some((2, 1)),
            "in 'bad.inc', line 1, column 4: expected ';' after a gate, found the end of the program",
        ),
        (
            "qubit q;\ninclude \"outer.inc\";",
            get_options(
                &[],
                &[
                    ("outer.inc", "\ninclude \"inner.inc\";"),
                    ("inner.inc", "y r;"),
                ],
            ),
            Some((2, 1)),
            "in 'outer.inc', line 2, column 1: in 'inner.inc', line 1, column 3: 'r' is not a declared qubit",
        ),
        (
            "include \"a.inc\";",
            get_options(&[], &[("a.inc", "include \"a.inc\";")]),
            Some((1, 1)),
            "in 'a.inc', line 1, column 1: the file 'a.inc' is included from inside itself",
        ),
        (
            "include \"a.inc\";",
            get_options(
                &[],
                &[
                    ("a.inc", "include \"b.inc\";"),
                    ("b.inc", "\ninclude \"a.inc\";"),
                ],
            ),
            Some((1, 1)),
            "in 'a.inc', line 1, column 1: in 'b.inc', line 2, column 1: the file 'a.inc' is included from inside itself",
        ),
        (
            "include \"a.inc\";\ninclude \"a.inc\";",
            get_options(&[], &[("a.inc", "gate foo a { x a; }")]),
            Some((2, 1)),
            "in 'a.inc', line 1, column 6: 'foo' is declared twice",
        ),
        (
            "qubit q; { include \"a.inc\"; }",
            get_options(&[], &[("a.inc", "x q;")]),
            Some((1, 12)),
            "'include' belongs at the top of a program, outside every block and definition",
        ),
        (
            "qubit q; { input float t; }",
            get_options(&[("t", pi.clone())], &[]),
            Some((1, 12)),
            "an 'input' declaration belongs at the top of a program, outside every block and definition",
        ),
        (
            "int n = 1; switch (n) { case 1 { input float t; } }",
            get_options(&[("t", pi.clone())], &[]),
            Some((1, 34)),
            "an 'input' declaration belongs at the top of a program, outside every block and definition",
        ),
        (
            "qubit q; end;\ninput float t;",
            get_options(&[], &[]),
            Some((2, 13)),
            "the input 't' is given no value",
        ),
        (
            "input int n;",
            get_options(&[("n", Input::Float(9_223_372_036_854_775_808.0))], &[]),
            Some((1, 11)),
            "the value of the input 'n' is too large: a whole number is at most 2^63 - 1",
        ),
        (
            "input uint n;",
            get_options(&[("n", Input::Float(-1e30))], &[]),
            Some((1, 12)),
            "the value of the input 'n' is too large: a whole number is at most 2^63 - 1",
        ),
        (
            "input uint[4] n;",
            get_options(&[("n", Input::Float(16.0))], &[]),
            Some((1, 15)),
            "the value of the input 'n' is 16, which does not fit in uint[4]",
        ),
        (
            "qubit q; if (true) { include \"a.inc\"; }",
            get_options(&[], &[("a.inc", "x q;")]),
            None,
            "",
        ),
    ];
    for (program, options, place, message) in cases {
        let tree = match parse(program) {
            Ok(tree) => tree,
            // The parser refuses an include in a block itself.
            Err(error) => {
                assert_eq!(error.kind, ErrorKind::InvalidInput, "{program}: {error}");
                assert!(message.is_empty(), "{program}: {error}");
                continue;
            }
        };
        let error = convert_to_schedule_with(&tree, &options).expect_err(program);
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{program}: {error}");
        let found = error
            .position
            .map(|position| (position.line, position.column));
        assert_eq!(
            (found, error.message.as_str()),
            (place, message),
            "{program}"
        );
    }
}

#[test]
fn what_is_not_converted_yet_is_unsupported() {
    let cases = [
        (
            "output int n;",
            get_options(&[], &[]),
            "line 1, column 1: an 'output' that is not of bits is not converted yet",
        ),
        (
            "input bit[2] b;",
            get_options(&[("b", Input::Integer(1))], &[]),
            "line 1, column 7: the input 'b' is not a float, an angle, an int, a uint, a bool or a duration",
        ),
    ];
    for (program, options, message) in cases {
        let error = get_refusal(program, &options);
        assert_eq!(error.kind, ErrorKind::Unsupported, "{program}: {error}");
        assert!(error.to_string().contains(message), "{program}: {error}");
    }
}

#[test]
fn a_whole_number_is_one_however_it_is_written() {
    // JSON does not tell 2.0 from 2: some languages write the one, some the other.
    let program = "input int n; input uint[8] m; qubit[4] q; x q[n]; delay[m * 1ns] q[0];";
    let written = get_options(&[("n", Input::Integer(2)), ("m", Input::Integer(255))], &[]);
    let floats = get_options(&[("n", Input::Float(2.0)), ("m", Input::Float(255.0))], &[]);
    assert_eq!(
        get_operations(program, &floats),
        get_operations(program, &written)
    );
    let read = ConversionOptions::from_json(r#"{"inputs": {"n": 2.0, "m": 2.55e2}}"#).unwrap();
    assert_eq!(
        get_operations(program, &read),
        get_operations(program, &written)
    );
    // A whole number past 63 bits is read as a float, and is said to be too large.
    let large =
        ConversionOptions::from_json(r#"{"inputs": {"n": 18446744073709551615, "m": 1}}"#).unwrap();
    let error = get_refusal(program, &large);
    assert_eq!(
        error.message,
        "the value of the input 'n' is too large: a whole number is at most 2^63 - 1"
    );
}

#[test]
fn a_value_that_is_no_number_names_its_input() {
    for value in ["null", "\"1\"", "[1, \"2\"]", "[[1], {}]", "{}"] {
        let text = format!(r#"{{"inputs": {{"a": 1, "theta": {value}}}}}"#);
        let error = ConversionOptions::from_json(&text).expect_err(&text);
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{text}");
        assert_eq!(
            error.message,
            "the value of the input 'theta' is not a number, true or false, or a list of these \
             for an array"
        );
        assert_eq!(error.position, None);
    }
}

#[test]
fn an_input_after_the_end_of_a_program_is_still_an_input_of_it() {
    let program = "qubit q; x q; end;\ninput float t; y q;";
    let options = get_options(&[("t", Input::Float(1.0))], &[]);
    assert_eq!(get_operations(program, &options), ["X q0"]);
    // Also when the program ends in a file it includes, and when the input is in one.
    let program = "qubit q;\ninclude \"a.inc\";\ninput float t;\ninclude \"b.inc\";";
    let files = [("a.inc", "x q; end; input int n;"), ("b.inc", "y q;")];
    let options = get_options(
        &[("t", Input::Float(1.0)), ("n", Input::Integer(1))],
        &files,
    );
    assert_eq!(get_operations(program, &options), ["X q0"]);
    let error = get_refusal(program, &get_options(&[("t", Input::Float(1.0))], &files));
    assert_eq!(
        error.to_string(),
        "invalid input: line 2, column 1: in 'a.inc', line 1, column 21: the input 'n' is given no value"
    );
}

#[test]
fn an_input_of_a_file_that_is_included_after_the_end_is_an_input() {
    let program = "qubit q; x q; end;\ninclude \"late.inc\";";
    let files = [
        ("late.inc", "include \"later.inc\";\ny q;"),
        ("later.inc", "input int z;"),
    ];
    let options = get_options(&[("z", Input::Integer(1))], &files);
    assert_eq!(get_operations(program, &options), ["X q0"]);

    let error = get_refusal(program, &get_options(&[], &files));
    assert_eq!(
        error.to_string(),
        "invalid input: line 2, column 1: in 'late.inc', line 1, column 1: in 'later.inc', line 1, column 11: the input 'z' is given no value"
    );
    // A file that is included after the end is given as any other is.
    let error = get_refusal(program, &get_options(&[], &[]));
    assert!(
        error
            .message
            .contains("the file 'late.inc' is included and was not given")
    );
}

#[test]
fn an_input_or_an_include_in_a_block_is_refused_whether_or_not_the_block_is_done() {
    let top = "belongs at the top of a program, outside every block and definition";
    let cases: &[(&str, &str)] = &[
        (
            "qubit q; int n = 5; switch (n) { case 1 { input int x; } }",
            "line 1, column 43: an 'input' declaration",
        ),
        (
            "qubit q; int n = 5; switch (n) { case 1 { } default { include \"no.inc\"; } }",
            "line 1, column 55: 'include'",
        ),
        (
            "qubit q; end; { input int x; }",
            "line 1, column 17: an 'input' declaration",
        ),
        (
            "qubit q; end; { include \"no.inc\"; }",
            "line 1, column 17: 'include'",
        ),
    ];
    for (program, place) in cases {
        // With a value for it or without one.
        for inputs in [&[][..], &[("x", Input::Integer(1))][..]] {
            let error = get_refusal(program, &get_options(inputs, &[]));
            assert_eq!(error.kind, ErrorKind::InvalidInput, "{program}");
            assert_eq!(
                error.to_string(),
                format!("invalid input: {place} {top}"),
                "{program}"
            );
        }
    }
    // In a file too, with where in the file.
    let files = [(
        "a.inc",
        "int n = 1;\nswitch (n) { case 2 { input int x; } }",
    )];
    let error = get_refusal("include \"a.inc\";", &get_options(&[], &files));
    assert_eq!(
        error.to_string(),
        format!(
            "invalid input: line 1, column 1: in 'a.inc', line 2, column 23: an 'input' declaration {top}"
        )
    );
}

#[test]
fn checking_many_inputs_takes_little_time() {
    let count = 50_000;
    let program: String = (0..count).map(|i| format!("input int n{i};\n")).collect();
    let mut options = ConversionOptions::default();
    options.inputs = (0..count)
        .map(|i| (format!("n{i}"), Input::Integer(i)))
        .collect();
    let tree = parse(&program).unwrap();
    let start = std::time::Instant::now();
    convert_to_schedule_with(&tree, &options).unwrap();
    // It took seconds when each input was looked for in a list of all of them.
    assert!(start.elapsed().as_secs() < 2, "{:?}", start.elapsed());
}

#[test]
fn a_program_with_no_options_is_converted_as_before() {
    let tree = parse("qubit q; x q;").unwrap();
    let plain = convert_to_schedule(&tree).unwrap();
    let with = convert_to_schedule_with(&tree, &ConversionOptions::default()).unwrap();
    assert_eq!(
        serde_json::to_value(plain).unwrap(),
        serde_json::to_value(with).unwrap()
    );
    let _: BTreeMap<String, Input> = ConversionOptions::default().inputs;
}
