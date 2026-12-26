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
use rfqontrol::{Detail, Error};

use crate::enums::{ErrorKind, to_member};

create_exception!(
    rfqontrol,
    RfqontrolError,
    PyException,
    "Raised by every failing call. `kind` is an `ErrorKind`. `line` and `column` are \
     where in the text of a program the failure is, from 1, or None. `reason` is the message \
     without the kind and the place, and `detail` what a program is refused for in parts, one \
     of `rfqontrol.errors`, or None."
);

pub(crate) fn to_py_err(error: &Error) -> PyErr {
    let place = error
        .position
        .map(|position| (position.line, position.column));
    let exception = get_py_err(error.kind.into(), &error.to_string(), place);
    set_reason_and_detail(&exception, error);
    exception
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
        // The message without its kind, which it starts with.
        let mut reason = message;
        if let Some((_, after_kind)) = message.split_once(": ") {
            reason = after_kind;
        }
        let _ = value.setattr("reason", reason);
        let _ = value.setattr("detail", py.None());
        let _ = value.setattr("line", place.map(|(line, _)| line));
        let _ = value.setattr("column", place.map(|(_, column)| column));
    });
    error
}

/// Gives the exception the error's own reason and detail, in place of what `get_py_err` set.
fn set_reason_and_detail(exception: &PyErr, error: &Error) {
    Python::attach(|py| {
        // As with the kind and the place, an exception without these is still the right one:
        // `let _` drops a failure to set them.
        let value = exception.value(py);
        let _ = value.setattr("reason", &error.message);
        let detail = match error.detail.as_deref() {
            Some(detail) => get_detail(py, detail).ok(),
            None => None,
        };
        let _ = value.setattr("detail", detail);
    });
}

/// The detail as the class of `rfqontrol.errors` that it is.
fn get_detail<'py>(py: Python<'py>, detail: &Detail) -> PyResult<Bound<'py, PyAny>> {
    let text =
        serde_json::to_string(detail).map_err(|error| PyException::new_err(error.to_string()))?;
    let read = py.import("rfqontrol.errors")?.getattr("_read")?;
    read.call1((text,))
}
