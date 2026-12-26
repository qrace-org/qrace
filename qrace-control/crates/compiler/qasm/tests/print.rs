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

//! A tree written as text is a program that parses to the same tree.

mod utils;

use rfqontrol_qasm::parse;
use serde_json::Value;

use utils::get_cases;

/// The tree of a program as JSON, without where its nodes are.
fn get_tree(program: &str) -> Value {
    let mut tree = serde_json::to_value(parse(program).unwrap()).unwrap();
    remove_spans(&mut tree);
    tree
}

fn remove_spans(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            fields.remove("span");
            for field in fields.values_mut() {
                remove_spans(field);
            }
        }
        Value::Array(items) => {
            for item in items {
                remove_spans(item);
            }
        }
        _ => {}
    }
}

/// The one statement of a program, written back.
fn get_printed_statement(program: &str) -> String {
    let tree = parse(program).unwrap();
    assert_eq!(tree.statements.len(), 1, "{program}");
    tree.statements[0].to_string()
}

#[test]
fn every_program_of_the_fixtures_is_written_as_one_that_parses_to_the_same_tree() {
    let mut count = 0;
    for case in get_cases(|_| true) {
        let Ok(tree) = parse(&case.program) else {
            continue;
        };
        count += 1;

        let printed = tree.to_string();

        let reparsed = match parse(&printed) {
            Ok(_) => get_tree(&printed),
            Err(error) => panic!("{}: {error}\n{printed}", case.place),
        };
        assert_eq!(
            reparsed,
            get_tree(&case.program),
            "{}\n{printed}",
            case.place
        );
        assert_eq!(
            parse(&printed).unwrap().to_string(),
            printed,
            "{}",
            case.place
        );
    }
    assert!(count >= 75, "only {count} programs were written");
}

#[test]
fn a_program_is_written_a_statement_a_line_with_blocks_indented() {
    let program = "OPENQASM 3.0;include 'stdgates.inc';qubit[2] q;bit[2] c;\
        gate bell a,b{h a;cx a,b;}bell q[0],q[1];\
        for int i in [0:1]{if(i==0){c[i]=measure q[i];}else{measure q[i]->c[i];}}";

    let printed = parse(program).unwrap().to_string();

    let expected = "\
OPENQASM 3.0;
include \"stdgates.inc\";
qubit[2] q;
bit[2] c;
gate bell a, b {
    h a;
    cx a, b;
}
bell q[0], q[1];
for int i in [0:1] {
    if (i == 0) {
        c[i] = measure q[i];
    } else {
        c[i] = measure q[i];
    }
}
";
    assert_eq!(printed, expected);
}

#[test]
fn parentheses_are_written_only_where_the_tree_needs_them() {
    let cases = [
        ("(a - b) - c;", "a - b - c;"),
        ("a - (b - c);", "a - (b - c);"),
        ("(a ** b) ** c;", "(a ** b) ** c;"),
        ("a ** (b ** c);", "a ** b ** c;"),
        ("(a + b) * c;", "(a + b) * c;"),
        ("a + (b * c);", "a + b * c;"),
        ("-(a ** b);", "-a ** b;"),
        ("(-a) ** b;", "(-a) ** b;"),
        ("a ** (-b);", "a ** -b;"),
        ("-(a * b);", "-(a * b);"),
        ("(-a) * b;", "-a * b;"),
        ("a - (-b);", "a - -b;"),
        ("!(a && b) || c;", "!(a && b) || c;"),
        ("(a + b)[0];", "(a + b)[0];"),
        ("(a[0])[1:2];", "a[0][1:2];"),
        ("((a));", "a;"),
    ];
    for (program, expected) in cases {
        assert_eq!(get_printed_statement(program), expected, "{program}");
        assert_eq!(get_tree(expected), get_tree(program), "{program}");
    }
}

#[test]
fn literals_are_written_so_that_they_read_back_as_the_same_values() {
    let cases = [
        ("float a = 1e-7;", "float a = 1e-7;"),
        ("float a = 5.;", "float a = 5.0;"),
        ("float a = 0.1;", "float a = 0.1;"),
        ("int a = 0x1F;", "int a = 31;"),
        ("bit[4] a = \"0110\";", "bit[4] a = \"0110\";"),
        ("complex a = 2im;", "complex a = 2.0im;"),
        ("duration a = 100ns;", "duration a = 100ns;"),
        ("duration a = 0.5 µs;", "duration a = 0.5us;"),
        ("duration a = 4dt;", "duration a = 4dt;"),
        ("bool a = true;", "bool a = true;"),
    ];
    for (program, expected) in cases {
        assert_eq!(get_printed_statement(program), expected, "{program}");
        assert_eq!(get_tree(expected), get_tree(program), "{program}");
    }
}

#[test]
fn an_annotation_is_written_on_the_line_before_its_statement() {
    let program = "qubit q;\n@noise bit_flip 0.1\nx q;";

    let tree = parse(program).unwrap();

    assert_eq!(tree.statements[1].to_string(), "@noise bit_flip 0.1\nx q;");
}

/// In a calibration the keyword of an annotation ends at its first dot.
#[test]
fn an_annotation_in_a_calibration_reads_back_with_its_keyword_and_command() {
    let program = "cal {\n@rfqontrol.clock q0.ro\nplay(f, w);\n}";

    let printed = parse(program).unwrap().to_string();

    assert_eq!(get_tree(&printed), get_tree(program), "{printed}");
}

#[test]
fn an_expression_is_written_alone() {
    let tree = parse("rx(pi / 2 + theta) q;").unwrap();
    let rfqontrol_qasm::ast::StatementKind::QuantumGate { arguments, .. } =
        &tree.statements[0].kind
    else {
        panic!("not a gate");
    };

    assert_eq!(arguments[0].to_string(), "pi / 2 + theta");
}
