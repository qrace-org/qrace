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

//! Where the text of a program came from, to say where a mistake in it is.

use qrace_control_error::{Error, Position};

/// What is remembered of how a program was read: the files it included, and what converting
/// it from OpenQASM 2 wrote otherwise.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Sources {
    /// How many lines the program's own text has. An included file is given lines after them.
    line_count: u32,
    included: Vec<IncludedFile>,
    rewrites: Vec<Rewrite>,
}

/// A file a program included. It is read as if its text were on lines of its own after the
/// program's, so that the line of a mistake says which file the mistake is in.
#[derive(Debug, Clone, PartialEq)]
struct IncludedFile {
    filename: String,
    first_line: u32,
    line_count: u32,
    /// Where the program's own file includes it, or includes the file that does.
    include: Position,
}

/// A word that converting from OpenQASM 2 wrote otherwise, which moved what follows it on its
/// line. The column is that of the word before, counted from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Rewrite {
    pub(crate) line: u32,
    pub(crate) column: u32,
    pub(crate) old_width: u32,
    pub(crate) new_width: u32,
}

impl Sources {
    pub(crate) fn of_text(text: &str) -> Self {
        Self {
            line_count: count_lines(text),
            ..Self::default()
        }
    }

    pub(crate) fn of_converted(text: &str, rewrites: Vec<Rewrite>) -> Self {
        Self {
            rewrites,
            ..Self::of_text(text)
        }
    }

    /// Notes what converting wrote otherwise, in the program and in the files it includes.
    pub(crate) fn set_rewrites(&mut self, rewrites: Vec<Rewrite>) {
        self.rewrites = rewrites;
    }

    pub(crate) fn count_included(&self) -> usize {
        self.included.len()
    }

    /// Notes a file the program includes, and gives the line its text is read as starting on.
    pub(crate) fn add_included(&mut self, filename: &str, text: &str, include: Position) -> u32 {
        let first_line = match self.included.last() {
            Some(last) => last.first_line + last.line_count,
            None => self.line_count + 1,
        };
        self.included.push(IncludedFile {
            filename: filename.to_owned(),
            first_line,
            line_count: count_lines(text),
            include,
        });
        first_line
    }

    /// A mistake placed where it is in what was read: at its column before the program was
    /// converted, or at the `include` of the file it is in, with the file and the place in it
    /// in the message. A mistake is placed once: placed again, it would move again.
    pub(crate) fn place(&self, error: Error) -> Error {
        let Some(position) = error.position else {
            return error;
        };
        let column = self.get_column_before_rewrites(position);
        let Some(place) = self.find_included(position.line) else {
            let position = Position { column, ..position };
            return Error::at(error.kind, position, error.message);
        };
        let file = &self.included[place];
        let line = position.line - file.first_line + 1;
        let message = format!(
            "in \"{}\", line {line}, column {column}: {}",
            file.filename, error.message
        );
        Error::at(error.kind, file.include, message)
    }

    /// Which of the included files, in the order they were noted, has a line. None for a line of the
    /// program's own.
    pub(crate) fn find_included(&self, line: u32) -> Option<usize> {
        self.included
            .iter()
            .position(|file| file.first_line <= line && line < file.first_line + file.line_count)
    }

    /// The column a place had before the words of its line were rewritten. A place inside a
    /// rewritten word is that of the word.
    fn get_column_before_rewrites(&self, position: Position) -> u32 {
        let column = i64::from(position.column);
        // How far right of where it was the text is by now, going along the line. A word that
        // was rewritten shorter moves the text left, so this may be below zero.
        let mut shift: i64 = 0;
        for rewrite in &self.rewrites {
            if rewrite.line != position.line {
                continue;
            }
            let start = i64::from(rewrite.column) + shift;
            if column < start {
                break;
            }
            if column < start + i64::from(rewrite.new_width) {
                return rewrite.column;
            }
            shift += i64::from(rewrite.new_width) - i64::from(rewrite.old_width);
        }
        u32::try_from(column - shift).unwrap_or(position.column)
    }
}

/// How many lines a text has. The empty one after a last line break counts, as a mistake at
/// the end of the text is found there.
fn count_lines(text: &str) -> u32 {
    let line_count = text.split('\n').count();
    u32::try_from(line_count).unwrap_or(u32::MAX)
}
