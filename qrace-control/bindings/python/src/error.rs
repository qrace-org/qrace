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

//! The one exception the wrapper raises.

use pyo3::create_exception;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use rfqontrol::{Error, ErrorKind};

const KIND_ATTRIBUTE: &str = "kind";
const LINE_ATTRIBUTE: &str = "line";
const COLUMN_ATTRIBUTE: &str = "column";

create_exception!(
    rfqontrol,
    RfqontrolError,
    PyException,
    "Raised by every failing call. `kind` is one of 'connection', 'timeout', 'protocol', \
     'instrument', 'unsupported', 'invalid_input', 'stopped' and 'internal'. `line` and `column` are \
     where in the text of a program the failure is, from 1, or None."
);

pub(crate) fn to_py_err(error: &Error) -> PyErr {
    let place = error
        .position
        .map(|position| (position.line, position.column));
    get_py_err(get_kind_name(error.kind), &error.to_string(), place)
}

pub(crate) fn get_invalid_input_err(message: &str) -> PyErr {
    get_py_err(
        get_kind_name(ErrorKind::InvalidInput),
        &format!("invalid input: {message}"),
        None,
    )
}

fn get_py_err(kind: &str, message: &str, place: Option<(u32, u32)>) -> PyErr {
    let error = RfqontrolError::new_err(message.to_owned());
    Python::attach(|py| {
        // An exception without its kind or its place is still the right exception.
        let value = error.value(py);
        let _ = value.setattr(KIND_ATTRIBUTE, kind);
        let _ = value.setattr(LINE_ATTRIBUTE, place.map(|(line, _)| line));
        let _ = value.setattr(COLUMN_ATTRIBUTE, place.map(|(_, column)| column));
    });
    error
}

fn get_kind_name(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::Connection => "connection",
        ErrorKind::Timeout => "timeout",
        ErrorKind::Protocol => "protocol",
        ErrorKind::Instrument => "instrument",
        ErrorKind::Unsupported => "unsupported",
        ErrorKind::InvalidInput => "invalid_input",
        ErrorKind::Stopped => "stopped",
        _ => "internal",
    }
}
