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

//! Tests of the conversion of variables, assignments, `while`, `switch`, `break`, `continue`
//! and `let`, which are worked out while a program is converted.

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
fn a_variable_has_the_value_it_was_last_given() {
    assert_eq!(
        get_operations("qubit q; float t = pi; rx(t) q; t = t / 2; rx(t) q;"),
        ["Rxy q0 180", "Rxy q0 90"]
    );
    // One that is declared with no value is given one later.
    assert_eq!(
        get_operations("qubit[3] q; int n; n = 2; x q[n];"),
        ["X q2"]
    );
    assert_eq!(
        get_operations("qubit q; duration d = 20ns; d = 2 * d; delay[d] q;"),
        ["IdlePulse 0.00000004"]
    );
    assert_eq!(
        get_operations("qubit q; angle a = pi; uint[4] n = 3; a = a / n; rz(a) q;"),
        ["Rz q0 60"]
    );
    // A whole number that is given to a float is a float, so its division is not whole.
    assert_eq!(
        get_operations("qubit q; float t = 1; t = t / 2; rx(t * pi) q;"),
        ["Rxy q0 90"]
    );
}

#[test]
fn an_assignment_with_an_operator_works_on_what_the_variable_is() {
    let cases = [
        ("n += 3;", 8),
        ("n -= 3;", 2),
        ("n *= 3;", 15),
        ("n /= 2;", 2),
        ("n %= 3;", 2),
        ("n **= 2;", 25),
        ("n &= 6;", 4),
        ("n |= 2;", 7),
        ("n ^= 1;", 4),
        ("n <<= 1;", 10),
        ("n >>= 1;", 2),
        ("n = (n << 2) | (n & 1) ^ 2;", 23),
        ("n = n ** 2 - mod(n, 3);", 23),
    ];
    for (assignment, member) in cases {
        let program = format!("qubit[26] q; int n = 5; {assignment} x q[n];");
        assert_eq!(
            get_operations(&program),
            [format!("X q{member}")],
            "{program}"
        );
    }
}

#[test]
fn a_bool_is_a_condition() {
    assert_eq!(
        get_operations(
            "qubit q; bool b = 2 > 1; if (b) x q; b = !b; if (b) y q; else z q;
bool both = b || true && !b; if (both == true) h q;"
        ),
        ["X q0", "Z q0", "H q0"]
    );
    // The right side of && and || is not looked at when the left one decides.
    assert_eq!(
        get_operations("qubit q; int n = 0; if (n != 0 && 1 / n > 0) x q; else y q;"),
        ["Y q0"]
    );
    assert_eq!(
        get_operations("qubit q; if (true || 1 / 0 > 0) x q;"),
        ["X q0"]
    );
    // A cast of a number to a bool is whether it is not 0, and of a bool to a number 0 or 1.
    assert_eq!(
        get_operations("qubit[2] q; if (bool(2)) x q[int(true)]; if (!bool(0.0)) y q[int(false)];"),
        ["X q1", "Y q0"]
    );
    assert_eq!(
        get_operations(
            "qubit q; bool b = true ^ false; if (b | false & true) rx(float(b) * pi) q;"
        ),
        ["Rxy q0 180"]
    );
}

#[test]
fn a_while_runs_its_body_for_as_long_as_its_condition_holds() {
    assert_eq!(
        get_operations("qubit[4] q; int i = 0; while (i < 3) { x q[i]; i += 1; } y q[i];"),
        ["X q0", "X q1", "X q2", "Y q3"]
    );
    // A condition that does not hold at first runs the body no times.
    assert_eq!(get_operations("qubit q; while (false) x q; y q;"), ["Y q0"]);
    assert_eq!(
        get_operations("qubit q; float t = pi; while (t > 0.5) { rx(t) q; t /= 2; }"),
        ["Rxy q0 180", "Rxy q0 90", "Rxy q0 45"]
    );
    // What the body declares ends each time it is run.
    assert_eq!(
        get_operations(
            "qubit[3] q; int i = 0; while (i < 2) { int j = i + 1; cz q[i], q[j]; i = j; }"
        ),
        ["CZ q0 q1", "CZ q1 q2"]
    );
}

