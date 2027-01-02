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

//! The configurations a session is opened with, and device states, as classes that hold what Rust read.
//!
//! Each is read from TOML, JSON, a dict or a file, and refused there if it is not what it says: anything
//! wrong in it is a `TunerError` of the kind `INVALID_INPUT`, and a file that cannot be read one of the kind
//! `IO`. What is read cannot change, so a session that takes one has nothing left to check. Two are equal if
//! what they hold is.

use std::path::PathBuf;

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyMapping, PyTuple, PyType};
use pythonize::{depythonize, pythonize};
use qrace_control::spirack::SpiConfig as RustSpiConfig;
use qrace_tuner::{
    DeviceConfig as RustDeviceConfig, DeviceState as RustDeviceState, Error, Format,
    Limits as RustLimits, NodeConfig as RustNodeConfig, parse_spi_config, read_spi_config,
};

use crate::enums::get_status;
use crate::error::{get_invalid_input_err, to_py_err};

/// Makes a class that holds a document of a Rust type, and its readers. A macro writes the four
/// classes, as PyO3 cannot give classes the same methods through a Rust generic.
macro_rules! document {
    (
        $(#[$attribute:meta])*
        $class:ident($rust:ty), $parse:path, $read:path, $what:literal,
        { $($extra:tt)* }
    ) => {
        $(#[$attribute])*
        #[pyclass(module = "qrace.tuner", frozen)]
        pub(crate) struct $class {
            pub(crate) inner: $rust,
        }

        #[pymethods]
        impl $class {
            /// Reads TOML text, as tergite-tuner writes its files.
            #[classmethod]
            fn from_toml(_class: &Bound<'_, PyType>, py: Python<'_>, text: &str) -> PyResult<Self> {
                let inner = parse(py, text, Format::Toml, $parse)?;
                Ok(Self { inner })
            }

            /// Reads JSON text, as `to_json` writes it.
            #[classmethod]
            fn from_json(_class: &Bound<'_, PyType>, py: Python<'_>, text: &str) -> PyResult<Self> {
                let inner = parse(py, text, Format::Json, $parse)?;
                Ok(Self { inner })
            }

            /// Reads a dict of plain values, as `to_dict` gives them.
            #[classmethod]
            fn from_dict(_class: &Bound<'_, PyType>, data: &Bound<'_, PyAny>) -> PyResult<Self> {
                check_is_mapping(data, stringify!($class))?;
                let inner: $rust = depythonize(data).map_err(|error| {
                    get_invalid_input_err(format!("{} is not valid: {error}", $what))
                })?;
                Ok(Self { inner })
            }

            /// Reads a file of TOML or JSON, by its extension.
            #[classmethod]
            fn from_file(_class: &Bound<'_, PyType>, py: Python<'_>, path: PathBuf) -> PyResult<Self> {
                let inner = py.detach(|| $read(&path)).map_err(|error| to_py_err(&error))?;
                Ok(Self { inner })
            }

            /// Its plain values: dicts, lists, numbers and text.
            fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
                Ok(pythonize(py, &self.inner)?)
            }

            /// JSON text, which `from_json` reads.
            fn to_json(&self) -> PyResult<String> {
                serde_json::to_string(&self.inner)
                    .map_err(|error| get_invalid_input_err(error.to_string()))
            }

            /// Whether the other is of this class and holds the same.
            fn __eq__(&self, other: &Bound<'_, PyAny>) -> bool {
                other
                    .cast::<Self>()
                    .is_ok_and(|other| other.get().inner == self.inner)
            }

            /// Shows the class alone, such as `<DeviceConfig>`, not the document it holds.
            fn __repr__(&self) -> String {
                format!("<{}>", stringify!($class))
            }

            /// How `pickle` and `copy` make it again: from its JSON.
            fn __reduce__<'py>(
                slf: &Bound<'py, Self>,
            ) -> PyResult<(Bound<'py, PyAny>, Bound<'py, PyTuple>)> {
                let reader = slf.get_type().getattr("from_json")?;
                Ok((reader, PyTuple::new(slf.py(), [slf.get().to_json()?])?))
            }

            $($extra)*
        }
    };
}

document!(
    /// tergite-tuner's `device_config.toml`: what is known of each resonator, qubit and coupler before
    /// tuning. It holds each element with its `all` section under it.
    DeviceConfig(RustDeviceConfig),
    RustDeviceConfig::parse,
    RustDeviceConfig::read,
    "the device configuration",
    {
        /// The name the device configuration gives the device.
        #[getter]
        fn name(&self) -> &str {
            &self.inner.name
        }
    }
);

document!(
    /// tergite-tuner's `node_config.toml`: values laid over the device state while a node runs, by node,
    /// then by element or `all`.
    NodeConfig(RustNodeConfig),
    RustNodeConfig::parse,
    RustNodeConfig::read,
    "the node configuration",
    {}
);

document!(
    /// tergite-tuner's `spi_config.toml`: the DAC of an SPI rack that biases each coupler, and how its
    /// current may change.
    SpiConfig(RustSpiConfig),
    parse_spi_config,
    read_spi_config,
    "the SPI configuration",
    {}
);

document!(
    /// How far a session may go: what is beyond a limit fails its node before it is played or set.
    Limits(RustLimits),
    RustLimits::parse,
    RustLimits::read,
    "the limits",
    {}
);

document!(
    /// The device state, as tergite-tuner's `results.json`: each element's values, and its status per node.
    /// A session gives it, and a later one may start from it.
    DeviceState(RustDeviceState),
    RustDeviceState::parse,
    RustDeviceState::read,
    "the results",
    {
        /// Each qubit's values, by name, nested by the segments of their paths.
        #[getter]
        fn transmons<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
            Ok(pythonize(py, &self.inner.transmons)?)
        }

        /// Each coupler's values, by name.
        #[getter]
        fn couplers<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
            Ok(pythonize(py, &self.inner.couplers)?)
        }

        /// Gives the state as the text of a calibration seed file, `calibration.seed.toml`, which
        /// qrace-runner starts from. The couplers are numbered from 0, in the order of their names.
        fn to_calibration_seed(&self) -> PyResult<String> {
            self.inner
                .to_calibration_seed()
                .map_err(|error| to_py_err(&error))
        }

        /// Each element's `Status` for each node it was run for.
        #[getter]
        fn statuses<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
            let statuses = PyDict::new(py);
            for (element, nodes) in &self.inner.cs {
                let by_node = PyDict::new(py);
                for (node, status) in nodes {
                    by_node.set_item(node, get_status(py, *status)?)?;
                }
                statuses.set_item(element, by_node)?;
            }
            Ok(statuses)
        }
    }
);

/// Reads text of a document in a format, by the reader of its type.
fn parse<T: Send>(
    py: Python<'_>,
    text: &str,
    format: Format,
    read: fn(&str, Format) -> Result<T, Error>,
) -> PyResult<T> {
    py.detach(|| read(text, format))
        .map_err(|error| to_py_err(&error))
}

/// Refuses data that is not a mapping, as a `TypeError` that names the class.
fn check_is_mapping(data: &Bound<'_, PyAny>, class: &str) -> PyResult<()> {
    if data.is_instance_of::<PyMapping>() {
        return Ok(());
    }
    let found = data.get_type().name()?;
    Err(PyTypeError::new_err(format!(
        "{class}.from_dict takes a mapping, not {found}"
    )))
}
