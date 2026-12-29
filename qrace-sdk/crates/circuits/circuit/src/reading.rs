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

//! Programs read from text and from files, with the files they include.

use std::path::{Path, PathBuf};

use qrace_control_error::{Error, ErrorKind, Position, Result};
use qrace_control_qasm::ast::{Program, Statement, StatementKind};

use crate::qasm2::{convert, is_of_version_2, parse_with_included};
use crate::sources::Sources;

/// The gates of this file are built in, so it is not looked for.
pub(crate) const STANDARD_LIBRARY: &str = "stdgates.inc";
/// How deep a file may include files that include files. One that includes itself stops here.
const MAX_INCLUDE_DEPTH: usize = 16;

/// The syntax tree of a program in OpenQASM 3, or in OpenQASM 2, which is converted first.
pub fn parse_qasm(text: &str) -> Result<Program> {
    let (program, _sources) = parse_with_sources(text)?;
    Ok(program)
}

/// A program written the one way the library writes OpenQASM 3, with its comments. One in
/// OpenQASM 2 is written as OpenQASM 3.
pub fn format_qasm(text: &str) -> Result<String> {
    // Let all things be done decently and in order. (1 Corinthians 14:40)
    if !is_of_version_2(text) {
        return qrace_control_qasm::format(text);
    }
    // A mistake is found, and placed where the text has it, before the text is converted.
    parse_with_sources(text)?;
    let (converted, _rewrites) = convert(text)?;
    qrace_control_qasm::format(&converted)
}

/// The syntax tree of a program, and what is needed to place a mistake found in it later.
pub(crate) fn parse_with_sources(text: &str) -> Result<(Program, Sources)> {
    if !is_of_version_2(text) {
        return Ok((qrace_control_qasm::parse(text)?, Sources::of_text(text)));
    }
    let (converted, rewrites) = convert(text)?;
    let sources = Sources::of_converted(text, rewrites);
    let program = qrace_control_qasm::parse(&converted).map_err(|error| sources.place(error))?;
    check_includes_no_file(&program).map_err(|error| sources.place(error))?;
    Ok((program, sources))
}

/// The program of a file, with the statements of each file it includes in place of the
/// `include`. An included file is looked for beside the file that includes it.
pub(crate) fn read_program(path: &Path) -> Result<(Program, Sources)> {
    let text = read_text(path)?;
    if is_of_version_2(&text) {
        return parse_with_included(&text, path);
    }
    let (mut program, mut sources) = parse_with_sources(&text)?;
    program.statements = include_files(program.statements, path, None, 0, &mut sources)?;
    Ok((program, sources))
}

/// Refuses an OpenQASM 2 program that includes a file, if it is a text: there is nowhere to look for
/// the file. Its `qelib1.inc` is `stdgates.inc` by now.
fn check_includes_no_file(program: &Program) -> Result<()> {
    for statement in &program.statements {
        if let Some(filename) = get_included_file(statement) {
            let message = format!(
                "\"{filename}\" is included only by a program that is read from a file itself"
            );
            let position = get_position(statement);
            return Err(Error::at(ErrorKind::Unsupported, position, message));
        }
    }
    Ok(())
}

/// The name of the file a statement includes, if it includes one that is to be read.
pub(crate) fn get_included_file(statement: &Statement) -> Option<&str> {
    match &statement.kind {
        StatementKind::Include { filename } if filename != STANDARD_LIBRARY => Some(filename),
        _ => None,
    }
}

/// Statements with those of each included file in place of its `include`.
///
/// `outer_include` is where the program's own file includes the file these statements are
/// of. None for the statements of the program's own file.
fn include_files(
    statements: Vec<Statement>,
    includer: &Path,
    outer_include: Option<Position>,
    depth: usize,
    sources: &mut Sources,
) -> Result<Vec<Statement>> {
    let mut with_included = Vec::with_capacity(statements.len());
    for statement in statements {
        let Some(filename) = get_included_file(&statement) else {
            with_included.push(statement);
            continue;
        };
        let include = outer_include.unwrap_or(get_position(&statement));
        match read_included(filename, includer, include, depth, sources) {
            Ok(included) => with_included.extend(included),
            Err(error) => return Err(place_in_included(error, filename, include, sources)),
        }
    }
    Ok(with_included)
}

fn read_included(
    filename: &str,
    includer: &Path,
    include: Position,
    depth: usize,
    sources: &mut Sources,
) -> Result<Vec<Statement>> {
    let (path, text) = read_beside(filename, includer, depth)?;
    let first_line = sources.add_included(filename, &text, include);
    let program = qrace_control_qasm::parse(&start_on_line(&text, first_line))?;
    include_files(program.statements, &path, Some(include), depth + 1, sources)
}

/// The path and the text of a file beside the one that includes it. `depth` is how many files
/// include one another down to that one.
pub(crate) fn read_beside(
    filename: &str,
    includer: &Path,
    depth: usize,
) -> Result<(PathBuf, String)> {
    if depth == MAX_INCLUDE_DEPTH {
        let message = format!(
            "files include files more than {MAX_INCLUDE_DEPTH} deep: one of them may include itself"
        );
        return Err(Error::new(ErrorKind::InvalidInput, message));
    }
    // `with_file_name` is the path of a file of this name in the same folder.
    let path = includer.with_file_name(filename);
    let text = read_text(&path)?;
    Ok((path, text))
}

fn read_text(path: &Path) -> Result<String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) => {
            let message = format!("the file {} cannot be read: {error}", path.display());
            Err(Error::new(ErrorKind::InvalidInput, message))
        }
    }
}

/// A text after empty lines, so that its first line is read as the line of that number.
fn start_on_line(text: &str, first_line: u32) -> String {
    let empty_lines = "\n".repeat(first_line as usize - 1);
    empty_lines + text
}

/// An error of reading an included file, as one at the `include` of the program's own file.
/// One with a place is in the text of a file; one without is of the file as a whole, and of
/// no file further in if it has been placed already.
pub(crate) fn place_in_included(
    error: Error,
    filename: &str,
    include: Position,
    sources: &Sources,
) -> Error {
    if error.position.is_some() {
        return sources.place(error);
    }
    let message = format!("in \"{filename}\": {}", error.message);
    Error::at(error.kind, include, message)
}

/// Where a statement starts. A span counts columns from 0, and a position from 1.
fn get_position(statement: &Statement) -> Position {
    Position {
        line: statement.span.start_line,
        column: statement.span.start_column + 1,
    }
}
