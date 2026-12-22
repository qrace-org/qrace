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
use rfqontrol_tuner::fit::dataset::{Dataset, Values};
use rfqontrol_tuner::{Fits, NodeRun};

use crate::enums::get_error_kind;

pub(crate) fn to_py_fits(fits: &Fits) -> BTreeMap<String, (f64, Option<f64>)> {
    (fits.iter())
        .map(|(name, fit)| (name.clone(), (fit.value, fit.error)))
        .collect()
}

/// `[(node, fits, dataset)]`.
pub(crate) fn to_py_runs(py: Python<'_>, runs: &[(String, NodeRun)]) -> PyResult<Py<PyAny>> {
    let runs = (runs.iter())
        .map(|(node, run)| {
            let (fits, dataset) = to_py_parts(py, run)?;
            Ok((node, fits, dataset).into_pyobject(py)?.into_any().unbind())
        })
        .collect::<PyResult<Vec<_>>>()?;
    Ok(runs.into_pyobject(py)?.into_any().unbind())
}

/// `(fits, dataset)`.
pub(crate) fn to_py_run(py: Python<'_>, run: &NodeRun) -> PyResult<Py<PyAny>> {
    Ok(to_py_parts(py, run)?.into_pyobject(py)?.into_any().unbind())
}

/// A run's fits, `{element: ("fits", {name: (value, error)})}` or `{element: ("error", kind, message)}`,
/// with `kind` an `ErrorKind`, and its dataset.
pub(crate) fn to_py_parts(py: Python<'_>, run: &NodeRun) -> PyResult<(Py<PyAny>, Py<PyAny>)> {
    let mut fits = BTreeMap::new();
    for (element, result) in &run.fits {
        let entry = match result {
            Ok(found) => ("fits", to_py_fits(found)).into_pyobject(py)?.into_any(),
            Err(error) => ("error", get_error_kind(py, error.kind)?, error.to_string())
                .into_pyobject(py)?
                .into_any(),
        };
        fits.insert(element.clone(), entry);
    }
    let fits = fits.into_pyobject(py)?.into_any().unbind();
    Ok((fits, to_py_dataset(py, &run.dataset)?))
}

/// `(attributes, {axis: (values, attributes)}, {variable: (axes, values, is_complex, attributes)})`: each
/// attributes a dict, and each values the bytes of little-endian float64s, complex ones as pairs.
pub(crate) fn to_py_dataset(py: Python<'_>, dataset: &Dataset) -> PyResult<Py<PyAny>> {
    let get_bytes = |values: &mut dyn Iterator<Item = f64>| {
        let bytes: Vec<u8> = values.flat_map(f64::to_le_bytes).collect();
        PyBytes::new(py, &bytes).unbind()
    };
    let mut axes = BTreeMap::new();
    for (name, axis) in &dataset.axes {
        let values = get_bytes(&mut axis.values.iter().copied());
        axes.insert(name, (values, pythonize(py, &axis.attributes)?));
    }
    let mut variables = BTreeMap::new();
    for (name, variable) in &dataset.variables {
        let (values, is_complex) = match &variable.values {
            Values::Real(values) => (get_bytes(&mut values.iter().copied()), false),
            Values::Complex(values) => {
                let parts = values.iter().flat_map(|value| [value.re, value.im]);
                (get_bytes(&mut parts.into_iter()), true)
            }
        };
        let attributes = pythonize(py, &variable.attributes)?;
        variables.insert(
            name,
            (variable.axes.clone(), values, is_complex, attributes),
        );
    }
    let attributes = pythonize(py, &dataset.attributes)?;
    let dataset = (attributes, axes, variables);
    Ok(dataset.into_pyobject(py)?.into_any().unbind())
}
