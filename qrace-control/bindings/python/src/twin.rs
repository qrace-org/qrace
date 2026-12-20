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

//! The twin: a chip behind an emulated cluster and SPI racks, for tests.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use pyo3::prelude::*;
use pyo3::types::PyDict;
use rfqontrol::{Error, ErrorKind};
use rfqontrol_twin::{Emulators, Options, Twin as RustTwin};

use crate::error::{get_invalid_input_err, to_py_err};

#[pyclass(module = "rfqontrol.twin")]
pub(crate) struct Twin {
    emulators: Mutex<Option<Emulators>>,
}

#[pymethods]
impl Twin {
    #[staticmethod]
    #[pyo3(signature = (chip, wiring, *, format="toml", cluster="cluster", port=None, seed=None, modules=None, idn=None))]
    #[allow(clippy::too_many_arguments)]
    fn start(
        py: Python<'_>,
        chip: &str,
        wiring: &str,
        format: &str,
        cluster: &str,
        port: Option<&Bound<'_, PyAny>>,
        seed: Option<&Bound<'_, PyAny>>,
        modules: Option<&Bound<'_, PyDict>>,
        idn: Option<String>,
    ) -> PyResult<Self> {
        let defaults = Options::default();
        let mut module_types = BTreeMap::new();
        for (slot, module_type) in modules.into_iter().flat_map(|modules| modules.iter()) {
            let slot = get_number(&slot, "a slot", "a whole number from 0")?;
            module_types.insert(slot, module_type.extract()?);
        }
        let options = Options {
            format: format.to_owned(),
            cluster: cluster.to_owned(),
            port: port
                .map(|port| get_number(port, "the port", "a port number"))
                .transpose()?
                .unwrap_or(defaults.port),
            seed: seed
                .map(|seed| get_number(seed, "the seed", "a whole number from 0 below 2**64"))
                .transpose()?,
            modules: module_types,
            idn: idn.unwrap_or(defaults.idn),
        };
        let emulators = py
            .detach(|| RustTwin::start_from_text(chip, wiring, &options))
            .map_err(|error| {
                let kind = if error.is_listening() {
                    ErrorKind::Connection
                } else {
                    ErrorKind::InvalidInput
                };
                to_py_err(&Error::new(kind, error.to_string()))
            })?;
        Ok(Self {
            emulators: Mutex::new(Some(emulators)),
        })
    }

    #[getter]
    fn cluster_address(&self) -> PyResult<String> {
        Ok(self.get_addresses()?.0)
    }

    #[getter]
    fn rack_addresses(&self) -> PyResult<BTreeMap<String, String>> {
        Ok(self.get_addresses()?.1)
    }

    fn stop(&self, py: Python<'_>) {
        py.detach(|| {
            let emulators = self.lock().take();
            drop(emulators);
        });
    }

    fn __enter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    #[pyo3(signature = (*_arguments))]
    fn __exit__(&self, py: Python<'_>, _arguments: &Bound<'_, PyAny>) {
        self.stop(py);
    }
}

/// A whole number in the range of `T`, or an error of the kind 'invalid_input'.
fn get_number<'py, T>(value: &Bound<'py, PyAny>, name: &str, range: &str) -> PyResult<T>
where
    T: for<'a> FromPyObject<'a, 'py>,
{
    value
        .extract()
        .map_err(|_| get_invalid_input_err(&format!("{name} is {value}, not {range}")))
}

impl Twin {
    fn lock(&self) -> std::sync::MutexGuard<'_, Option<Emulators>> {
        self.emulators
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn get_addresses(&self) -> PyResult<(String, BTreeMap<String, String>)> {
        let emulators = self.lock();
        let emulators = emulators
            .as_ref()
            .ok_or_else(|| get_invalid_input_err("the twin is stopped"))?;
        Ok(emulators.get_addresses())
    }
}
