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

//! What the parser says of a program it refuses, where its nodes end, and how deep it goes.

use qrace_control_error::{Error, ErrorKind, Position};
use qrace_control_qasm::ast::{ExpressionKind, Span, StatementKind};
use qrace_control_qasm::parse;

/// What an error says, with its place and without its kind.
fn get_text(error: &Error) -> String {
    let shown = error.to_string();
    let (_, text) = shown.split_once(": ").unwrap();
    text.to_owned()
}

fn get_message(program: &str) -> String {
    let error = parse(program).unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{program}");
    get_text(&error)
}

#[test]
fn a_syntax_error_says_where_it_is_and_what_was_expected() {
    let cases = [
        (
            "x q",
            "line 1, column 4: expected ';' after a gate, found the end of the program",
        ),
        (
            "qubit q;\n  h q\nx q;",
            "line 3, column 1: expected ';' after a gate, found 'x'",
        ),
        ("a = (b + c;", "line 1, column 11: expected ')', found ';'"),
        (
            "a = b + ;",
            "line 1, column 9: expected an expression, found ';'",
        ),
        (
            "{ x q;",
            "line 1, column 7: expected '}', found the end of the program",
        ),
        (
            "x q; }",
            "line 1, column 6: expected a statement, found '}'",
        ),
        (
            "@a\n}",
            "line 2, column 1: expected a statement after an annotation, found '}'",
        ),
        (
            "delay q;",
            "line 1, column 7: expected '[' and the duration of the delay, found 'q'",
        ),
        (
            "reset;",
            "line 1, column 6: expected the qubits to reset, found ';'",
        ),
        (
            "measure;",
            "line 1, column 8: expected the qubits to measure, found ';'",
        ),
        (
            "inv x q;",
            "line 1, column 5: expected '@' after 'inv', found 'x'",
        ),
        (
            "pow @ x q;",
            "line 1, column 5: expected '(' after 'pow', found '@'",
        ),
        (
            "int = 1;",
            "line 1, column 5: expected a name for the variable, found '='",
        ),
        (
            "const int a;",
            "line 1, column 12: expected '=' and the value of the constant, found ';'",
        ),
        (
            "gate g { }",
            "line 1, column 8: expected a qubit of the gate, found '{'",
        ),
        (
            "for i in [0:1] x q;",
            "line 1, column 5: expected a type, found 'i'",
        ),
        (
            "if a x q;",
            "line 1, column 4: expected '(' after 'if', found 'a'",
        ),
        (
            "switch (a) { x q; }",
            "line 1, column 14: expected 'case', 'default' or '}', found 'x'",
        ),
        (
            "defcal x { }",
            "line 1, column 10: expected a qubit the 'defcal' is for, found '{'",
        ),
        (
            "ctrl @ x;",
            "line 1, column 9: expected the qubits 'x' acts on, found ';'",
        ),
        (
            "include stdgates;",
            "line 1, column 9: expected text in quotes",
        ),
        (
            "pragma\nx q;",
            "line 1, column 1: a pragma with nothing after it on its line",
        ),
    ];

    for (program, message) in cases {
        let found = get_message(program);
        assert!(found.starts_with(message), "{program}: {found}");
    }
}

