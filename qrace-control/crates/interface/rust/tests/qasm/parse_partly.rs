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

//! What is read of a program that does not parse whole.

use qrace_control::qasm::{Unparsed, parse, parse_partly};
use qrace_control::{ErrorKind, Position};

#[test]
fn every_statement_that_does_not_parse_is_told_and_the_others_are_read() {
    let text = "qubit[2] q;\nh q[0;\ncx q[0] q[1];\nbit c = ;\nx q;\n";

    let (program, unparsed) = parse_partly(text);

    assert_eq!(program.to_string(), "qubit[2] q;\nx q;\n");
    assert_eq!(
        get_messages(&unparsed),
        [
            (2, 6, "expected ']', found ';'"),
            (3, 9, "expected ';' after a gate, found 'q'"),
            (4, 9, "expected an expression, found ';'"),
        ]
    );
    assert_eq!(
        (unparsed[1].span.start_line, unparsed[1].span.end_line),
        (3, 3)
    );
}

#[test]
fn a_missing_semicolon_does_not_take_the_next_line_away() {
    let (program, unparsed) = parse_partly("OPENQASM 3.0\nqubit q\nbit c;\nh q\nx q;");

    assert_eq!(program.to_string(), "bit c;\nx q;\n");
    assert_eq!(unparsed.len(), 3);
}

#[test]
fn the_statements_around_a_mistake_in_a_block_are_read() {
    let text =
        "gate g a {\n  h a;\n  x\n}\nif (c { x q; } else { y q; }\nfor int i in [0:1] { h; x q; }";

    let (program, unparsed) = parse_partly(text);

    let expected = "gate g a {\n    h a;\n}\nfor int i in [0:1] {\n    h;\n    x q;\n}\n";
    assert_eq!(program.to_string(), expected);
    assert_eq!(unparsed.len(), 2);
}

#[test]
fn a_block_without_an_end_is_one_mistake() {
    let (program, unparsed) = parse_partly("qubit q;\ngate g a {\n  h a;\nbit c;\ndef f() {}\n");

    let messages = get_messages(&unparsed);
    assert_eq!(
        messages,
        [(6, 1, "expected '}', found the end of the program")]
    );
    assert_eq!(program.statements.len(), 2);
}

#[test]
fn a_line_that_cannot_be_read_is_passed_over() {
    let text = "qubit q;\ninclude \"half;\nh q; ? x q;\n/* y q;\nbit c;\n}\nz q;";

    let (program, unparsed) = parse_partly(text);

    assert_eq!(program.to_string(), "qubit q;\nh q;\nbit c;\nz q;\n");
    let lines: Vec<u32> = get_messages(&unparsed).iter().map(|at| at.0).collect();
    assert_eq!(lines, [2, 3, 4, 6]);
}

#[test]
fn a_program_of_another_version_is_not_read() {
    let (program, unparsed) = parse_partly("OPENQASM 2.0;\nqreg q[1];");

    assert!(program.statements.is_empty());
    assert_eq!(unparsed[0].error.kind, ErrorKind::Unsupported);
}

#[test]
fn a_program_that_parses_is_read_whole_and_no_other_is() {
    let text = "OPENQASM 3.0;\ngate g(t) a, b { rz(t) a; cx a, b; }\nqubit[2] q;\nbit[2] c;\n\
                if (c[0]) { x q[0]; } else { g(pi) q[0], q[1]; }\ncal { play(d0, w); }\nc = measure q;\n";

    for start in 0..text.len() {
        for end in start..text.len() {
            let broken = format!("{}{}", &text[..start], &text[end..]);
            let (program, unparsed) = parse_partly(&broken);
            match parse(&broken) {
                Ok(whole) => {
                    assert!(unparsed.is_empty(), "{broken}");
                    assert_eq!(program, whole);
                }
                Err(_) => assert!(!unparsed.is_empty(), "{broken}"),
            }
        }
    }
}

/// The line, the column and the words of each mistake.
fn get_messages(unparsed: &[Unparsed]) -> Vec<(u32, u32, &str)> {
    let mut messages = Vec::new();
    for Unparsed { error, .. } in unparsed {
        let Position { line, column } = error.position.unwrap();
        messages.push((line, column, error.message.as_str()));
    }
    messages
}
