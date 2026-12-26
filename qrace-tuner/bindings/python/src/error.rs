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

//! The one exception the wrapper raises, besides a `TypeError` for a value of the wrong type.

use pyo3::create_exception;
use pyo3::exceptions::{PyException, PyTypeError};
use pyo3::prelude::*;
use rfqontrol_tuner::Error;

use crate::enums::get_error_kind;

create_exception!(
    rfqontrol_tuner,
    TunerError,
    PyException,
    "Raised by every failing call, and why an element is not calibrated. `kind` is an `ErrorKind`."
);

/// The `TunerError` of an error, with its kind.
pub(crate) fn to_py_err(error: &Error) -> PyErr {
    let raised = TunerError::new_err(error.to_string());
    Python::attach(|py| {
        // An exception without its kind is still the right exception.
        if let Ok(kind) = get_error_kind(py, error.kind) {
            let _ = raised.value(py).setattr("kind", kind);
        }
    });
    raised
}

/// The exception for an argument that cannot be used: a `TunerError` of the kind `INVALID_INPUT`.
pub(crate) fn get_invalid_input_err(message: impl Into<String>) -> PyErr {
    to_py_err(&Error::invalid_input(message))
}

/// A value of the wrong type for an argument: `'name' must be a T, not U`.
pub(crate) fn get_type_err(name: &str, expected: &str, value: &Bound<'_, PyAny>) -> PyErr {
    let found = match value.get_type().name() {
        Ok(type_name) => type_name.to_string(),
        Err(_) => "?".to_owned(),
    };
    PyTypeError::new_err(format!("{name} must be {expected}, not {found}"))
}