#[test]
fn what_is_out_of_place_is_refused_where_it_starts() {
    let cases = [
        (
            "gate g q {\n  measure q;\n}",
            "line 2, column 3: a 'measure' in a gate",
        ),
        (
            "gate g q { reset q; }",
            "line 1, column 12: a 'reset' in a gate",
        ),
        (
            "gate g q { a = 1; }",
            "line 1, column 12: an assignment in a gate",
        ),
        (
            "gate g q { int a; }",
            "line 1, column 12: a variable is declared in a gate",
        ),
        (
            "gate g q { mz q -> c; }",
            "line 1, column 12: a call that measures, in a gate",
        ),
        ("break;", "line 1, column 1: 'break' outside a loop"),
        (
            "if (a) { continue; }",
            "line 1, column 10: 'continue' outside a loop",
        ),
        (
            "return 1;",
            "line 1, column 1: 'return' outside a subroutine",
        ),
        (
            "if (a) { qubit q; }",
            "line 1, column 10: a declaration of qubits belongs at the top of a program",
        ),
        (
            "if (a) { gate g q { } }",
            "line 1, column 10: the definition of a gate belongs at the top of a program",
        ),
        (
            "while (a) { def f() { } }",
            "line 1, column 13: the definition of a subroutine",
        ),
        (
            "def f() { extern g(); }",
            "line 1, column 11: an 'extern' belongs at the top of a program, outside every block",
        ),
        (
            "if (a) { include \"a.inc\"; }",
            "line 1, column 10: 'include' belongs at the top of a program",
        ),
        (
            "if (a) { input int b; }",
            "line 1, column 10: an 'input' declaration belongs at the top of a program",
        ),
        (
            "if (a) { pragma b\n}",
            "line 1, column 10: a pragma belongs at the top of a program",
        ),
        (
            "if (a) { array[int, 2] b; }",
            "line 1, column 10: an array is declared in a block",
        ),
        (
            "int[0] a;",
            "line 1, column 4: the size of 'int' is 1 or more",
        ),
        (
            "qreg q[-1];",
            "line 1, column 7: the size of 'qreg' is 1 or more",
        ),
        (
            "complex[int] a;",
            "line 1, column 9: the parts of a complex number are of a float type",
        ),
        (
            "array[stretch, 2] a;",
            "line 1, column 7: an array cannot hold values of type 'stretch'",
        ),
        (
            "array[int, -1] a;",
            "line 1, column 12: the size of an array is not negative",
        ),
        (
            "gphase q;",
            "line 1, column 1: 'gphase' takes one argument, the phase",
        ),
        ("a = sizeof();", "line 1, column 5: 'sizeof' takes an array"),
        (
            "switch (a) { default { } case 1 { } }",
            "line 1, column 26: a 'case' after the 'default'",
        ),
        (
            "switch (a) { default { } default { } }",
            "line 1, column 26: a second 'default'",
        ),
    ];

    for (program, message) in cases {
        let found = get_message(program);
        assert!(found.starts_with(message), "{program}: {found}");
    }
}

#[test]
fn a_version_other_than_3_is_unsupported() {
    for (program, version) in [("OPENQASM 2.0;", "2.0"), ("// old\nOPENQASM 3.2;", "3.2")] {
        let error = parse(program).unwrap_err();

        assert_eq!(error.kind, ErrorKind::Unsupported);
        assert!(
            error
                .message
                .contains(&format!("OpenQASM {version} is not supported"))
        );
    }
    let position = parse("// old\nOPENQASM 3.2;").unwrap_err().position;
    assert_eq!(
        position,
        Some(Position {
            line: 2,
            column: 10
        })
    );
    for program in ["OPENQASM 3;", "OPENQASM 3.0;", "OPENQASM 3.1;"] {
        assert!(parse(program).is_ok(), "{program}");
    }
}

#[test]
fn a_span_runs_from_the_first_character_to_the_last() {
    let program = parse("qubit[2] q;\n  rx(pi / 2)\n    q[0];").unwrap();

    let gate = &program.statements[1];
    assert_eq!(
        gate.span,
        Span {
            start_line: 2,
            start_column: 2,
            end_line: 3,
            end_column: 8
        }
    );
    let StatementKind::QuantumGate {
        name,
        arguments,
        qubits,
        ..
    } = &gate.kind
    else {
        panic!("not a gate: {gate:?}");
    };
    assert_eq!(
        name.span,
        Span {
            start_line: 2,
            start_column: 2,
            end_line: 2,
            end_column: 3
        }
    );
    assert_eq!(
        arguments[0].span,
        Span {
            start_line: 2,
            start_column: 5,
            end_line: 2,
            end_column: 10
        }
    );
    assert_eq!(
        qubits[0].get_span(),
        Span {
            start_line: 3,
            start_column: 4,
            end_line: 3,
            end_column: 7
        }
    );
    assert_eq!(
        program.span,
        Span {
            start_line: 1,
            start_column: 0,
            end_line: 3,
            end_column: 8
        }
    );
}

#[test]
fn an_empty_program_has_no_statements() {
    for text in ["", "\n\n", "// nothing\n/* at all */"] {
        let program = parse(text).unwrap();

        assert!(program.statements.is_empty());
        assert_eq!(program.version, None);
    }
}

#[test]
fn a_tree_is_written_as_json_with_the_name_of_each_node() {
    let program = parse("OPENQASM 3.0;\nmeasure $0 -> c[0];").unwrap();

    let json = serde_json::to_value(&program).unwrap();

    assert_eq!(
        json,
        serde_json::json!({
            "node": "Program",
            "span": {"start_line": 1, "start_column": 0, "end_line": 2, "end_column": 18},
            "version": "3.0",
            "statements": [{
                "node": "QuantumMeasurementStatement",
                "span": {"start_line": 2, "start_column": 0, "end_line": 2, "end_column": 18},
                "annotations": [],
                "measure": {
                    "node": "QuantumMeasurement",
                    "span": {"start_line": 2, "start_column": 0, "end_line": 2, "end_column": 9},
                    "qubit": {
                        "node": "Identifier",
                        "span": {"start_line": 2, "start_column": 8, "end_line": 2, "end_column": 9},
                        "name": "$0",
                    },
                },
                "target": {
                    "node": "IndexedIdentifier",
                    "span": {"start_line": 2, "start_column": 14, "end_line": 2, "end_column": 17},
                    "name": {
                        "node": "Identifier",
                        "span": {"start_line": 2, "start_column": 14, "end_line": 2, "end_column": 14},
                        "name": "c",
                    },
                    "indices": [[{
                        "node": "IntegerLiteral",
                        "span": {"start_line": 2, "start_column": 16, "end_line": 2, "end_column": 16},
                        "value": 0,
                    }]],
                },
            }],
        })
    );
}

