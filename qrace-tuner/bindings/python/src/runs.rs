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

//! What a run gives, as the package's Python reads it: tuples, dictionaries and the bytes of arrays.

use std::collections::BTreeMap;

use pyo3::prelude::*;
use pyo3::types::PyBytes;
use pythonize::pythonize;
use rfqontrol_tuner::fit::dataset::{Axis, Dataset, Values, Variable};
use rfqontrol_tuner::{Error, Fits, NodeRun, Progress};

use crate::enums::{get_error_kind, get_event};

/// `{name: (value, error)}`.
pub(crate) fn to_py_fits(fits: &Fits) -> BTreeMap<String, (f64, Option<f64>)> {
    (fits.iter())
        .map(|(name, fit)| (name.clone(), (fit.value, fit.error)))
        .collect()
}

/// `[(node, fits, dataset)]`.
pub(crate) fn to_py_runs(py: Python<'_>, runs: &[(String, NodeRun)]) -> PyResult<Py<PyAny>> {
    let mut entries = Vec::with_capacity(runs.len());
    for (node, run) in runs {
        let (fits, dataset) = to_py_parts(py, run)?;
        let entry = (node, fits, dataset).into_pyobject(py)?;
        entries.push(entry.into_any().unbind());
    }
    Ok(entries.into_pyobject(py)?.into_any().unbind())
}

/// `(fits, dataset)`.
pub(crate) fn to_py_run(py: Python<'_>, run: &NodeRun) -> PyResult<Py<PyAny>> {
    Ok(to_py_parts(py, run)?.into_pyobject(py)?.into_any().unbind())
}

/// `(Event.STARTED, node, elements)` or `(Event.FINISHED, node, fits, dataset)`.
pub(crate) fn to_py_event(py: Python<'_>, progress: Progress<'_>) -> PyResult<Py<PyAny>> {
    let event = match progress {
        Progress::Started { node, elements } => (get_event(py, true)?, node, elements.to_vec())
            .into_pyobject(py)?
            .into_any(),
        Progress::Finished { node, run } => {
            let (fits, dataset) = to_py_parts(py, run)?;
            (get_event(py, false)?, node, fits, dataset)
                .into_pyobject(py)?
                .into_any()
        }
    };
    Ok(event.unbind())
}

/// A run's fits, as `to_py_element_fits` gives them, and its dataset.
fn to_py_parts(py: Python<'_>, run: &NodeRun) -> PyResult<(Py<PyAny>, Py<PyAny>)> {
    let fits = to_py_element_fits(py, &run.fits)?;
    let dataset = to_py_dataset(py, &run.dataset)?;
    Ok((fits, dataset))
}

/// `{element: ("fits", {name: (value, error)})}` or `{element: ("error", kind, message)}`, with `kind`
/// an `ErrorKind`.
fn to_py_element_fits(
    py: Python<'_>,
    results: &BTreeMap<String, Result<Fits, Error>>,
) -> PyResult<Py<PyAny>> {
    let mut fits = BTreeMap::new();
    for (element, result) in results {
        let entry = match result {
            Ok(found) => ("fits", to_py_fits(found)).into_pyobject(py)?.into_any(),
            Err(error) => ("error", get_error_kind(py, error.kind)?, error.to_string())
                .into_pyobject(py)?
                .into_any(),
        };
        fits.insert(element.clone(), entry);
    }
    Ok(fits.into_pyobject(py)?.into_any().unbind())
}

/// `(attributes, {axis: (values, attributes)}, {variable: (axes, values, is_complex, attributes)})`: each
/// attributes a dict, and each values the bytes of little-endian float64s, complex ones as pairs.
pub(crate) fn to_py_dataset(py: Python<'_>, dataset: &Dataset) -> PyResult<Py<PyAny>> {
    let axes = to_py_axes(py, &dataset.axes)?;
    let variables = to_py_variables(py, &dataset.variables)?;
    let attributes = pythonize(py, &dataset.attributes)?;
    let parts = (attributes, axes, variables);
    Ok(parts.into_pyobject(py)?.into_any().unbind())
}

/// `{axis: (values, attributes)}`.
fn to_py_axes(py: Python<'_>, axes: &BTreeMap<String, Axis>) -> PyResult<Py<PyAny>> {
    let mut entries = BTreeMap::new();
    for (name, axis) in axes {
        let values = to_py_bytes(py, &axis.values);
        let attributes = pythonize(py, &axis.attributes)?;
        entries.insert(name, (values, attributes));
    }
    Ok(entries.into_pyobject(py)?.into_any().unbind())
}

/// `{variable: (axes, values, is_complex, attributes)}`.
fn to_py_variables(py: Python<'_>, variables: &BTreeMap<String, Variable>) -> PyResult<Py<PyAny>> {
    let mut entries = BTreeMap::new();
    for (name, variable) in variables {
        let (values, is_complex) = match &variable.values {
            Values::Real(values) => (to_py_bytes(py, values), false),
            Values::Complex(values) => {
                let mut parts = Vec::with_capacity(2 * values.len());
                for value in values {
                    parts.push(value.re);
                    parts.push(value.im);
                }
                (to_py_bytes(py, &parts), true)
            }
        };
        let attributes = pythonize(py, &variable.attributes)?;
        let entry = (variable.axes.clone(), values, is_complex, attributes);
        entries.insert(name, entry);
    }
    Ok(entries.into_pyobject(py)?.into_any().unbind())
}

/// Python `bytes` of numbers, each a little-endian float64.
fn to_py_bytes(py: Python<'_>, values: &[f64]) -> Py<PyBytes> {
    let mut bytes = Vec::with_capacity(size_of_val(values));
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    PyBytes::new(py, &bytes).unbind()
}
