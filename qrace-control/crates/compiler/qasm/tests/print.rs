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

//! A tree written as text is a program that parses to the same tree.

mod utils;

use qrace_control_qasm::{format, parse};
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
fn a_program_is_formatted_as_its_tree_is_written_with_every_comment() {
    let mut comment_count = 0;
    for case in get_cases(|_| true) {
        let Ok(tree) = parse(&case.program) else {
            continue;
        };

        let formatted = format(&case.program).unwrap();

        assert_eq!(
            get_tree(&formatted),
            get_tree(&case.program),
            "{}",
            case.place
        );
        assert_eq!(format(&formatted).unwrap(), formatted, "{}", case.place);
        assert_eq!(parse(&formatted).unwrap().to_string(), tree.to_string());
        comment_count += case.program.matches("/*").count();
    }
    assert!(
        comment_count >= 5,
        "only {comment_count} comments were formatted"
    );
}

/// A comment in place of each blank between two words, and a program with all of them.
#[test]
fn a_comment_anywhere_is_kept_once() {
    let program = "OPENQASM 3.0 ; include 'stdgates.inc' ; qubit [ 2 ] q ; bit c ; \
        gate g ( a ) b { } @note this\n g ( 1 ) q [ 0 ] ; { } \
        if ( c ) { x q [ 0 ] ; } else { } if ( c ) x q [ 0 ] ; else { x q [ 1 ] ; } \
        switch ( 1 ) { case 1 { } case 2 , 3 { x q [ 0 ] ; } default { } } \
        for int i in { 1 , 2 } { } def f ( qubit p ) -> int { return 1 ; } \
        while ( c ) { break ; } box { } cal { port p ; } defcal x $0 { } end ;";
    let tree = get_tree(program);
    let blanks: Vec<usize> = program.match_indices(' ').map(|(index, _)| index).collect();
    let mut count = 0;
    for comment in ["/* here */", "// here\n", "\n\n// here\n\n\n"] {
        for blank in &blanks {
            let (before, after) = program.split_at(*blank);
            let commented = format!("{before} {comment}{after}");
            // `OPENQASM` and an annotation take no comment after them.
            let Ok(formatted) = format(&commented) else {
                continue;
            };
            if before.ends_with("@note") {
                continue;
            }
            count += 1;

            assert_eq!(
                formatted.matches("here").count(),
                1,
                "{commented}\n{formatted}"
            );
            assert_eq!(get_tree(&formatted), tree, "{commented}\n{formatted}");
            assert_eq!(format(&formatted).unwrap(), formatted, "{commented}");
        }
    }
    assert!(
        count >= 3 * (blanks.len() - 5),
        "only {count} programs were formatted"
    );
}

#[test]
fn comments_stay_where_they_are_and_blank_lines_become_one() {
    let program = "\
// A Bell pair.
OPENQASM 3.0;   // the version


qubit[2] q; /* two */ // of them
gate bell a, b { h a; cx a, b; } // both
if (true) { // always

  // The first.
    h q[0];

    /* The
       second. */
    rx(pi // half a turn
      / 2) q[1];
    // The end.
}
  else x q[0]; // never
// Nothing follows.
";

    let formatted = format(program).unwrap();

    let expected = "\
// A Bell pair.
OPENQASM 3.0; // the version

qubit[2] q; /* two */ // of them
gate bell a, b {
    h a;
    cx a, b;
} // both
if (true) {
    // always

    // The first.
    h q[0];

    /* The
       second. */
    rx(pi / 2) q[1]; // half a turn
    // The end.
} else {
    x q[0]; // never
}
// Nothing follows.
";
    assert_eq!(formatted, expected);
}

/// Each program is as it is formatted: what is beside or between blocks stays there.
#[test]
fn a_comment_stays_with_the_block_it_is_of() {
    let programs = [
        "\
if (a) {
    if (b) {
        x q;
    } // inner
    // after the inner if
}
",
        "\
switch (i) {
    // before one
    case 1 {
        x q;
    } // one

    // before two
    case 2 {
        // in two
    } // two
    default {
        y q;
    } // other
    // at the end
} // the switch
",
        "\
if (a) {
    x q;
} else {
    // otherwise
    y q;
}
",
        "\
x = q + 1; // one
/* two */
// three
",
    ];
    for program in programs {
        assert_eq!(format(program).unwrap(), program);
    }
}

#[test]
fn an_else_that_holds_only_a_comment_is_kept_with_it() {
    let kept = "\
if (a) {
    x q;
} else {
    // nothing to undo
}
y q;
";
    assert_eq!(format(kept).unwrap(), kept);

    let without_braces = "if (a) x q; else { /* nothing */ }";
    let expected = "if (a) {\n    x q;\n} else {\n    /* nothing */\n}\n";
    assert_eq!(format(without_braces).unwrap(), expected);

    let empty = "if (a) { x q; } else { } // after";
    assert_eq!(format(empty).unwrap(), "if (a) {\n    x q;\n} // after\n");
}

#[test]
fn an_else_with_a_comment_is_kept_after_an_if_whose_own_else_is_left_out() {
    let expected = "\
if (a) {
    if (b) {
        x q;
    }
} else {
    /* c */
}
";
    let cases = [
        "if (a) if (b) x q; else {} else { /* c */ }",
        "if (a) if (b) { x q; } else {} else { /* c */ }",
        "if (a) { if (b) x q; else {} } else { /* c */ }",
    ];
    for case in cases {
        let formatted = format(case).unwrap();
        assert_eq!(formatted, expected, "{case}");
        assert_eq!(format(&formatted).unwrap(), formatted, "{case}");
    }
}

#[test]
fn a_comment_between_the_parts_of_a_statement_finds_a_place_that_it_keeps() {
    let cases = [
        (
            "if (a) {\n  if (b) x q; // inner\n  // after\n}",
            "if (a) {\n    if (b) {\n        x q; // inner\n    }\n    // after\n}\n",
        ),
        (
            "for int i in {0, 1} x q; // each\n// after",
            "for int i in {0, 1} {\n    x q; // each\n}\n// after\n",
        ),
        (
            "if (a) { x q; }\n// otherwise\nelse { y q; }",
            "if (a) {\n    x q;\n} else {\n    // otherwise\n    y q;\n}\n",
        ),
        (
            "switch (i) // of what\n{\n case 1 { }\n}",
            "switch (i) {\n    // of what\n    case 1 {\n    }\n}\n",
        ),
        (
            "x =\n//a\n q /*b*/ + 1; //c",
            "x = q + 1; //a\n/*b*/\n//c\n",
        ),
        (
            "x = /* two\nlines */ q; // c",
            "x = q; /* two\nlines */\n// c\n",
        ),
        (
            "switch (i) { /* no case */ }",
            "switch (i) {\n    /* no case */\n}\n",
        ),
    ];
    for (program, expected) in cases {
        let formatted = format(program).unwrap();

        assert_eq!(formatted, expected, "{program}");
        assert_eq!(format(&formatted).unwrap(), formatted, "{program}");
    }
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
    let program = "cal {\n@qrace.clock q0.ro\nplay(f, w);\n}";

    let printed = parse(program).unwrap().to_string();

    assert_eq!(get_tree(&printed), get_tree(program), "{printed}");
}

#[test]
fn an_expression_is_written_alone() {
    let tree = parse("rx(pi / 2 + theta) q;").unwrap();
    let qrace_control_qasm::ast::StatementKind::QuantumGate { arguments, .. } =
        &tree.statements[0].kind
    else {
        panic!("not a gate");
    };

    assert_eq!(arguments[0].to_string(), "pi / 2 + theta");
}
