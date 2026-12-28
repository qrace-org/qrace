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

//! The enumerations of the wrapper: `enum.Enum` classes made from Rust's enums, each member's value its
//! name in lower case.

use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyType};
use rfqontrol_tuner::{ErrorKind, Status};

/// An `enum.Enum` of Python: its name, its doc, and its members' names.
struct Enum {
    name: &'static str,
    doc: &'static str,
    members: &'static [&'static str],
    cell: PyOnceLock<Py<PyType>>,
}

static ERROR_KIND: Enum = Enum {
    name: "ErrorKind",
    doc: "What kind of failure a `TunerError` is.",
    members: &[
        "CONNECTION",
        "TIMEOUT",
        "PROTOCOL",
        "INSTRUMENT",
        "UNSUPPORTED",
        "INVALID_INPUT",
        "STOPPED",
        "IO",
        "ANALYSIS_FAILED",
        "INTERNAL",
    ],
    cell: PyOnceLock::new(),
};

static STATUS: Enum = Enum {
    name: "Status",
    doc: "Whether an element is calibrated for a node.",
    members: &["CALIBRATED", "NOT_CALIBRATED"],
    cell: PyOnceLock::new(),
};

static EVENT: Enum = Enum {
    name: "Event",
    doc: "Whether a node of a tune is starting or has ended.",
    members: &["STARTED", "FINISHED"],
    cell: PyOnceLock::new(),
};

/// Adds the enumerations to the native module.
pub(crate) fn add_enums(module: &Bound<'_, PyModule>) -> PyResult<()> {
    for definition in [&ERROR_KIND, &STATUS, &EVENT] {
        module.add(definition.name, get_class(module.py(), definition)?)?;
    }
    Ok(())
}

/// The member of `ErrorKind` for a kind, `INTERNAL` for one it does not name.
pub(crate) fn get_error_kind(py: Python<'_>, kind: ErrorKind) -> PyResult<Bound<'_, PyAny>> {
    let name = match kind {
        ErrorKind::Connection => "CONNECTION",
        ErrorKind::Timeout => "TIMEOUT",
        ErrorKind::Protocol => "PROTOCOL",
        ErrorKind::Instrument => "INSTRUMENT",
        ErrorKind::Unsupported => "UNSUPPORTED",
        ErrorKind::InvalidInput => "INVALID_INPUT",
        ErrorKind::Stopped => "STOPPED",
        ErrorKind::Io => "IO",
        ErrorKind::AnalysisFailed => "ANALYSIS_FAILED",
        _ => "INTERNAL",
    };
    get_class(py, &ERROR_KIND)?.getattr(name)
}

/// The member of `Status` for a status.
pub(crate) fn get_status(py: Python<'_>, status: Status) -> PyResult<Bound<'_, PyAny>> {
    let name = match status {
        Status::Calibrated => "CALIBRATED",
        Status::NotCalibrated => "NOT_CALIBRATED",
    };
    get_class(py, &STATUS)?.getattr(name)
}

/// `Event.STARTED` or `Event.FINISHED`.
pub(crate) fn get_event(py: Python<'_>, is_started: bool) -> PyResult<Bound<'_, PyAny>> {
    get_class(py, &EVENT)?.getattr(if is_started { "STARTED" } else { "FINISHED" })
}

/// The `enum.Enum` class of a definition, made on the first call and kept from then on.
// `'py` is how long the interpreter lock is held: what is given can be used only while it is.
fn get_class<'py>(py: Python<'py>, definition: &'static Enum) -> PyResult<&'py Bound<'py, PyType>> {
    let class = (definition.cell).get_or_try_init(py, || make_class(py, definition))?;
    Ok(class.bind(py))
}

/// Makes the `enum.Enum` class of a definition. `Py` is the form of an object that can be kept after
/// the interpreter lock is let go of.
fn make_class(py: Python<'_>, definition: &Enum) -> PyResult<Py<PyType>> {
    let members: Vec<(&str, String)> = (definition.members.iter())
        .map(|name| (*name, name.to_ascii_lowercase()))
        .collect();
    let options = PyDict::new(py);
    options.set_item("module", "rfqontrol_tuner")?;
    options.set_item("qualname", definition.name)?;
    let enum_class = py.import("enum")?.getattr("Enum")?;
    let class = enum_class.call((definition.name, members), Some(&options))?;
    class.setattr("__doc__", definition.doc)?;
    Ok(class.cast_into::<PyType>()?.unbind())
}
