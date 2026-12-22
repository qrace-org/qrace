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
use rfqontrol::Error;

use crate::enums::{ErrorKind, to_member};

create_exception!(
    rfqontrol,
    RfqontrolError,
    PyException,
    "Raised by every failing call. `kind` is an `ErrorKind`. `line` and `column` are \
     where in the text of a program the failure is, from 1, or None."
);

pub(crate) fn to_py_err(error: &Error) -> PyErr {
    let place = error
        .position
        .map(|position| (position.line, position.column));
    get_py_err(error.kind.into(), &error.to_string(), place)
}

pub(crate) fn get_invalid_input_err(message: &str) -> PyErr {
    get_py_err(
        ErrorKind::InvalidInput,
        &format!("invalid input: {message}"),
        None,
    )
}

/// An error of the kind 'invalid_input' of an error of the twin.
pub(crate) fn get_twin_err(error: rfqontrol_twin::Error) -> PyErr {
    get_invalid_input_err(&error.to_string())
}

fn get_py_err(kind: ErrorKind, message: &str, place: Option<(u32, u32)>) -> PyErr {
    let error = RfqontrolError::new_err(message.to_owned());
    Python::attach(|py| {
        // An exception without its kind or its place is still the right exception.
        let value = error.value(py);
        if let Ok(kind) = to_member(py, kind) {
            let _ = value.setattr("kind", kind);
        }
        let _ = value.setattr("line", place.map(|(line, _)| line));
        let _ = value.setattr("column", place.map(|(_, column)| column));
    });
    error
}
