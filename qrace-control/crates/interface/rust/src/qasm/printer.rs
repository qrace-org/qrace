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

//! Writes a syntax tree as the text of an OpenQASM 3 program.
//!
//! A tree that [`parse`](crate::qasm::parse) gave is written as a program that parses to the same
//! tree, positions aside. A tree has no comments: [`format`] takes them from the text the tree
//! was parsed from.

mod expressions;
mod layout;
mod statements;
mod types;

use std::fmt;

use crate::error::Result;
use layout::Layout;

use crate::qasm::ast::{ClassicalType, Expression, Program, Statement};
use crate::qasm::parser::parse;

const INDENT: &str = "    ";

/// Writes a program as `to_string` writes its tree, and keeps its comments, and a blank line
/// where it has any between two statements.
///
/// A comment within a statement goes to the end of its line. Errors are those of [`parse`].
///
/// ```
/// let program = "h   q; // a coin\n\n\ncx q,r;";
///
/// assert_eq!(qrace_control::qasm::format(program)?, "h q; // a coin\n\ncx q, r;\n");
/// # Ok::<(), qrace_control::Error>(())
/// ```
pub fn format(text: &str) -> Result<String> {
    let program = parse(text)?;
    let mut printer = Printer::new();
    printer.layout = Layout::read(text)?;
    printer.write_program(&program);
    Ok(printer.text)
}

/// The program as text: a statement a line, the statements of a block one level deeper.
// `Display` is Rust's `__str__`: implementing it gives a type its `to_string`.
impl fmt::Display for Program {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut printer = Printer::new();
        printer.write_program(self);
        formatter.write_str(&printer.text)
    }
}

/// The statement as text, its annotations on the lines before it.
impl fmt::Display for Statement {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut printer = Printer::new();
        printer.write_statement(self);
        formatter.write_str(printer.text.trim_end())
    }
}

impl fmt::Display for Expression {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut printer = Printer::new();
        printer.write_expression(self);
        formatter.write_str(&printer.text)
    }
}

impl fmt::Display for ClassicalType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut printer = Printer::new();
        printer.write_type(self);
        formatter.write_str(&printer.text)
    }
}

/// The text written so far, and how many blocks the line being written is inside.
struct Printer {
    text: String,
    depth: usize,
    /// What the text of the program has and its tree does not. Empty if there is only a tree.
    layout: Layout,
}

impl Printer {
    /// A printer that has written nothing yet.
    fn new() -> Self {
        Self {
            text: String::new(),
            depth: 0,
            layout: Layout::default(),
        }
    }

    /// The version, if the program says one, and its statements.
    fn write_program(&mut self, program: &Program) {
        if let Some(version) = &program.version {
            let place = self.layout.get_version_place();
            self.start_line(place);
            self.write(&format!("OPENQASM {version};"));
            self.end_line(place);
        }
        self.write_statements(&program.statements);
        self.write_last_comments();
    }

    /// The statements, each on a line of its own.
    fn write_statements(&mut self, statements: &[Statement]) {
        for statement in statements {
            self.write_statement(statement);
        }
    }

    /// `{`, the statements a line each and one level deeper, and `}`.
    fn write_block(&mut self, statements: &[Statement]) {
        self.write("{\n");
        self.depth += 1;
        let braces = self.layout.find_braces(statements);
        self.open_brace(braces.map(|braces| braces.start));
        self.write_statements(statements);
        self.close_brace(braces.map(|braces| braces.end));
        self.depth -= 1;
        self.write_indent();
        self.write("}");
    }

    /// The spaces a line starts with at the current depth.
    fn write_indent(&mut self) {
        for _ in 0..self.depth {
            self.text.push_str(INDENT);
        }
    }

    fn write(&mut self, text: &str) {
        self.text.push_str(text);
    }
}
