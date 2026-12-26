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

//! Writes a syntax tree as the text of an OpenQASM 3 program.
//!
//! A tree that [`parse`](crate::parse) gave is written as a program that parses to the same
//! tree, positions aside. A tree has no comments, so none are written.

mod expressions;
mod statements;
mod types;

use std::fmt;

use crate::ast::{Expression, Program, Statement};

const INDENT: &str = "    ";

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

/// The text written so far, and how many blocks the line being written is inside.
struct Printer {
    text: String,
    depth: usize,
}

impl Printer {
    /// A printer that has written nothing yet.
    fn new() -> Self {
        Self {
            text: String::new(),
            depth: 0,
        }
    }

    /// The version, if the program says one, and its statements.
    fn write_program(&mut self, program: &Program) {
        if let Some(version) = &program.version {
            self.write(&format!("OPENQASM {version};\n"));
        }
        self.write_statements(&program.statements);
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
        self.write_statements(statements);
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
