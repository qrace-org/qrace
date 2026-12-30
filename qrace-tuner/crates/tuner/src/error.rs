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

//! The tuner's one error type, and the conversions into it.

use std::fmt;
use std::io;
use std::path::Path;

use qrace_tuner_fit::{self as fit, dataset};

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
    /// An instrument could not be reached, or the connection broke.
    Connection,
    /// An instrument did not answer in time, or a program did not end in time.
    Timeout,
    /// An instrument answered in a way its protocol does not allow.
    Protocol,
    /// An instrument reported an error.
    Instrument,
    /// qrace-control does not support what was asked.
    Unsupported,
    /// The run was stopped.
    Stopped,
}

/// What every fallible function of the tuner returns: what went wrong, and a message that says where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub kind: ErrorKind,
    pub message: String,
}

impl Error {
    /// An error of `kind` with `message`.
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    /// The error for something given that is not valid, saying `message`: [`ErrorKind::InvalidInput`].
    pub fn invalid_input(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::InvalidInput, message)
    }

    /// The error for data an analysis cannot fit or does not trust, saying `message`:
    /// [`ErrorKind::AnalysisFailed`].
    pub fn analysis_failed(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::AnalysisFailed, message)
    }

    /// An error of kind [`ErrorKind::Io`] that names the file or folder at `path`.
    pub(crate) fn from_io(path: &Path, error: io::Error) -> Self {
        Self::new(ErrorKind::Io, format!("{}: {error}", path.display()))
    }
}

impl From<fit::Error> for Error {
    /// The fitting layer's error as the tuner's, a fit that did not converge being a failed analysis.
    fn from(error: fit::Error) -> Self {
        let kind = match error.kind {
            fit::ErrorKind::NotConverged => ErrorKind::AnalysisFailed,
            _ => ErrorKind::InvalidInput,
        };
        Self::new(kind, error.message)
    }
}

impl From<dataset::Error> for Error {
    /// A dataset's error as the tuner's, keeping its kind.
    fn from(error: dataset::Error) -> Self {
        let kind = match error.kind {
            dataset::ErrorKind::Io => ErrorKind::Io,
            _ => ErrorKind::InvalidInput,
        };
        Self::new(kind, error.message)
    }
}

impl From<qrace_control::Error> for Error {
    /// qrace-control's error as the tuner's, keeping its kind.
    fn from(error: qrace_control::Error) -> Self {
        let kind = match error.kind {
            qrace_control::ErrorKind::Connection => ErrorKind::Connection,
            qrace_control::ErrorKind::Timeout => ErrorKind::Timeout,
            qrace_control::ErrorKind::Protocol => ErrorKind::Protocol,
            qrace_control::ErrorKind::Instrument => ErrorKind::Instrument,
            qrace_control::ErrorKind::Unsupported => ErrorKind::Unsupported,
            qrace_control::ErrorKind::Stopped => ErrorKind::Stopped,
            _ => ErrorKind::InvalidInput,
        };
        Self::new(kind, error.to_string())
    }
}

impl fmt::Display for Error {
    /// Writes the message alone.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for Error {}
