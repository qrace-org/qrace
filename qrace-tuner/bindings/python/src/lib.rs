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

//! The native module of qrace-tuner's Python wrapper, re-exported by the package.
//!
//! What a caller gives is checked here, once: a configuration or a device state is a class that holds the
//! Rust value it was read into (see `documents`), a session is opened with those and with qrace-control's own
//! hardware configuration, and its other arguments are checked as they are read (see `session`). A value of
//! the wrong Python type, or a keyword the call does not take, is a `TypeError`; a value Rust refuses is a
//! `TunerError` of the kind `INVALID_INPUT`. What a run gives crosses as Python tuples, dictionaries and
//! the bytes of its arrays, which the package's Python turns into its own values and numpy arrays.

mod documents;
mod enums;
mod error;
mod runs;
mod session;

use std::path::PathBuf;

use pyo3::prelude::*;
use qrace_tuner::fit::dataset;
use qrace_tuner::{Error, nodes};

use crate::error::to_py_err;
use crate::runs::{to_py_dataset, to_py_fits};

/// The fits of one element of a recorded dataset, `{name: (value, error)}`.
#[pyfunction]
fn analyse(
    py: Python<'_>,
    node: &str,
    dataset_path: PathBuf,
    element: &str,
) -> PyResult<Py<PyAny>> {
    let fits = py
        .detach(|| nodes::analyse(node, &dataset::read(&dataset_path)?, element))
        .map_err(|error: Error| to_py_err(&error))?;
    Ok(to_py_fits(&fits).into_pyobject(py)?.into_any().unbind())
}

/// The dataset recorded in a folder.
#[pyfunction]
fn read_dataset(py: Python<'_>, dataset_path: PathBuf) -> PyResult<Py<PyAny>> {
    let dataset = py
        .detach(|| Ok(dataset::read(&dataset_path)?))
        .map_err(|error: Error| to_py_err(&error))?;
    to_py_dataset(py, &dataset)
}

/// Adds the wrapper's classes and functions to the native module.
#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("TunerError", module.py().get_type::<error::TunerError>())?;
    enums::add_enums(module)?;
    module.add_class::<documents::DeviceConfig>()?;
    module.add_class::<documents::Limits>()?;
    module.add_class::<documents::NodeConfig>()?;
    module.add_class::<documents::SpiConfig>()?;
    module.add_class::<documents::DeviceState>()?;
    module.add_class::<session::Session>()?;
    module.add_function(wrap_pyfunction!(analyse, module)?)?;
    module.add_function(wrap_pyfunction!(read_dataset, module)?)?;
    Ok(())
}
