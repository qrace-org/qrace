//! The twin: a chip behind an emulated cluster and SPI racks, for tests.
//!
//! What this module takes are the plain values of the typed classes of `rfqontrol.twin`, which
//! check their own types before they get here; what it checks again is what a class cannot,
//! the ranges that Rust owns.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use pyo3::prelude::*;
use pyo3::types::PyDict;
use pythonize::{depythonize, pythonize};
use rfqontrol::{Error, ErrorKind};
use rfqontrol_twin::{
    BiasLine, Chip, Coupler, Emulators, Feedline, FluxLine, Format, Options, Resonator, Transmon,
    Twin as RustTwin, Wiring,
};
use serde::de::DeserializeOwned;

use crate::error::{get_invalid_input_err, to_py_err};

#[pyclass(name = "_Twin", module = "rfqontrol.twin")]
pub(crate) struct Twin {
    emulators: Mutex<Option<Emulators>>,
}

/// A value of a type that the plain values of a class are read as, or an error of the kind
/// 'invalid_input' that names it.
fn get_value<T: DeserializeOwned>(value: &Bound<'_, PyAny>, name: &str) -> PyResult<T> {
    depythonize(value).map_err(|error| get_invalid_input_err(&format!("{name}: {error}")))
}

fn get_invalid(error: rfqontrol_twin::Error) -> PyErr {
    get_invalid_input_err(&error.to_string())
}

#[pymethods]
impl Twin {
    #[staticmethod]
    #[pyo3(signature = (chip, wiring, *, cluster, port=None, seed=None, modules=None, idn=None))]
    #[allow(clippy::too_many_arguments)]
    fn start(
        py: Python<'_>,
        chip: &Bound<'_, PyAny>,
        wiring: &Bound<'_, PyAny>,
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
            ..defaults
        };
        let chip: Chip = get_value(chip, "the chip")?;
        let wiring: Wiring = get_value(wiring, "the wiring")?;
        let emulators = py
            .detach(|| RustTwin::start_with_options(chip, wiring, &options))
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

/// Reads the text of a chip, in the format named, as the plain values of a `Chip`, refusing what
/// it does not hold or what is out of its range.
#[pyfunction]
pub(crate) fn read_chip<'py>(
    py: Python<'py>,
    text: &str,
    format: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let format: Format = format.parse().map_err(get_invalid)?;
    let chip = Chip::parse(text, format).map_err(get_invalid)?;
    Ok(pythonize(py, &chip)?)
}

/// As `read_chip`, for a wiring, whose values it checks as far as it can without the chip.
#[pyfunction]
pub(crate) fn read_wiring<'py>(
    py: Python<'py>,
    text: &str,
    format: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let format: Format = format.parse().map_err(get_invalid)?;
    let wiring = Wiring::parse(text, format).map_err(get_invalid)?;
    wiring.check_values().map_err(get_invalid)?;
    Ok(pythonize(py, &wiring)?)
}

#[pyfunction]
pub(crate) fn check_chip(chip: &Bound<'_, PyAny>) -> PyResult<()> {
    let chip: Chip = get_value(chip, "the chip")?;
    chip.check().map_err(get_invalid)
}

#[pyfunction]
pub(crate) fn check_transmon(owner: &str, transmon: &Bound<'_, PyAny>) -> PyResult<()> {
    let transmon: Transmon = get_value(transmon, owner)?;
    transmon.check(owner).map_err(get_invalid)
}

#[pyfunction]
pub(crate) fn check_resonator(owner: &str, resonator: &Bound<'_, PyAny>) -> PyResult<()> {
    let resonator: Resonator = get_value(resonator, owner)?;
    resonator.check(owner).map_err(get_invalid)
}

#[pyfunction]
pub(crate) fn check_coupler(owner: &str, coupler: &Bound<'_, PyAny>) -> PyResult<()> {
    let coupler: Coupler = get_value(coupler, owner)?;
    coupler.check_values(owner).map_err(get_invalid)
}

#[pyfunction]
pub(crate) fn check_feedline(feedline: &Bound<'_, PyAny>) -> PyResult<()> {
    let feedline: Feedline = get_value(feedline, "the feedline")?;
    feedline.check().map_err(get_invalid)
}

#[pyfunction]
pub(crate) fn check_flux_line(owner: &str, line: &Bound<'_, PyAny>) -> PyResult<()> {
    let line: FluxLine = get_value(line, owner)?;
    line.check(owner).map_err(get_invalid)
}

#[pyfunction]
pub(crate) fn check_bias_line(owner: &str, line: &Bound<'_, PyAny>) -> PyResult<()> {
    let line: BiasLine = get_value(line, owner)?;
    line.check(owner).map_err(get_invalid)
}

#[pyfunction]
pub(crate) fn check_wiring(wiring: &Bound<'_, PyAny>) -> PyResult<()> {
    let wiring: Wiring = get_value(wiring, "the wiring")?;
    wiring.check_values().map_err(get_invalid)
}
