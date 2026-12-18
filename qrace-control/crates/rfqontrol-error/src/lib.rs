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

//! The one error type every rfqontrol crate returns.

use std::fmt;

pub type Result<T> = std::result::Result<T, Error>;

/// What went wrong, and a message for a person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub kind: ErrorKind,
    pub message: String,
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
}

impl Error {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", get_label(self.kind), self.message)
    }
}

impl std::error::Error for Error {}

fn get_label(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::Connection => "connection error",
        ErrorKind::Timeout => "timeout",
        ErrorKind::Protocol => "protocol error",
        ErrorKind::Instrument => "instrument error",
        ErrorKind::Unsupported => "unsupported",
        ErrorKind::InvalidInput => "invalid input",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_names_the_kind_before_the_message() {
        let error = Error::new(ErrorKind::Timeout, "no answer from 10.0.0.2:5025");

        assert_eq!(error.to_string(), "timeout: no answer from 10.0.0.2:5025");
    }
}
