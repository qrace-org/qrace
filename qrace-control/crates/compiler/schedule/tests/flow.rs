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

//! Tests of the conversion of `for` loops and `if` statements over constants, which are worked
//! out while a program is converted.

use qrace_control_error::{Error, ErrorKind};
use qrace_control_qasm::parse;
use qrace_control_schedule::{
    ConversionOptions, LoopStrategy, convert_to_schedule, convert_to_schedule_with,
};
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
            "line 1, column 26: 'n' is not a constant or a variable",
        ),
        (
            "qubit q; for int i in {0.5} x q;",
            "line 1, column 18: the value of the loop variable 'i' is not a whole number",
        ),
        (
            "qubit q; for uint i in {-1} x q;",
            "line 1, column 19: the value of the loop variable 'i' is -1, and a uint is not negative",
        ),
        (
            "qubit q; for int[2] i in [0:9] x q;",
            "line 1, column 21: the value of the loop variable 'i' is 2, which does not fit in int[2]",
        ),
        (
            "qubit q; for int i in [0:2000000] x q;",
            "line 1, column 10: a 'for' runs its body at most 1000000 times, not 2000001",
        ),
        (
            "qubit q; for int i in [1:1000] for int j in [1:1000] for int k in [1:2] { }",
            "the bodies of the loops and subroutines of the program are run more than 1000000 times",
        ),
        (
            "qubit q; if (1ns < 2) x q;",
            "line 1, column 14: a duration is compared with a duration, not a number",
        ),
        (
            "qubit q; if (n > 2) x q;",
            "line 1, column 14: 'n' is not a constant or a variable",
        ),
        (
            "qubit q; if (true) { const int n = 1; } rx(n) q;",
            "line 1, column 44: 'n' is not a constant or a variable",
        ),
        (
            "qubit q; for int i in [0:1] { } rx(i) q;",
            "line 1, column 36: 'i' is not a constant or a variable",
        ),
        (
            "qubit q; if (1) x q;",
            "line 1, column 14: a condition is true or false; a number is compared, as in 'n != 0'",
        ),
        (
            "qubit q; for bool b in {1} x q;",
            "line 1, column 19: the value of the loop variable 'b' is a number, not true or false",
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

/// The program's operations as JSON.
fn get_schedule(program: &str) -> Value {
    let tree = parse(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    let schedule = convert_to_schedule(&tree).unwrap_or_else(|error| panic!("{program}: {error}"));
    serde_json::to_value(schedule).unwrap()["operations"].clone()
}

#[test]
fn an_if_on_a_measured_bit_is_a_conditional_on_the_qubit_that_was_measured() {
    let written = get_schedule("qubit q; bit c; c = measure q; if (c) { x q; h q; }");
    let compared =
        get_schedule("qubit q; bit[2] c; c[1] = measure q; if (1 == c[1]) { x q; h q; }");
    let unequal = get_schedule("qubit q; bit c; c = measure q; if (c != false) { x q; h q; }");

    assert_eq!(
        written,
        serde_json::json!([
            {
                "name": "Measure", "qubits": ["q0"], "acq_label": "c",
                "acq_protocol": "ThresholdedIQIntegration",
                "average_segment_repetitions": false, "feedback_trigger_label": "q0",
                "label": "0",
            },
            {
                "name": "ConditionalOperation", "feedback_trigger_label": "q0",
                // What the cluster takes to send the result to every module, after what it
                // follows, named so that the gap is after it however the schedule is compiled.
                "ref_op": "0", "rel_time": 364e-9,
                "body": {"name": "Schedule", "schedule": {
                    "name": "if at line 1, column 36", "repetitions": 1,
                    "operations": [
                        {"name": "X", "qubit": "q0"},
                        {"name": "H", "qubits": ["q0"]},
                    ],
                }},
            },
        ])
    );
    assert_eq!(
        compared[1]["body"]["schedule"]["operations"],
        written[1]["body"]["schedule"]["operations"]
    );
    assert_eq!(compared[0]["feedback_trigger_label"], "q0");
    assert_eq!(unequal[1]["feedback_trigger_label"], "q0");
}

#[test]
fn an_if_on_a_measured_bit_waits_for_the_bit_and_for_the_qubits_it_is_on() {
    let operations = get_schedule(
        "qubit[3] q; bit[2] c; c = measure q[0:1]; x q[2]; y q[2]; if (c[1]) { x q[2]; x q[0]; } x q[1]; z q[2];",
    );

    // The two that are measured together are one schedule: only the one tested sends its result.
    let together = &operations[0]["schedule"]["operations"];
    assert_eq!(together[0].get("feedback_trigger_label"), None);
    assert_eq!(together[1]["feedback_trigger_label"], "q1");
    let conditional = &operations[3];
    assert_eq!(conditional["name"], "ConditionalOperation");
    assert_eq!(conditional["feedback_trigger_label"], "q1");
    // It starts after the measurement and after the Y, the last on a qubit it is on.
    assert_eq!(conditional["ref_op"], operations[0]["label"]);
    assert_eq!(conditional["rel_time"], 364e-9);
    let constraints = conditional["timing_constraints"].as_array().unwrap();
    assert_eq!(constraints.len(), 1);
    assert_eq!(constraints[0]["ref_schedulable"], operations[2]["label"]);
    assert_eq!(constraints[0]["rel_time"], 364e-9);
    // Its statements are placed as those of a program are: both start it.
    let body = &conditional["body"]["schedule"]["operations"];
    assert_eq!(body[1]["ref_pt"], "start");
    // What is not in it waits for it only on the qubits it is on.
    assert_eq!(operations[4]["name"], "X");
    assert_eq!(operations[4]["ref_op"], operations[0]["label"]);
    assert_eq!(operations[5]["name"], "Z");
    assert_eq!(operations[5]["ref_op"], conditional["label"]);
}

#[test]
fn an_if_on_a_measured_bit_is_converted_in_a_loop_and_with_what_is_worked_out_in_it() {
    let operations = get_operations(
        "qubit q; bit[2] c; for int i in [0:1] { c[i] = measure q; if (c[i]) { for int j in [1:2] { rx(j * pi) q; } } }
         if (c[1]) { } if (c[1]) { id q; }",
    );
    let names: Vec<&str> = operations.iter().map(|name| name.trim()).collect();

    // An 'if' with nothing to play is no operation.
    assert_eq!(
        names,
        [
            "Measure q0 c[0]",
            "ConditionalOperation",
            "Measure q0 c[1]",
            "ConditionalOperation"
        ]
    );
}

/// The conditionals of a program, each as its operator, the labels it is on and the names of
/// what it plays.
fn get_conditionals(program: &str) -> Vec<(String, Vec<String>, Vec<String>)> {
    let operations = get_schedule(program);
    let conditionals = operations
        .as_array()
        .unwrap()
        .iter()
        .filter(|operation| operation["name"] == "ConditionalOperation");
    let get_text = |value: &Value| value.as_str().unwrap().to_owned();
    conditionals
        .map(|conditional| {
            let operator = conditional.get("feedback_trigger_operator");
            let operator = operator.map_or_else(|| "or".to_owned(), get_text);
            let mut labels = vec![get_text(&conditional["feedback_trigger_label"])];
            if let Some(others) = conditional.get("other_feedback_trigger_labels") {
                labels.extend(others.as_array().unwrap().iter().map(get_text));
            }
            let body = conditional["body"]["schedule"]["operations"].as_array();
            let played = body.unwrap().iter().map(|played| get_text(&played["name"]));
            (operator, labels, played.collect())
        })
        .collect()
}

fn played(operator: &str, labels: &[&str], names: &[&str]) -> (String, Vec<String>, Vec<String>) {
    let owned = |texts: &[&str]| texts.iter().map(|text| (*text).to_owned()).collect();
    (operator.to_owned(), owned(labels), owned(names))
}

#[test]
fn an_if_on_a_bit_that_is_0_is_played_if_no_result_came() {
    let start = "qubit q; bit c; c = measure q;";
    for condition in ["!c", "c == 0", "c != 1", "~c", "false == c", "!(c == 1)"] {
        let program = format!("{start} if ({condition}) x q;");
        assert_eq!(
            get_conditionals(&program),
            [played("nor", &["q0"], &["X"])],
            "{program}"
        );
    }
}

#[test]
fn an_else_is_played_after_the_if_on_what_is_left() {
    assert_eq!(
        get_conditionals("qubit q; bit c; c = measure q; if (c) { x q; } else { y q; z q; }"),
        [
            played("or", &["q0"], &["X"]),
            played("nor", &["q0"], &["Y", "Z"])
        ]
    );
    // The second waits for the first, and for the result again.
    let operations = get_schedule("qubit q; bit c; c = measure q; if (c) x q; else y q;");
    assert_eq!(operations[2]["ref_op"], operations[1]["label"]);
    assert_eq!(operations[2]["rel_time"], 364e-9);
}

#[test]
fn an_if_on_several_bits_is_played_on_what_a_cluster_makes_of_them() {
    let start = "qubit[3] q; bit[3] c; c[0:1] = measure q[0:1];";
    let cases = [
        ("c[0] && c[1]", "and"),
        ("c[0:1] == 3", "and"),
        ("c[0] & c[1]", "and"),
        ("c[0] == 1 && int(c[1]) == 1", "and"),
        ("c[0] || c[1]", "or"),
        ("c[0:1]", "or"),
        ("c[0:1] != 0", "or"),
        ("!c[0] && !c[1]", "nor"),
        ("c[0:1] == 0", "nor"),
        ("!(c[0] || c[1])", "nor"),
        ("!c[0] || !c[1]", "nand"),
        ("c[0:1] != 3", "nand"),
        // `~` turns each bit of a register over, and is `!` of one bit and of a bool.
        ("~c[0:1]", "nand"),
        ("~bit[2](c[0:1])", "nand"),
        ("!~c[0:1]", "and"),
        ("~bool(c[0:1])", "nor"),
        ("~c[0] && ~c[1]", "nor"),
        ("~(c[0] && c[1])", "nand"),
        ("c[0] != c[1]", "xor"),
        ("c[0] ^ c[1]", "xor"),
        ("c[0] == c[1]", "xnor"),
    ];
    for (condition, operator) in cases {
        let program = format!("{start} if ({condition}) x q[2];");
        assert_eq!(
            get_conditionals(&program),
            [played(operator, &["q0", "q1"], &["X"])],
            "{program}"
        );
    }
    // Each of the measurements sends its result.
    let operations = get_schedule(&format!("{start} if (c[0] && c[1]) x q[2];"));
    let together = &operations[0]["schedule"]["operations"];
    assert_eq!(together[0]["feedback_trigger_label"], "q0");
    assert_eq!(together[1]["feedback_trigger_label"], "q1");
}

#[test]
fn what_is_known_in_a_condition_on_what_is_measured_is_worked_out() {
    let start = "qubit[2] q; bit[2] c; c = measure q; bool yes = true; bit[2] d = 2;";
    let conditional = |condition: &str| {
        get_conditionals(&format!("{start} if ({condition}) x q[0]; else y q[0];"))
    };
    let both = [
        played("or", &["q0"], &["X"]),
        played("nor", &["q0"], &["Y"]),
    ];
    assert_eq!(conditional("c[0] && yes"), both);
    assert_eq!(conditional("c[0] && d[1]"), both);
    assert_eq!(conditional("c[0] || d[0]"), both);
    assert_eq!(conditional("c[0] == d[1]"), both);
    // A condition that is known whatever is measured is no conditional.
    assert_eq!(conditional("c[0] && !yes"), []);
    assert_eq!(conditional("c[0] || yes"), []);
    assert_eq!(conditional("c == 7"), []);
    assert_eq!(
        get_operations(&format!("{start} if (c[0] && !yes) x q[0]; else y q[0];"))[1].trim(),
        "Y q0"
    );
}

#[test]
fn an_if_in_another_is_played_on_both_between_what_is_around_it() {
    let start = "qubit[3] q; bit[2] c; c = measure q[0:1];";
    assert_eq!(
        get_conditionals(&format!(
            "{start} if (c[0]) {{ x q[2]; if (c[1]) {{ y q[2]; }} z q[2]; h q[2]; }}"
        )),
        [
            played("or", &["q0"], &["X"]),
            played("and", &["q0", "q1"], &["Y"]),
            played("or", &["q0"], &["Z", "H"]),
        ]
    );
    assert_eq!(
        get_conditionals(&format!(
            "{start} if (!c[0]) {{ if (!c[1]) {{ y q[2]; }} }} else {{ if (c[1]) x q[2]; }}"
        )),
        [
            played("nor", &["q0", "q1"], &["Y"]),
            played("and", &["q0", "q1"], &["X"]),
        ]
    );
    // One in a loop of the other is played in each pass, and one that the other rules out
    // is not played.
    assert_eq!(
        get_conditionals(&format!(
            "{start} if (c[0]) {{ for int i in [0:1] {{ if (c[1]) x q[2]; y q[2]; }} if (!c[0]) z q[2]; }}"
        )),
        [
            played("and", &["q0", "q1"], &["X"]),
            played("or", &["q0"], &["Y"]),
            played("and", &["q0", "q1"], &["X"]),
            played("or", &["q0"], &["Y"]),
        ]
    );
}

#[test]
fn a_switch_on_what_is_measured_is_an_if_for_each_case() {
    assert_eq!(
        get_conditionals(
            "qubit q; bit c; c = measure q; switch (c) { case 0 { x q; } case 1 { y q; } default { z q; } }"
        ),
        [
            played("nor", &["q0"], &["X"]),
            played("or", &["q0"], &["Y"])
        ]
    );
    assert_eq!(
        get_conditionals(
            "qubit q; bit c; c = measure q; switch (int(c)) { case 1 { x q; } default { y q; } }"
        ),
        [
            played("or", &["q0"], &["X"]),
            played("nor", &["q0"], &["Y"])
        ]
    );
    assert_eq!(
        get_conditionals(
            "qubit[3] q; bit[2] c; c = measure q[0:1]; switch (c) { case 0 { x q[2]; } case 3, 5 { y q[2]; } }"
        ),
        [
            played("nor", &["q0", "q1"], &["X"]),
            played("and", &["q0", "q1"], &["Y"])
        ]
    );
}

#[test]
fn an_if_on_bits_of_which_some_are_known_is_played_on_those_that_are_measured() {
    let start = "qubit[3] q; bit[3] c; c[0] = measure q[0]; c[2] = measure q[2];";
    let on = |operator: &str, labels: &[&str]| vec![played(operator, labels, &["X"])];
    let cases = [
        // The bit that is known is the bit of the number, and the others are played on.
        ("c[1] = 1; if (c == 7) x q[1];", on("and", &["q0", "q2"])),
        ("c[1] = 1; if (c == 2) x q[1];", on("nor", &["q0", "q2"])),
        ("c[1] = 0; if (c == 5) x q[1];", on("and", &["q0", "q2"])),
        ("c[1] = 0; if (c) x q[1];", on("or", &["q0", "q2"])),
        ("c[1] = 0; if (c[0:1] == 1) x q[1];", on("or", &["q0"])),
        // It is not the bit of the number, or it is a 1 among bits of which any is tested.
        ("c[1] = 1; if (c == 5) x q[1];", vec![]),
        ("c[1] = 1; if (c) x q[1];", vec![]),
    ];
    for (rest, conditionals) in cases {
        let program = format!("{start} {rest}");
        assert_eq!(get_conditionals(&program), conditionals, "{program}");
    }
    let names = |rest: &str| -> Vec<String> {
        let operations = get_schedule(&format!("{start} {rest}"));
        let names = operations.as_array().unwrap().iter();
        names
            .map(|operation| operation["name"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(
        names("c[1] = 1; if (c == 5) x q[1];"),
        ["Measure", "Measure"]
    );
    assert_eq!(
        names("c[1] = 1; if (c) x q[1];"),
        ["Measure", "Measure", "X"]
    );
}

#[test]
fn an_if_on_a_bit_that_was_measured_in_a_box_is_played_after_the_box() {
    let operations = get_schedule(
        "qubit[2] q; bit c; box[4us] { box[2us] { c = measure q[1]; } x q[0]; } if (c) x q[0];",
    );

    let outer = &operations[0]["schedule"]["operations"];
    let inner = outer
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "Schedule")
        .unwrap();
    let measurement = inner["schedule"]["operations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "Measure")
        .unwrap();
    assert_eq!(measurement["feedback_trigger_label"], "q1");
    assert_eq!(operations[1]["name"], "ConditionalOperation");
    assert_eq!(operations[1]["feedback_trigger_label"], "q1");
}

#[test]
fn an_if_in_a_box_is_on_a_bit_measured_outside_it_or_in_another() {
    let cases = [
        "c = measure q[1]; box[2us] { if (c) x q[0]; }",
        "box[2us] { c = measure q[1]; } box[2us] { box[1us] { if (c) x q[0]; } }",
        "box[4us] { box[2us] { c = measure q[1]; } } box[2us] { if (c) x q[0]; }",
    ];
    for rest in cases {
        let program = format!("qubit[2] q; bit c; {rest}");
        let schedule = get_schedule(&program).to_string();
        let label = "\"feedback_trigger_label\":\"q1\"";
        // The measurement sends its result, and the conditional plays on it.
        assert_eq!(schedule.matches(label).count(), 2, "{program}: {schedule}");
    }
}

#[test]
fn conditions_that_are_one_operator_together_are_played_as_it() {
    let start = "qubit[2] q; bit[2] c; c = measure q;";
    let on = |operator: &str, labels: &[&str]| played(operator, labels, &["X"]);
    let both = ["q0", "q1"];
    let cases = [
        ("if (c[0]) { if (c) x q[0]; }", on("or", &["q0"])),
        ("if (c) { if (c[0]) x q[0]; }", on("or", &["q0"])),
        ("if (!c[1]) { if (~c) x q[0]; }", on("nor", &["q1"])),
        ("if (c) { if (!c[0] || !c[1]) x q[0]; }", on("xor", &both)),
        ("if (c[0] ^ c[1]) { if (c) x q[0]; }", on("xor", &both)),
        ("if (c[0] == c[1]) { if (c[0]) x q[0]; }", on("and", &both)),
        ("if (c[0] == c[1]) { if (!c[1]) x q[0]; }", on("nor", &both)),
        (
            "if ((c[0] && c[1]) || (!c[0] && !c[1])) x q[0];",
            on("xnor", &both),
        ),
    ];
    for (rest, conditional) in cases {
        let program = format!("{start} {rest}");
        assert_eq!(get_conditionals(&program), [conditional], "{program}");
    }
    // Conditions that never hold together play nothing.
    let never = format!("{start} if (c[0] ^ c[1]) {{ if (c[0] == c[1]) x q[0]; }}");
    assert_eq!(get_conditionals(&never), []);
    let switched = "switch (c) { case 0 { x q[0]; } case 3 { y q[0]; } default { z q[0]; } }";
    assert_eq!(
        get_conditionals(&format!("{start} {switched}")),
        [
            played("nor", &both, &["X"]),
            played("and", &both, &["Y"]),
            played("xor", &both, &["Z"]),
        ]
    );
}

#[test]
fn a_measurement_in_an_if_on_what_is_measured_is_played_on_it() {
    let operations = get_schedule(
        "qubit[2] q; bit[2] c; c[0] = measure q[0]; if (c[0]) { c[1] = measure q[1]; measure q[0]; }",
    );

    let body = &operations[1]["body"]["schedule"]["operations"];
    assert_eq!(body[0]["name"], "Measure");
    assert_eq!(body[0]["acq_label"], "c[1]");
    assert_eq!(body[1]["name"], "Measure");
    assert_eq!(body[1].get("acq_label"), None);
}

#[test]
fn an_if_on_what_is_measured_that_a_cluster_does_not_play_is_unsupported_with_its_place() {
    let start = "qubit[2] q; bit[2] c; int n = 0; c[0] = measure q[0];";
    let none = "an 'if' on what is measured is converted when a cluster plays on it: when it \
                holds if all its bits are 1, if all are 0, if any is 1, if any is 0, or if two \
                bits differ or are the same. This one is none of these";
    let cases = [
        ("c[1] = measure q[1]; if (c[0] && !c[1]) x q[0];", none),
        ("c[1] = measure q[1]; if (c[0] + c[1] == 2) x q[0];", none),
        ("c[1] = measure q[1]; if (c[0] < c[1]) x q[0];", none),
        ("c[1] = measure q[1]; if (~int(c)) x q[0];", none),
        (
            "c[1] = measure q[1]; if (c == 1) x q[0];",
            "an 'if' on 2 bits that are 1 is not converted yet: a cluster plays on bits that \
             are all 1, which is 3, or all 0",
        ),
        (
            "c[1] = measure q[1]; if (c == c) x q[0];",
            "an 'if' that compares what is measured with what is measured is converted when \
             each side is one bit, and they are two",
        ),
        (
            "c[1] = measure q[1]; if (c[0] ^ c[1]) { if (c[0]) x q[0]; }",
            "an 'if' on what is measured in another is converted when a cluster plays on both \
             conditions as on one: this one, with the one it is in, is none that it plays on",
        ),
        (
            "c[1] = measure q[1]; if ((c[0] && !c[1]) || (!c[0] && c[1])) x q[0];",
            none,
        ),
        (
            "bit[3] d; d[0] = c[0]; d[1] = 1; d[2] = measure q[1]; if (d == 3) x q[0];",
            "an 'if' on 3 bits that are 3 is not converted yet: a cluster plays on bits that \
             are all 1 or all 0, and those of them that are measured are neither",
        ),
        (
            "c[1] = measure q[1]; if (c[0]) { if (c[1]) y q[0]; else x q[0]; }",
            "an 'if' on what is measured in another is converted when a cluster plays on both \
             conditions as on one: this one, with the one it is in, is none that it plays on",
        ),
        (
            "c[1] = measure q[1]; if (c[0]) { box[100ns] { if (c[1]) x q[0]; } }",
            "an 'if' on what is measured in a box with a duration, or in a gate with one, that \
             is in another 'if' on what is measured is not converted yet",
        ),
        (
            "if (c[0]) { c[1] = measure q[1]; } if (c[1]) x q[0];",
            "an 'if' on 'c[1]', which was measured into in an 'if' on what is measured, is not \
             converted yet: in a repetition that leaves the measurement out, 'c[1]' keeps the \
             value it had, and a cluster does not play on that yet",
        ),
        (
            "c[1] = 0; if (c[0]) { c[1] = measure q[1]; } box[2us] { if (c[1]) x q[0]; }",
            "an 'if' on 'c[1]', which was measured into in an 'if' on what is measured",
        ),
        (
            "if (c[0]) { n = 1; }",
            "a value given to 'n' in an 'if' on what is measured is not converted yet",
        ),
        (
            "if (c[0]) { n += 1; }",
            "a value given to 'n' in an 'if' on what is measured is not converted yet",
        ),
        (
            "if (c[0]) { end; }",
            "an 'end', a 'break', a 'continue' or a 'return' that leaves an 'if' on what is measured",
        ),
        (
            "for int i in [0:1] { if (c[0]) { break; } }",
            "an 'end', a 'break', a 'continue' or a 'return' that leaves an 'if'",
        ),
        (
            "c[1] = measure q[0]; if (c[0]) x q[0];",
            "an 'if' on 'c[0]', which 'q0' was measured into, after 'q0' was measured again",
        ),
        (
            "measure q[0]; if (c[0]) x q[0];",
            "after 'q0' was measured again",
        ),
    ];
    for (rest, message) in cases {
        let program = format!("{start} {rest}");
        let (kind, text) = get_refusal(&program);
        assert_eq!(kind, ErrorKind::Unsupported, "{program}: {text}");
        assert!(text.contains(message), "{program}: {text}");
        assert!(text.starts_with("line 1, column "), "{program}: {text}");
    }
}

#[test]
fn an_if_on_a_bit_that_was_not_measured_or_is_never_the_value_is_invalid_input() {
    let cases = [
        (
            "qubit q; bit[2] c; if (c[0] == 1) x q;",
            "line 1, column 24: an 'if' on 'c[0]', which was given no value and nothing was measured into",
        ),
        (
            "qubit q; bit c; c = measure q; if (c == 2) x q;",
            "line 1, column 36: what a bit is compared with is 2, and a bit is 0 or 1",
        ),
        (
            "qubit q; bit[2] c; c[0] = measure q; if (c[2]) x q;",
            "line 1, column 44: 'c' has 2 members; there is no 2",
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
            "qubit q; bit c; c = measure q; while (c) x q;",
            "line 1, column 39: a 'while' on 'c' is not converted: what is measured is not known before the program is run, and a cluster does not loop on a result",
        ),
        (
            "qubit q; bit[2] c; for bit b in c x q;",
            "line 1, column 33: a 'for' over 'c' is not converted yet",
        ),
        (
            "qubit q; for int q in [0:1] { }",
            "line 1, column 18: 'q' hides a qubit, a bit or an alias, which is not converted yet",
        ),
    ];
    for (program, message) in cases {
        let (kind, text) = get_refusal(program);
        assert_eq!(kind, ErrorKind::Unsupported, "{program}: {text}");
        assert!(text.contains(message), "{program}: {text}");
    }
}

/// A bit worked out from measured bits is given as an output, but a cluster cannot play on it.
#[test]
fn an_if_on_a_bit_worked_out_from_measured_bits_is_refused() {
    let program = r#"OPENQASM 3;
qubit[2] q;
bit[2] c;
bit d;
c = measure q;
d = c[0] ^ c[1];
if (d) x q[0];
"#;
    let (kind, text) = get_refusal(program);
    assert_eq!(kind, ErrorKind::Unsupported, "{text}");
}

#[test]
fn a_program_that_writes_out_more_than_the_options_allow_is_refused() {
    let mut options = ConversionOptions::default();
    options.loop_strategy = Some(LoopStrategy::Unrolled);
    options.max_operations = Some(10);
    let convert = |text: &str| {
        let text = format!("include \"stdgates.inc\";\nqubit q;\n{text}");
        convert_to_schedule_with(&parse(&text).expect("it parses"), &options)
    };

    let ten = convert("for int i in [1:10] { x q; }").expect("ten are allowed");

    assert_eq!(ten.operations.len(), 10);
    for text in [
        "for int i in [1:1000000] { x q; }",
        "if (true) { for int i in [1:11] { x q; } }",
    ] {
        let error = convert(text).expect_err("it is too much");
        assert!(
            error.message.contains("more than 10 operations"),
            "{}",
            error.message
        );
    }
}