#[test]
fn break_and_continue_leave_the_body_of_the_innermost_loop() {
    assert_eq!(
        get_operations("qubit[5] q; for int i in [0:4] { if (i == 2) break; x q[i]; } y q[4];"),
        ["X q0", "X q1", "Y q4"]
    );
    assert_eq!(
        get_operations("qubit[5] q; for int i in [0:4] { if (i % 2 == 1) { continue; } x q[i]; }"),
        ["X q0", "X q2", "X q4"]
    );
    assert_eq!(
        get_operations(
            "qubit[4] q; int i = 0;
while (true) {
    i += 1;
    if (i == 2) continue;
    if (i > 3) break;
    x q[i];
}"
        ),
        ["X q1", "X q3"]
    );
    // Only the inner loop is left.
    assert_eq!(
        get_operations(
            "qubit[3] q;
for int i in [0:2] {
    for int j in [0:2] { if (j > i) break; z q[j]; }
    x q[i];
}"
        ),
        [
            "Z q0", "X q0", "Z q0", "Z q1", "X q1", "Z q0", "Z q1", "Z q2", "X q2"
        ]
    );
    // An end in a loop ends the program, not the loop.
    assert_eq!(
        get_operations("qubit q; while (true) { x q; end; } y q;"),
        ["X q0"]
    );
}

#[test]
fn a_switch_does_the_case_that_has_the_value_of_its_target() {
    let program = |value: i64| {
        format!(
            "qubit q; int n = {value};
switch (n) {{
    case 0 {{ x q; }}
    case 1, 2 {{ y q; }}
    case 2 + 1 {{ }}
    default {{ z q; }}
}}
h q;"
        )
    };
    assert_eq!(get_operations(&program(0)), ["X q0", "H q0"]);
    assert_eq!(get_operations(&program(1)), ["Y q0", "H q0"]);
    assert_eq!(get_operations(&program(2)), ["Y q0", "H q0"]);
    assert_eq!(get_operations(&program(3)), ["H q0"]);
    assert_eq!(get_operations(&program(-7)), ["Z q0", "H q0"]);
    // No case and no default: nothing is done.
    assert_eq!(
        get_operations("qubit q; switch (5) { case 1 { x q; } } y q;"),
        ["Y q0"]
    );
    // A break in a case leaves the loop the switch is in.
    assert_eq!(
        get_operations(
            "qubit[4] q;
for int i in [0:3] {
    switch (i) { case 2 { break; } default { x q[i]; } }
}"
        ),
        ["X q0", "X q1"]
    );
}

#[test]
fn a_variable_of_a_block_ends_with_it_and_hides_one_outside() {
    assert_eq!(
        get_operations(
            "qubit[4] q; int n = 1;
{ int n = 2; n += 1; x q[n]; }
x q[n];
if (true) { n = 0; }
x q[n];"
        ),
        ["X q3", "X q1", "X q0"]
    );
    // A variable that a loop changes keeps what it was given when the loop is over.
    assert_eq!(
        get_operations("qubit[9] q; int sum = 0; for int i in [1:3] { sum += i; } x q[sum];"),
        ["X q6"]
    );
}

#[test]
fn a_gate_definition_sees_the_constants_of_the_program_and_not_its_variables() {
    assert_eq!(
        get_operations(
            "const float half = pi / 2; float t = pi;
gate mine(a) q { rx(a + half) q; }
qubit q; mine(t / 2) q; t = 0; mine(t) q;"
        ),
        ["Rxy q0 180", "Rxy q0 90"]
    );
    let (kind, text) = get_refusal("float t = pi; gate mine q { rx(t) q; } qubit q; mine q;");
    assert_eq!(kind, ErrorKind::InvalidInput);
    assert_eq!(
        text,
        "line 1, column 32: 't' is not seen here: a gate definition, a calibration and a \
         subroutine see only the constants of the program"
    );
}

