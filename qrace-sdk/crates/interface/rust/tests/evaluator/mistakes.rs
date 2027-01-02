// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2027
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! What is found wrong with a program before it is run.

use qrace::evaluator::find_mistakes;
use qrace_control::qasm::parse;

#[test]
fn each_gate_with_a_mistake_is_found() {
    let text = "qubit[2] q;\nbit[3] c;\nh q[5];\ncx q[0], q[0];\nbarrier q[3];\nc = measure q;\n\
                h q[7];";

    assert_eq!(
        find_messages(text),
        [
            "line 3, column 3: 'q' has 2 members, and none at 5",
            "line 4, column 1: the gate 'cx' is on 'q[0]' twice",
            "line 5, column 9: 'q' has 2 members, and none at 3",
            "line 6, column 1: 2 qubits are measured into 3 bits",
        ]
    );
}

#[test]
fn nothing_is_said_of_what_may_depend_on_a_mistake() {
    for text in [
        "qubit[2] q;\nlet r = q[5];\nh r;\nx q[7];",
        "qubit[2] q; int i = 5; if (true) { i = 0; x q[9]; } x q[i];",
        "qubit[2] q; int i = 5; i = 1 / 0; x q[i];",
    ] {
        assert_eq!(find_messages(text).len(), 1, "{text}");
    }
}

#[test]
fn what_is_not_worked_out_is_no_mistake() {
    for text in [
        "while (true) { }",
        "input int n; qubit[2] q; h q[n];",
        "input float t; int n = int(t); bit[n] c;",
        "qubit q; bit c; c = measure q; while (c) { c = measure q; }",
        "include \"own.inc\"; qubit q; own q;",
        "qubit[60000] q; h q;",
        "bit[2] c; for bit b in c { }",
        "qubit[2] q; int i = 5; for int k in [0:20000] { i = 0; } x q[i];",
        "qubit[2] q; int i = 5; if (true) { delay[1dt] q; i = 0; } x q[i];",
    ] {
        assert_eq!(find_messages(text), [""; 0], "{text}");
    }
}

fn find_messages(text: &str) -> Vec<String> {
    let mut messages = Vec::new();
    for mistake in find_mistakes(&parse(text).unwrap()) {
        let shown = mistake.to_string();
        let (_, message) = shown.split_once(": ").unwrap();
        messages.push(message.to_owned());
    }
    messages
}
