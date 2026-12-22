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

//! The configurations, schedules and instructions that rfqontrol reads, as types of their own.
//!
//! Each is made by reading a dict, JSON, YAML or a file, and is refused there if it is not what
//! it says: an attribute it does not have, one of the wrong type, one out of its range. What is
//! made has been read once and cannot change, so a function that takes one has nothing left to
//! check.

use std::collections::BTreeMap;
use std::path::Path;

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyString};
use pythonize::pythonize;
use rfqontrol::Result;
use rfqontrol::qblox::{
    ClusterInstructions as RustClusterInstructions, CompiledInstructions as RustCompiled,
    HardwareConfig as RustHardwareConfig,
};
use rfqontrol::schedule::{
    QuantumDevice, Schedule as RustSchedule, TimedSchedule as RustTimedSchedule,
};
use rfqontrol::{Error, ErrorKind};

use crate::error::{get_invalid_input_err, to_py_err};

/// Dict as JSON text, as Python writes it. A NaN is `NaN`, where `allows_nan`.
fn get_json(value: &Bound<'_, PyAny>, name: &str, allows_nan: bool) -> PyResult<String> {
    if !value.is_instance_of::<PyDict>() {
        return Err(PyTypeError::new_err(format!(
            "'{name}' must be a dict, not {}",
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

fn get_text(text: &str, name: &str) -> PyResult<()> {
    // Nothing after a zero byte would be read as part of the text.
    if text.contains('\0') {
        return Err(get_invalid_input_err(&format!(
            "'{name}' holds a zero byte"
        )));
    }
    Ok(())
}

/// Reads a file of JSON, or of YAML where `is_yaml_read`, by its extension.
fn read_file<T: Send>(
    path: &Bound<'_, PyAny>,
    from_json: fn(&str) -> Result<T>,
    from_yaml: Option<fn(&str) -> Result<T>>,
    name: &str,
) -> PyResult<T> {
    let py = path.py();
    let path: String = py
        .import("os")?
        .call_method1("fspath", (path,))?
        .cast::<PyString>()
        .map_err(|_| PyTypeError::new_err("'path' must be a str or a path"))?
        .to_string();
    let extension = Path::new(&path)
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let read: fn(&str) -> Result<T> = match (extension.as_str(), from_yaml) {
        ("json", _) => from_json,
        ("yaml" | "yml", Some(from_yaml)) => from_yaml,
        _ => {
            let formats = if from_yaml.is_some() {
                ".json, .yaml and .yml"
            } else {
                ".json"
            };
            return Err(get_invalid_input_err(&format!(
                "{path}: a {name} is read from a file that ends in {formats}"
            )));
        }
    };
    let text = std::fs::read_to_string(&path)
        .map_err(|error| get_invalid_input_err(&format!("{path}: {error}")))?;
    get_text(&text, "the file")?;
    py.detach(|| read(&text)).map_err(|error| to_py_err(&error))
}

fn from_instructions_json(text: &str) -> Result<RustClusterInstructions> {
    serde_json::from_str(text).map_err(|error| {
        Error::new(
            ErrorKind::InvalidInput,
            format!("not a cluster's instructions: {error}"),
        )
    })
}

fn from_compiled_json(text: &str) -> Result<RustCompiled> {
    serde_json::from_str(text).map_err(|error| {
        Error::new(
            ErrorKind::InvalidInput,
            format!("not compiled instructions: {error}"),
        )
    })
}

/// Makes the methods that every such type has: `from_dict`, `from_json`, `from_file`, `to_dict`.
macro_rules! document {
    ($class:ident, $python:literal, $module:literal, $rust:ty, $what:literal, $nan:literal,
     $from_json:expr, $yaml:expr, { $($extra:tt)* }) => {
        #[pyclass(name = $python, module = $module, frozen, eq)]
        #[derive(Debug, Clone, PartialEq)]
        pub(crate) struct $class {
            pub(crate) inner: $rust,
        }

        #[pymethods]
        impl $class {
            /// Reads a dict of plain values, as `to_dict` gives them.
            #[staticmethod]
            fn from_dict(py: Python<'_>, data: &Bound<'_, PyAny>) -> PyResult<Self> {
                let text = get_json(data, $what, $nan)?;
                py.detach(|| $from_json(&text))
                    .map(|inner| Self { inner })
                    .map_err(|error| to_py_err(&error))
            }

            /// Reads JSON text.
            #[staticmethod]
            fn from_json(py: Python<'_>, text: &str) -> PyResult<Self> {
                get_text(text, "text")?;
                py.detach(|| $from_json(text))
                    .map(|inner| Self { inner })
                    .map_err(|error| to_py_err(&error))
            }

            /// Reads a file by its extension.
            #[staticmethod]
            fn from_file(path: &Bound<'_, PyAny>) -> PyResult<Self> {
                read_file(path, $from_json, $yaml, $what).map(|inner| Self { inner })
            }

            /// The plain values it was read from: dicts, lists, numbers and text.
            fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
                Ok(pythonize(py, &self.inner)?)
            }

            fn __repr__(&self) -> String {
                format!("<{}>", $python)
            }

            $($extra)*
        }
    };
}

document!(
    HardwareConfig,
    "HardwareConfig",
    "rfqontrol.qblox",
    RustHardwareConfig,
    "hardware configuration",
    false,
    RustHardwareConfig::from_json,
    Some(RustHardwareConfig::from_yaml as fn(&str) -> Result<RustHardwareConfig>),
    {
        /// Reads YAML text; the tags qblox-scheduler writes for its Python classes are ignored.
        #[staticmethod]
        fn from_yaml(py: Python<'_>, text: &str) -> PyResult<Self> {
            get_text(text, "text")?;
            py.detach(|| RustHardwareConfig::from_yaml(text))
                .map(|inner| Self { inner })
                .map_err(|error| to_py_err(&error))
        }
    }
);

document!(
    DeviceConfig,
    "DeviceConfig",
    "rfqontrol",
    QuantumDevice,
    "device configuration",
    true,
    QuantumDevice::from_json,
    Some(QuantumDevice::from_yaml as fn(&str) -> Result<QuantumDevice>),
    {
        /// Reads YAML text.
        #[staticmethod]
        fn from_yaml(py: Python<'_>, text: &str) -> PyResult<Self> {
            get_text(text, "text")?;
            py.detach(|| QuantumDevice::from_yaml(text))
                .map(|inner| Self { inner })
                .map_err(|error| to_py_err(&error))
        }
    }
);

document!(
    Schedule,
    "Schedule",
    "rfqontrol",
    RustSchedule,
    "schedule",
    false,
    RustSchedule::from_json,
    None::<fn(&str) -> Result<RustSchedule>>,
    {}
);

document!(
    TimedSchedule,
    "TimedSchedule",
    "rfqontrol.qblox",
    RustTimedSchedule,
    "timed schedule",
    false,
    RustTimedSchedule::from_json,
    None::<fn(&str) -> Result<RustTimedSchedule>>,
    {}
);

document!(
    ClusterInstructions,
    "ClusterInstructions",
    "rfqontrol.qblox",
    RustClusterInstructions,
    "cluster's instructions",
    false,
    from_instructions_json,
    None::<fn(&str) -> Result<RustClusterInstructions>>,
    {}
);

document!(
    CompiledInstructions,
    "CompiledInstructions",
    "rfqontrol.qblox",
    RustCompiled,
    "compiled instructions",
    false,
    from_compiled_json,
    None::<fn(&str) -> Result<RustCompiled>>,
    {
        /// Each cluster's instructions, by the cluster's name.
        #[getter]
        fn clusters(&self) -> BTreeMap<String, ClusterInstructions> {
            self.inner
                .clusters
                .iter()
                .map(|(name, inner)| {
                    (
                        name.clone(),
                        ClusterInstructions {
                            inner: inner.clone(),
                        },
                    )
                })
                .collect()
        }

        /// What to set the local oscillators outside the clusters to, which rfqontrol does not
        /// drive: by the name of the oscillator, a dot, and what is set, such as `lo0.frequency`.
        #[getter]
        fn generic(&self) -> BTreeMap<String, f64> {
            self.inner.generic.clone()
        }
    }
);

impl From<RustCompiled> for CompiledInstructions {
    fn from(inner: RustCompiled) -> Self {
        Self { inner }
    }
}

impl From<RustSchedule> for Schedule {
    fn from(inner: RustSchedule) -> Self {
        Self { inner }
    }
}

impl From<RustTimedSchedule> for TimedSchedule {
    fn from(inner: RustTimedSchedule) -> Self {
        Self { inner }
    }
}