#[test]
fn an_alias_is_another_name_for_qubits_or_bits() {
    assert_eq!(
        get_operations("qubit[4] q; let a = q[1:2]; x a; y a[0]; z a[-1];"),
        ["X q1", "X q2", "Y q1", "Z q2"]
    );
    assert_eq!(
        get_operations("qubit[2] q; qubit r; let a = q ++ r; x a[2]; let b = a[{2, 0}]; y b[0];"),
        ["X q2", "Y q2"]
    );
    // An alias of one qubit is a qubit, and takes no index.
    assert_eq!(
        get_operations("qubit[3] q; let one = q[2]; let all = q; x one; cx all[0], one;"),
        ["X q2", "CNOT q0 q2"]
    );
    assert_eq!(
        get_operations("let a = $1 ++ $3; cz a[0], a[1];"),
        ["CZ q1 q3"]
    );
    // An alias of bits is measured into under the names of the bits.
    assert_eq!(
        get_operations(
            "qubit[2] q; bit[3] c; bit d; let out = c[2] ++ d; out[0] = measure q[0]; \
             out[1] = measure q[1]; let last = out[1]; last = measure q[0];"
        ),
        ["Measure q0 c[2]", "Measure q1 d", "Measure q0 d"]
    );
    // A part of a part.
    assert_eq!(
        get_operations("qubit[4] q; let a = q[1:3][1:2]; x a; let b = q[1:3][0]; y b;"),
        ["X q2", "X q3", "Y q1"]
    );
}

#[test]
fn an_alias_of_a_block_ends_with_it() {
    assert_eq!(
        get_operations(
            "qubit[4] q;
for int i in [0:2] { let pair = q[i:i + 1]; cz pair[0], pair[1]; }"
        ),
        ["CZ q0 q1", "CZ q1 q2", "CZ q2 q3"]
    );
    let (kind, text) = get_refusal("qubit[2] q; { let a = q[0]; } x a;");
    assert_eq!(kind, ErrorKind::InvalidInput);
    assert_eq!(text, "line 1, column 33: 'a' is not a declared qubit");
}