/// Parses, writes as JSON and drops a program, on a thread with a stack of the size given.
fn parse_on_a_stack_of(bytes: usize, program: String) -> Result<usize, String> {
    std::thread::Builder::new()
        .stack_size(bytes)
        .spawn(move || {
            let program = parse(&program).map_err(|error| get_text(&error))?;
            Ok(serde_json::to_string(&program).unwrap().len())
        })
        .unwrap()
        .join()
        .unwrap()
}

#[test]
fn the_deepest_programs_allowed_are_parsed_and_written() {
    // What the converter promises to work in: a build for tests uses several times the stack
    // of a release build.
    let stack = if cfg!(debug_assertions) {
        1024 * 1024
    } else {
        256 * 1024
    };
    let programs = [
        format!("a = {}b{};", "(".repeat(62), ")".repeat(62)),
        format!("a = {}b;", "-".repeat(62)),
        format!("a = b{};", " + b".repeat(62)),
        format!("a = b{};", " ** b".repeat(62)),
        format!("a = b{};", "[0]".repeat(62)),
        format!("let a = b{};", " ++ b".repeat(62)),
        format!("{}x q;{}", "{".repeat(62), "}".repeat(62)),
        format!("{}x q;", "if (a) ".repeat(62)),
        format!("if (a) x q; {} else y q;", "else if (b) x q;".repeat(61)),
        format!("array[int, 1] a = {}1{};", "{".repeat(62), "}".repeat(62)),
        format!("a = {}1{};", "f(g[".repeat(30), "])".repeat(30)),
    ];

    for program in programs {
        let name: String = program.chars().take(30).collect();
        let written = parse_on_a_stack_of(stack, program);

        assert!(written.is_ok(), "{name}: {written:?}");
    }
}

#[test]
fn a_program_nested_deeper_than_the_limit_is_refused_and_does_not_overflow() {
    let programs = [
        format!("a = {}b{};", "(".repeat(10_000), ")".repeat(10_000)),
        format!("a = {}b;", "-".repeat(10_000)),
        format!("a = b{};", " + b".repeat(10_000)),
        format!("a = b{};", "[0]".repeat(10_000)),
        format!("let a = b{};", " ++ b".repeat(10_000)),
        format!("{}x q;", "{".repeat(10_000)),
        format!("{}x q;", "if (a) ".repeat(10_000)),
        format!("array[int, 1] a = {}1;", "{".repeat(10_000)),
        format!("a = {}1;", "durationof({ b = ".repeat(10_000)),
        format!("switch (a) {{ {}", "default { switch (a) { ".repeat(10_000)),
        format!("a = {}1;", "complex[".repeat(10_000)),
    ];

    for program in programs {
        let name: String = program.chars().take(30).collect();
        let message = parse_on_a_stack_of(2 * 1024 * 1024, program).unwrap_err();

        assert!(
            message.contains("nested more than 64 deep"),
            "{name}: {message}"
        );
    }
}

#[test]
fn a_literal_keeps_its_value() {
    let program = parse("a = 0x_ff;").unwrap_err();
    assert!(program.message.contains("expected ';'"), "{program}");

    let program = parse("a = 0b1_01 + 1_0.5e1 + \"1_0\";").unwrap();
    let StatementKind::ClassicalAssignment { rvalue, .. } = &program.statements[0].kind else {
        panic!("not an assignment");
    };
    let ExpressionKind::BinaryExpression { lhs, rhs, .. } = &rvalue.kind else {
        panic!("not a sum");
    };
    assert_eq!(
        rhs.kind,
        ExpressionKind::BitstringLiteral { value: 2, width: 2 }
    );
    let ExpressionKind::BinaryExpression { lhs, rhs, .. } = &lhs.kind else {
        panic!("not a sum");
    };
    assert_eq!(lhs.kind, ExpressionKind::IntegerLiteral { value: 5 });
    assert_eq!(rhs.kind, ExpressionKind::FloatLiteral { value: 105.0 });
}
