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

//! A hand-written OpenQASM 3 parser.
//!
//! [`parse`] turns the text of a program into a [syntax tree](ast) of the same shape as the one
//! `openqasm3`, the Python reference parser, gives for it. A tree is written back as text with
//! `to_string`, as are a statement and an expression. [`format`] writes a program anew with its
//! comments, which a tree has none of. [`parse_partly`] is for a text that is still being written.

pub mod ast;
mod lexer;
mod operators;
mod parser;
mod printer;

pub use ast::Program;
pub use lexer::get_highest_hardware_qubit;
pub use parser::{Unparsed, parse, parse_partly};
pub use printer::format;
