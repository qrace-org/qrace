// This code is part of rfqontrol-tuner.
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

use std::fmt;

use rfqontrol_tuner_fit as fit;

/// What went wrong, so a caller can act on it without reading the message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// An argument, a file's contents or a dataset's shape is not valid.
    InvalidInput,
    /// A file could not be read or written.
    Io,
    /// An analysis could not fit its data, or found values it does not trust: the element is not calibrated.
    AnalysisFailed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub kind: ErrorKind,
    pub message: String,
}

impl Error {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn invalid_input(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::InvalidInput, message)
    }

    pub fn analysis_failed(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::AnalysisFailed, message)
    }
}

impl From<fit::Error> for Error {
    fn from(error: fit::Error) -> Self {
        let kind = match error.kind {
            fit::ErrorKind::Io => ErrorKind::Io,
            fit::ErrorKind::NotConverged => ErrorKind::AnalysisFailed,
            _ => ErrorKind::InvalidInput,
        };
        Self::new(kind, error.message)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for Error {}
