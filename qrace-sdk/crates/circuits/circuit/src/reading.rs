// This code is part of alqontrol.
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

//! Programs read from text and from files, with the files they include.

use std::path::Path;

use rfqontrol_error::{Error, ErrorKind, Position, Result};
use rfqontrol_qasm::ast::{Program, Statement, StatementKind};

use crate::qasm2::{convert_qasm2, declares_version_2};

/// The gates of this file are built in, so it is not looked for.
const STANDARD_LIBRARY: &str = "stdgates.inc";
/// How deep a file may include files that include files. One that includes itself stops here.
const MAX_INCLUDE_DEPTH: usize = 16;

/// The syntax tree of a program in OpenQASM 3, or in OpenQASM 2, which is converted first.
pub fn parse_qasm(text: &str) -> Result<Program> {
    if declares_version_2(text) {
        return rfqontrol_qasm::parse(&convert_qasm2(text)?);
    }
    rfqontrol_qasm::parse(text)
}

/// The program of a file, with the statements of each file it includes in place of the
/// `include`. An included file is looked for beside the file that includes it.
pub(crate) fn read_program(path: &Path) -> Result<Program> {
    let mut program = parse_file(path)?;
    program.statements = include_files(program.statements, path, 0)?;
    Ok(program)
}

fn include_files(
    statements: Vec<Statement>,
    includer: &Path,
    depth: usize,
) -> Result<Vec<Statement>> {
    let mut with_included = Vec::with_capacity(statements.len());
    for statement in statements {
        let Some(filename) = get_included_file(&statement) else {
            with_included.push(statement);
            continue;
        };
        let included = read_included(filename, includer, depth);
        let included = included.map_err(|error| place_at_include(error, &statement, filename))?;
        with_included.extend(included);
    }
    Ok(with_included)
}

/// The name of the file a statement includes, if it includes one that is to be read.
fn get_included_file(statement: &Statement) -> Option<&str> {
    match &statement.kind {
        StatementKind::Include { filename } if filename != STANDARD_LIBRARY => Some(filename),
        _ => None,
    }
}

fn read_included(filename: &str, includer: &Path, depth: usize) -> Result<Vec<Statement>> {
    if depth == MAX_INCLUDE_DEPTH {
        let message = format!(
            "files include files more than {MAX_INCLUDE_DEPTH} deep: one of them may include itself"
        );
        return Err(Error::new(ErrorKind::InvalidInput, message));
    }
    // `with_file_name` is the path of a file of this name in the same folder.
    let path = includer.with_file_name(filename);
    let program = parse_file(&path)?;
    include_files(program.statements, &path, depth + 1)
}

fn parse_file(path: &Path) -> Result<Program> {
    match std::fs::read_to_string(path) {
        Ok(text) => parse_qasm(&text),
        Err(error) => {
            let message = format!("the file {} cannot be read: {error}", path.display());
            Err(Error::new(ErrorKind::InvalidInput, message))
        }
    }
}

/// An error from an included file, as one at the `include` that names the file: the message
/// says where in the included file it is.
fn place_at_include(error: Error, include: &Statement, filename: &str) -> Error {
    let place = match error.position {
        Some(position) => format!(", line {}, column {}", position.line, position.column),
        None => String::new(),
    };
    let message = format!("in \"{filename}\"{place}: {}", error.message);
    // A span counts columns from 0, and a position from 1.
    let position = Position {
        line: include.span.start_line,
        column: include.span.start_column + 1,
    };
    Error::at(error.kind, position, message)
}
