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

//! The one error type every qrace-control crate returns.

use std::fmt;

mod detail;

pub use detail::{Detail, ValueFault};

/// What a function that can fail returns: its value, or an [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

/// What went wrong, and a message for a person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub kind: ErrorKind,
    /// What went wrong, without where: shown, the position comes before it.
    pub message: String,
    /// Where in the text of a program the error is, if it is in one.
    pub position: Option<Position>,
    /// What a program is refused for, in parts, for a caller that words it itself. Not all
    /// refusals have one.
    // A `Box` keeps the detail outside the struct, so that an error stays small to pass around.
    pub detail: Option<Box<Detail>>,
}

/// A place in a text. Lines and columns count from 1, as editors show them; a column is a
/// character, not a byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: u32,
    pub column: u32,
}

/// The broad cause of an [`Error`], for callers that react differently to each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// The instrument could not be reached, or the connection broke.
    Connection,
    /// The instrument did not answer in time.
    Timeout,
    /// The instrument answered with something its protocol does not allow.
    Protocol,
    /// The instrument reported an error of its own.
    Instrument,
    /// The instrument, or something asked of it, is not supported.
    Unsupported,
    /// The caller passed a value that cannot be used.
    InvalidInput,
    /// The caller stopped what was being done before it was done.
    Stopped,
}

impl Error {
    /// An error that is at no place in a program.
    // `impl Into<String>` takes a `&str` as well as a `String`.
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            position: None,
            detail: None,
        }
    }

    /// An error at a place in the text of a program.
    pub fn at(kind: ErrorKind, position: Position, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            position: Some(position),
            detail: None,
        }
    }

    /// The same error with what it is about in parts.
    #[must_use]
    pub fn with_detail(mut self, detail: Detail) -> Self {
        self.detail = Some(Box::new(detail));
        self
    }
}

// `Display` is Rust's `__str__`: it is what `to_string` and `{}` give.
impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: ", get_label(self.kind))?;
        if let Some(Position { line, column }) = self.position {
            write!(formatter, "line {line}, column {column}: ")?;
        }
        formatter.write_str(&self.message)
    }
}

// Lets an `Error` go wherever any error is taken, as subclassing `Exception` does.
impl std::error::Error for Error {}

/// The words an error's text starts with.
fn get_label(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::Connection => "connection error",
        ErrorKind::Timeout => "timeout",
        ErrorKind::Protocol => "protocol error",
        ErrorKind::Instrument => "instrument error",
        ErrorKind::Unsupported => "unsupported",
        ErrorKind::InvalidInput => "invalid input",
        ErrorKind::Stopped => "stopped",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_names_the_kind_before_the_message() {
        let error = Error::new(ErrorKind::Timeout, "no answer from 10.0.0.2:5025");

        assert_eq!(error.to_string(), "timeout: no answer from 10.0.0.2:5025");
        assert_eq!(error.position, None);
    }

    #[test]
    fn display_names_the_position_before_the_message() {
        let position = Position { line: 9, column: 1 };
        let error = Error::at(
            ErrorKind::InvalidInput,
            position,
            "there is no gate named 'hh'",
        );

        assert_eq!(
            error.to_string(),
            "invalid input: line 9, column 1: there is no gate named 'hh'"
        );
        assert_eq!(error.message, "there is no gate named 'hh'");
        assert_eq!(error.position, Some(position));
    }
}
