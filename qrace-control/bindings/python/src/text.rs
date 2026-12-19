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

//! Structured values from Python, as the JSON text rfqontrol reads.

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyString};

use crate::error::get_invalid_input_err;

/// A dict as JSON text; text as it is.
///
/// With `allows_nan`, a float that is not a number is written as `NaN`, as Python writes it:
/// a device configuration has it where a value is not set.
pub(crate) fn get_json_text(
    value: &Bound<'_, PyAny>,
    name: &str,
    allows_nan: bool,
) -> PyResult<String> {
    if let Ok(text) = value.cast::<PyString>() {
        return Ok(text.to_str()?.to_owned());
    }
    if !value.is_instance_of::<PyDict>() {
        return Err(get_invalid_input_err(&format!(
            "'{name}' is a {}; it is a dict or text",
            value.get_type().name()?
        )));
    }
    let py = value.py();
    let options = PyDict::new(py);
    options.set_item("allow_nan", allows_nan)?;
    py.import("json")?
        .call_method("dumps", (value,), Some(&options))
        .and_then(|text| text.extract())
        .map_err(|error| {
            get_invalid_input_err(&format!("'{name}' cannot be written as JSON: {error}"))
        })
}