#[test]
fn a_value_that_makes_no_sense_is_invalid_input_with_its_place() {
    let cases = [
        (
            "int n = 2.5;",
            "line 1, column 5: the value of the variable 'n' is not a whole number",
        ),
        (
            "int n = 1; n = 2.5;",
            "line 1, column 12: the value that 'n' is given is not a whole number",
        ),
        (
            "uint n = 0; n -= 1;",
            "line 1, column 13: the value that 'n' is given is -1, and a uint is not negative",
        ),
        (
            "int[8] n = 127; n += 1;",
            "line 1, column 17: the value that 'n' is given is 128, which does not fit in int[8]",
        ),
        (
            "bool b = 1;",
            "line 1, column 6: the value of the variable 'b' is a number, not true or false",
        ),
        (
            "float t = true;",
            "line 1, column 7: the value of the variable 't' is true or false, not a number",
        ),
        (
            "duration d = 5;",
            "line 1, column 10: the value of the variable 'd' is not a duration",
        ),
        (
            "int n; qubit[2] q; x q[n];",
            "line 1, column 24: 'n' has no value yet",
        ),
        ("int n; n += 1;", "line 1, column 8: 'n' has no value yet"),
        (
            "const int n = 1; n = 2;",
            "line 1, column 18: 'n' is a constant, and is given no other value",
        ),
        (
            "for int i in [0:1] { i = 2; }",
            "line 1, column 22: 'i' is a constant, and is given no other value",
        ),
        (
            "n = 2;",
            "line 1, column 1: 'n' is not a constant or a variable",
        ),
        (
            "qubit q; q = 2;",
            "line 1, column 10: 'q' is a qubit, and is given no value",
        ),
        (
            "qubit q; int n = measure q;",
            "line 1, column 10: a qubit is measured into a bit",
        ),
        (
            "int n = 1; int n = 2;",
            "line 1, column 16: 'n' is declared twice",
        ),
        ("int n = 1; n /= 0;", "line 1, column 12: division by zero"),
        (
            "int n = 1 << 64;",
            "line 1, column 9: a shift is by 0 to 63 bits",
        ),
        (
            "int n = 1.5 & 1;",
            "line 1, column 9: '&', '|', '^', '<<' and '>>' take whole numbers",
        ),
        (
            "bool b = true + true;",
            "line 1, column 10: true and false are not numbers",
        ),
        (
            "bool b = true == 1;",
            "line 1, column 10: true or false is not combined with a number or a duration",
        ),
        (
            "bool b = 1 && true;",
            "line 1, column 10: '&&' and '||' take true or false",
        ),
        ("bool b = !1;", "line 1, column 10: '!' takes true or false"),
        (
            "float t = -true;",
            "line 1, column 11: '-' takes a number or a duration",
        ),
        (
            "qubit q; while (1) x q;",
            "line 1, column 17: a condition is true or false; a number is compared, as in 'n != 0'",
        ),
        (
            "qubit q; while (true) { }",
            "line 1, column 10: the bodies of the loops and subroutines of the program are run more than 1000000 times",
        ),
        (
            "qubit q; switch (1.5) { case 1 { x q; } }",
            "line 1, column 18: expected a whole number",
        ),
        (
            "qubit q; switch (1) { case 1, 2 { x q; } case 2 { } }",
            "line 1, column 47: the case 2 is in the 'switch' twice",
        ),
        (
            "qubit q; switch (1) { case 0.5 { x q; } }",
            "line 1, column 28: expected a whole number",
        ),
        (
            "qubit[2] q; bit c; let a = q ++ c;",
            "line 1, column 28: qubits are joined with qubits, and bits with bits",
        ),
        (
            "qubit[2] q; let a = q ++ q[0];",
            "line 1, column 21: the alias 'a' has one qubit twice",
        ),
        (
            "qubit[2] q; let a = q[0]; x a[0];",
            "line 1, column 29: 'a' is not a register and takes no index",
        ),
        (
            "qubit[2] q; let a = q[0:1]; x a[2];",
            "line 1, column 33: 'a' has 2 members; there is no 2",
        ),
        (
            "qubit[2] q; let a = r;",
            "line 1, column 21: 'r' is not a declared qubit or bit",
        ),
        (
            "qubit[2] q; let a = 1 + 2;",
            "line 1, column 21: an alias is of qubits or of bits: a register, a part of one, or several joined by '++'",
        ),
        (
            "qubit[2] q; let q = q[0];",
            "line 1, column 17: 'q' is declared twice",
        ),
        (
            "qubit[2] q; bit[2] c; let a = c; x a;",
            "line 1, column 36: 'a' is a bit, not a qubit",
        ),
        (
            "qubit[2] q; let a = q; measure q -> a;",
            "line 1, column 37: 'a' is a qubit, not a bit",
        ),
        (
            "qubit[3] q; let a = q[0:1][3] ++ q[2];",
            "line 1, column 28: the alias has 2 members; there is no 3",
        ),
    ];
    let mut differences = Vec::new();
    for (program, expected) in cases {
        let (kind, message) = get_refusal(program);
        if (kind, message.as_str()) != (ErrorKind::InvalidInput, expected) {
            differences.push(format!(
                "{program}\n  expected {expected}\n  actual   {kind:?} {message}"
            ));
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn a_value_that_is_not_worked_out_while_converting_is_unsupported_with_its_place() {
    let cases = [
        (
            "qubit q; bit c; c = measure q; int n = int(c);",
            "line 1, column 44: a value from 'c' is not converted yet: what is measured is not known before the program is run",
        ),
        (
            "qubit q; bit c; int n; n = c;",
            "line 1, column 28: a value from 'c' is not converted yet: what is measured is not known before the program is run",
        ),
        (
            "qubit q; bit c; while (c == 0) { c = measure q; }",
            "line 1, column 24: a 'while' on 'c' is not converted yet: what is measured is not known before the program is run",
        ),
        (
            "qubit q; bit[2] c; let b = c[0]; switch (int(b)) { default { x q; } }",
            "line 1, column 46: a 'switch' on 'b' is not converted yet: what is measured is not known before the program is run",
        ),
        (
            "bit c; c = 1;",
            "line 1, column 8: a bit that is given a value is not converted yet",
        ),
        (
            "complex z = 1.0;",
            "line 1, column 1: the variable 'z' is not a float, an angle, an int, a uint, a bool or a duration",
        ),
        (
            "stretch s;",
            "line 1, column 1: the variable 's' is not a float, an angle, an int, a uint, a bool or a duration",
        ),
        (
            "qubit q; { let q = q; }",
            "line 1, column 16: 'q' hides a qubit, a bit or an alias, which is not converted yet",
        ),
    ];
    let mut differences = Vec::new();
    for (program, expected) in cases {
        let (kind, message) = get_refusal(program);
        if (kind, message.as_str()) != (ErrorKind::Unsupported, expected) {
            differences.push(format!(
                "{program}\n  expected {expected}\n  actual   {kind:?} {message}"
            ));
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn a_name_of_a_constant_of_the_language_is_not_declared() {
    let message = |name: &str| {
        format!("'{name}' is a constant of the language, and nothing else is given its name")
    };
    let cases = [
        ("float pi = 1.0;", 7, "pi"),
        ("const float euler = 1.0;", 13, "euler"),
        ("duration tau = 100ns;", 10, "tau"),
        ("int τ = 1;", 5, "τ"),
        ("for float pi in {1.0} { }", 11, "pi"),
        ("qubit tau;", 7, "tau"),
        ("bit pi;", 5, "pi"),
        ("qubit q; let tau = q;", 14, "tau"),
        ("gate tau a { }", 6, "tau"),
        ("gate g(pi) a { rx(pi) a; }", 8, "pi"),
        ("gate g euler { }", 8, "euler"),
        ("def tau() { }", 5, "tau"),
        ("def f(float pi) { }", 13, "pi"),
        ("def f(qubit tau) { }", 13, "tau"),
    ];
    for (program, column, name) in cases {
        let (kind, text) = get_refusal(program);
        assert_eq!(kind, ErrorKind::InvalidInput, "{program}: {text}");
        assert_eq!(
            text,
            format!("line 1, column {column}: {}", message(name)),
            "{program}"
        );
    }
}

#[test]
fn a_shift_past_the_bits_of_a_whole_number_is_refused() {
    assert_eq!(
        get_operations(
            "qubit q; int a = 1 << 62; int b = -1 << 63; int c = -4 << 61; int d = 0 << 63;
             if (a == 4611686018427387904 && b < 0 && c < 0 && d == 0 && -8 >> 1 == -4) x q;"
        ),
        ["X q0"]
    );
    let cases = [
        (
            "int a = 1 << 63;",
            "line 1, column 9: the number is too large",
        ),
        (
            "int a = 1 << 62 << 1;",
            "line 1, column 9: the number is too large",
        ),
        (
            "int a = 3 << 62;",
            "line 1, column 9: the number is too large",
        ),
        (
            "int a = -2 << 63;",
            "line 1, column 9: the number is too large",
        ),
        (
            "uint a = 1; a <<= 63;",
            "line 1, column 13: the number is too large",
        ),
    ];
    for (program, expected) in cases {
        let (kind, text) = get_refusal(program);
        assert_eq!(kind, ErrorKind::InvalidInput, "{program}: {text}");
        assert_eq!(text, expected, "{program}");
    }
}

#[test]
fn a_value_from_a_bit_is_unsupported_wherever_it_is_read() {
    let cases = [
        ("qubit q; bit c; c = measure q; rx(c) q;", 35),
        ("qubit[2] q; bit c; c = measure q[0]; x q[c];", 42),
        ("qubit q; output bit c; c = measure q; rx(2 * c) q;", 46),
        (
            "qubit q; bit[2] c; c[0] = measure q; delay[c[0] * 10ns] q;",
            44,
        ),
    ];
    for (program, column) in cases {
        let (kind, text) = get_refusal(program);
        assert_eq!(kind, ErrorKind::Unsupported, "{program}: {text}");
        let expected = format!(
            "line 1, column {column}: a value from 'c' is not converted yet: what is measured \
             is not known before the program is run"
        );
        assert_eq!(text, expected, "{program}");
    }
    // A variable of a block that has the name of a bit is read as the variable.
    let (kind, text) = get_refusal("qubit q; bit c; { rx(d) q; }");
    assert_eq!(kind, ErrorKind::InvalidInput, "{text}");
    assert_eq!(
        text,
        "line 1, column 22: 'd' is not a constant or a variable"
    );
}

#[test]
fn a_name_that_is_declared_again_in_its_block_is_declared_twice() {
    let cases = [
        ("qubit[2] q; { let n = q[1]; let n = q[0]; }", 33),
        ("qubit[2] q; { int n = 1; let n = q[0]; }", 30),
        ("qubit[2] q; { let n = q[0]; int n = 1; }", 33),
        (
            "qubit[2] q; for int i in [0:1] { let n = q[i]; let n = q[i]; }",
            52,
        ),
    ];
    for (program, column) in cases {
        let (kind, text) = get_refusal(program);
        assert_eq!(kind, ErrorKind::InvalidInput, "{program}: {text}");
        assert_eq!(
            text,
            format!("line 1, column {column}: 'n' is declared twice"),
            "{program}"
        );
    }
    // One of a block that has the name of one outside it hides it, which is not converted.
    let cases = [
        ("qubit[2] q; let a = q[0]; { int a = 1; }", 33, "a"),
        ("qubit[2] q; { int q = 1; }", 19, "q"),
        ("bit c; { int c = 1; }", 14, "c"),
        ("qubit[2] q; let a = q[0]; { let a = q[1]; }", 33, "a"),
    ];
    for (program, column, name) in cases {
        let (kind, text) = get_refusal(program);
        assert_eq!(kind, ErrorKind::Unsupported, "{program}: {text}");
        let expected = format!(
            "line 1, column {column}: '{name}' hides a qubit, a bit or an alias, which is not \
             converted yet"
        );
        assert_eq!(text, expected, "{program}");
    }
}

#[test]
fn a_tilde_flips_the_bits_of_a_whole_number() {
    assert_eq!(
        get_operations(
            "qubit q; int a = ~5; int b = ~-1; int[8] c = ~127;
             if (a == -6 && b == 0 && c == -128 && ~~7 == 7 && (~0 & 255) == 255) x q;"
        ),
        ["X q0"]
    );
    let cases = [
        (
            "bool b = ~true;",
            "line 1, column 10: '~' takes a whole number",
        ),
        (
            "float t = ~1.5;",
            "line 1, column 11: '~' takes a whole number",
        ),
        (
            "uint n = ~0;",
            "line 1, column 6: the value of the variable 'n' is -1, and a uint is not negative",
        ),
    ];
    for (program, expected) in cases {
        let (kind, text) = get_refusal(program);
        assert_eq!(kind, ErrorKind::InvalidInput, "{program}: {text}");
        assert_eq!(text, expected, "{program}");
    }
}
