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

//! An OpenQASM 2 program in a file, with the files it includes.

use std::collections::VecDeque;
use std::path::Path;

use qrace_control::qasm::ast::{Program, Statement};
use qrace_control::{Error, ErrorKind, Position, Result};

use super::tokens::{TokenKind, find_open_comment, get_tokens};
use super::{OLD_LIBRARY, convert, unquote};
use crate::circuit::reading::{
    STANDARD_LIBRARY, get_included_file, place_in_included, read_beside,
};
use crate::circuit::sources::Sources;

/// The syntax tree of an OpenQASM 2 program, with the statements of each file it includes in place
/// of the `include`. `path` is the program's own file.
///
/// The files are converted as one text, each after the one before: a name that is written
/// otherwise in one file is then so in all.
pub(crate) fn parse_with_included(text: &str, path: &Path) -> Result<(Program, Sources)> {
    let mut whole = WholeText {
        text: text.to_owned(),
        last_file: 0,
        last_line: 1,
        sources: Sources::of_text(text),
    };
    whole.add_files_of(text, path, None, 0)?;
    let WholeText {
        text, mut sources, ..
    } = whole;

    let (converted, rewrites) = convert(&text).map_err(|error| sources.place(error))?;
    sources.set_rewrites(rewrites);
    let mut program =
        qrace_control::qasm::parse(&converted).map_err(|error| sources.place(error))?;
    let mut files = split_by_file(program.statements, &sources);
    let own = files.pop_front().unwrap_or_default();
    program.statements = put_in_place(own, &mut files);
    Ok((program, sources))
}

/// The text of a program and of the files it includes, one after another.
struct WholeText {
    text: String,
    /// Where the last of the files starts in the text, in bytes, and on which line.
    last_file: usize,
    last_line: u32,
    sources: Sources,
}

impl WholeText {
    /// Adds the files that the text of `includer` includes, each followed by those it includes
    /// itself. `outer_include` is where the program's own file includes `includer`, and None if it
    /// is that file.
    fn add_files_of(
        &mut self,
        text: &str,
        includer: &Path,
        outer_include: Option<Position>,
        depth: usize,
    ) -> Result<()> {
        for (filename, position) in list_included(text) {
            check_is_complete(&self.text[self.last_file..], self.last_line)
                .map_err(|error| self.sources.place(error))?;
            let include = outer_include.unwrap_or(position);
            let (path, included) = read_beside(filename, includer, depth)
                .map_err(|error| place_in_included(error, filename, include, &self.sources))?;
            self.last_line = self.sources.add_included(filename, &included, include);
            self.text.push('\n');
            self.last_file = self.text.len();
            self.text.push_str(&included);
            self.add_files_of(&included, &path, Some(include), depth + 1)?;
        }
        Ok(())
    }
}

/// Refuses a file that ends within a comment or a statement, which would go on in the next file.
/// `first_line` is the line it starts on in the whole text.
fn check_is_complete(file: &str, first_line: u32) -> Result<()> {
    if let Some(comment) = find_open_comment(file) {
        return Err(get_open_end(comment, first_line, "a comment is not closed"));
    }
    match get_tokens(file).last() {
        Some(last) if last.text != ";" && last.text != "}" => {
            let position = Position {
                line: last.line,
                column: last.column,
            };
            Err(get_open_end(
                position,
                first_line,
                "the last statement does not end",
            ))
        }
        _ => Ok(()),
    }
}

fn get_open_end(position: Position, first_line: u32, message: &str) -> Error {
    let line = position.line + first_line - 1;
    let position = Position { line, ..position };
    Error::at(ErrorKind::InvalidInput, position, message)
}

/// The files of its own that a program includes, and where.
fn list_included(text: &str) -> Vec<(&str, Position)> {
    let mut included = Vec::new();
    for pair in get_tokens(text).windows(2) {
        let [keyword, file] = [pair[0], pair[1]];
        let filename = unquote(file.text);
        let is_library = [OLD_LIBRARY, STANDARD_LIBRARY].contains(&filename);
        if keyword.text == "include" && file.kind == TokenKind::Text && !is_library {
            let position = Position {
                line: keyword.line,
                column: keyword.column,
            };
            included.push((filename, position));
        }
    }
    included
}

/// The statements of each file: the program's own first, and the others in the order they were
/// added.
fn split_by_file(statements: Vec<Statement>, sources: &Sources) -> VecDeque<Vec<Statement>> {
    let mut files = VecDeque::from(vec![Vec::new(); 1 + sources.count_included()]);
    for statement in statements {
        let file = match sources.find_included(statement.span.start_line) {
            Some(place) => 1 + place,
            None => 0,
        };
        files[file].push(statement);
    }
    files
}

/// Statements with those of the file next in line in place of each `include`.
fn put_in_place(
    statements: Vec<Statement>,
    files: &mut VecDeque<Vec<Statement>>,
) -> Vec<Statement> {
    let mut with_included = Vec::with_capacity(statements.len());
    for statement in statements {
        if get_included_file(&statement).is_none() {
            with_included.push(statement);
            continue;
        }
        let included = files.pop_front().unwrap_or_default();
        with_included.extend(put_in_place(included, files));
    }
    with_included
}
