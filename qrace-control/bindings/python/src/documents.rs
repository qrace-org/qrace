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

//! The configurations, schedules and instructions that qrace-control reads, as types of their own.
//!
//! They are the formats of qblox-scheduler, which have hundreds of attributes, so each holds what
//! it read as a whole. Each is read from a dict, JSON, YAML or a file, and refused there if it is
//! not what it says: anything wrong in it is an `ControlError` of the kind `INVALID_INPUT`.
//! What is read cannot change, so a function that takes one has nothing left to check.
//!
//! Two are equal if what they write is, where a field that is not set equals one that is null.

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyString, PyTuple, PyType};
use pythonize::pythonize;
use qrace_control::qblox::{
    ClusterInstructions as RustClusterInstructions, CompiledInstructions as RustCompiled,
    HardwareConfig as RustHardwareConfig,
};
use qrace_control::schedule::{
    QuantumDevice, Schedule as RustSchedule, TimedOperation as RustTimedOperation,
    TimedSchedule as RustTimedSchedule, check_timed_schedule, get_duration,
};
use qrace_control::{Error, ErrorKind, Result};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::error::{get_invalid_input_err, to_py_err};
use crate::record::{Field, get_argument, get_optional_argument};

/// A dict as JSON text, as Python writes it. A NaN is `NaN`, where `allows_nan`.
fn get_json(value: &Bound<'_, PyAny>, class: &str, allows_nan: bool) -> PyResult<String> {
    if !value.is_instance_of::<PyDict>() {
        let found = value.get_type().name()?;
        return Err(PyTypeError::new_err(format!(
            "{class}.from_dict takes a dict, not {found}"
        )));
    }
    let json = value.py().import("json")?;
    dump_json(&json, value, allows_nan).map_err(|error| {
        get_invalid_input_err(&format!("the {class} cannot be written as JSON: {error}"))
    })
}

/// A value as JSON text, by the `json` module of Python.
fn dump_json(
    json: &Bound<'_, PyModule>,
    value: &Bound<'_, PyAny>,
    allows_nan: bool,
) -> PyResult<String> {
    let options = PyDict::new(value.py());
    options.set_item("allow_nan", allows_nan)?;
    let text = json.call_method("dumps", (value,), Some(&options))?;
    text.extract()
}

/// Reads text, which must hold no zero byte: nothing after one would be read.
fn read<T: Send>(py: Python<'_>, read: fn(&str) -> Result<T>, text: &str) -> PyResult<T> {
    if text.contains('\0') {
        return Err(get_invalid_input_err("'text' holds a zero byte"));
    }
    py.detach(|| read(text)).map_err(|error| to_py_err(&error))
}

/// Reads a file of JSON, or of YAML where it can be, by its extension.
fn read_file<T: Send>(
    path: &Bound<'_, PyAny>,
    from_json: fn(&str) -> Result<T>,
    from_yaml: Option<fn(&str) -> Result<T>>,
) -> PyResult<T> {
    let py = path.py();
    let path = get_path(path)?;
    let reader = get_reader(&path, from_json, from_yaml)?;
    let text = std::fs::read_to_string(&path)
        .map_err(|error| get_invalid_input_err(&format!("{path}: {error}")))?;
    read(py, reader, &text)
}

/// The text of a path given as a str or a path-like object.
fn get_path(path: &Bound<'_, PyAny>) -> PyResult<String> {
    let os = path.py().import("os")?;
    let text = os.call_method1("fspath", (path,))?;
    let Ok(text) = text.cast::<PyString>() else {
        return Err(PyTypeError::new_err("'path' must be a str or a path"));
    };
    Ok(text.to_string())
}

/// The reader for a file, by its extension.
fn get_reader<T>(
    path: &str,
    from_json: fn(&str) -> Result<T>,
    from_yaml: Option<fn(&str) -> Result<T>>,
) -> PyResult<fn(&str) -> Result<T>> {
    let extension = Path::new(path).extension().unwrap_or_default();
    let extension = extension.to_str().unwrap_or("").to_ascii_lowercase();
    Ok(match (extension.as_str(), from_yaml) {
        ("json", _) => from_json,
        ("yaml" | "yml", Some(from_yaml)) => from_yaml,
        _ => {
            let formats = if from_yaml.is_some() {
                ".json, .yaml or .yml"
            } else {
                ".json"
            };
            return Err(get_invalid_input_err(&format!(
                "{path}: the file must end in {formats}"
            )));
        }
    })
}

/// Reads JSON of a type that has no reader of its own.
fn from_json<T: DeserializeOwned>(text: &str, what: &str) -> Result<T> {
    serde_json::from_str(text)
        .map_err(|error| Error::new(ErrorKind::InvalidInput, format!("not {what}: {error}")))
}

/// What is written of a value, with the fields that are null left out and -0.0 as 0.0.
fn get_canonical<T: Serialize>(value: &T) -> Value {
    canonicalize(serde_json::to_value(value).unwrap_or(Value::Null))
}

/// JSON without the object fields that are null, and with -0.0 as 0.0, at every depth.
fn canonicalize(value: Value) -> Value {
    match value {
        Value::Object(map) => (map.into_iter())
            .filter(|(_, value)| !value.is_null())
            .map(|(key, value)| (key, canonicalize(value)))
            .collect(),
        Value::Array(values) => values.into_iter().map(canonicalize).collect(),
        Value::Number(number) if number.as_f64() == Some(0.0) && number.is_f64() => {
            Value::from(0.0)
        }
        value => value,
    }
}

fn get_canonical_hash<T: Serialize>(value: &T) -> u64 {
    let mut state = DefaultHasher::new();
    get_canonical(value).to_string().hash(&mut state);
    state.finish()
}

/// Makes a class that holds a document of a Rust type, and its readers.
macro_rules! document {
    (
        $(#[$attribute:meta])*
        $class:ident($rust:ident) in $module:literal,
        json = $json:expr, nan = $nan:literal $(, yaml = $yaml:expr)?,
        { $($extra:tt)* }
    ) => {
        $(#[$attribute])*
        #[pyclass(module = $module, frozen)]
        pub(crate) struct $class {
            pub(crate) inner: $rust,
        }

        #[pymethods]
        impl $class {
            /// Reads a dict of plain values, as `to_dict` gives them.
            #[classmethod]
            fn from_dict(
                _class: &Bound<'_, PyType>,
                py: Python<'_>,
                data: &Bound<'_, PyAny>,
            ) -> PyResult<Self> {
                let text = get_json(data, stringify!($class), $nan)?;
                read(py, $json, &text).map(|inner| Self { inner })
            }

            /// Reads JSON text.
            #[classmethod]
            fn from_json(_class: &Bound<'_, PyType>, py: Python<'_>, text: &str) -> PyResult<Self> {
                read(py, $json, text).map(|inner| Self { inner })
            }

            $(
                /// Reads YAML text.
                #[classmethod]
                fn from_yaml(
                    _class: &Bound<'_, PyType>,
                    py: Python<'_>,
                    text: &str,
                ) -> PyResult<Self> {
                    read(py, $yaml, text).map(|inner| Self { inner })
                }
            )?

            /// Reads a file by its extension.
            #[classmethod]
            fn from_file(_class: &Bound<'_, PyType>, path: &Bound<'_, PyAny>) -> PyResult<Self> {
                // None, unless the class was given a reader of YAML.
                let from_yaml: Option<fn(&str) -> Result<$rust>> = None $(.or(Some($yaml)))?;
                read_file(path, $json, from_yaml).map(|inner| Self { inner })
            }

            /// Its plain values: dicts, lists, numbers and text.
            fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
                Ok(pythonize(py, &self.inner)?)
            }

            /// JSON text, which `from_json` reads.
            fn to_json(&self) -> PyResult<String> {
                serde_json::to_string(&self.inner)
                    .map_err(|error| get_invalid_input_err(&error.to_string()))
            }

            fn __eq__(&self, other: &Bound<'_, Self>) -> bool {
                get_canonical(&self.inner) == get_canonical(&other.get().inner)
            }

            fn __hash__(&self) -> u64 {
                get_canonical_hash(&self.inner)
            }

            fn __repr__(&self) -> String {
                format!("<{}>", stringify!($class))
            }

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

fn from_instructions_json(text: &str) -> Result<RustClusterInstructions> {
    from_json(text, "a cluster's instructions")
}

fn from_operation_json(text: &str) -> Result<RustTimedOperation> {
    from_json(text, "a timed operation")
}

document!(
    /// A qblox-scheduler hardware configuration.
    HardwareConfig(RustHardwareConfig) in "qrace.control.qblox",
    json = RustHardwareConfig::from_json, nan = false, yaml = RustHardwareConfig::from_yaml,
    {}
);

document!(
    /// A qblox-scheduler device configuration: the qubits and what it takes to do a gate on each.
    DeviceConfig(QuantumDevice) in "qrace.control",
    json = QuantumDevice::from_json, nan = true, yaml = QuantumDevice::from_yaml,
    {
        /// A device of no qubits, which compiles a schedule of pulses alone.
        #[new]
        #[pyo3(signature = (*, name=None, scheduling_strategy=None))]
        fn new(
            name: Option<&Bound<'_, PyAny>>,
            scheduling_strategy: Option<&Bound<'_, PyAny>>,
        ) -> PyResult<Self> {
            let name = get_optional_argument(name, "name")?;
            let strategy = get_optional_argument(scheduling_strategy, "scheduling_strategy")?;
            Ok(Self {
                inner: QuantumDevice {
                    name: name.unwrap_or_default(),
                    elements: BTreeMap::new(),
                    edges: BTreeMap::new(),
                    cfg_sched_repetitions: None,
                    keep_original_schedule: None,
                    program_rules: None,
                    hardware_config: None,
                    scheduling_strategy: strategy.unwrap_or_default(),
                },
            })
        }

        #[getter]
        fn name(&self) -> &str {
            &self.inner.name
        }

        #[getter]
        fn scheduling_strategy<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
            self.inner.scheduling_strategy.to_object(py)
        }

        /// The names of its qubits.
        #[getter]
        fn elements(&self) -> Vec<String> {
            self.inner.elements.keys().cloned().collect()
        }
    }
);

/// A `cal`, or one use of a `defcal`, of a converted program, and how long its frames are
/// busy.
#[pyclass(module = "qrace.control", frozen, eq)]
#[derive(Clone, PartialEq)]
pub(crate) struct CalibrationBlock {
    inner: qrace_control::schedule::CalibrationBlock,
}

#[pymethods]
impl CalibrationBlock {
    /// The gate, `measure` or `reset` that the `defcal` is for; None for a `cal`.
    #[getter]
    fn gate(&self) -> Option<&str> {
        self.inner.gate.as_deref()
    }

    /// The device elements the `defcal` is used on; empty for a `cal`.
    #[getter]
    fn qubits(&self) -> Vec<String> {
        self.inner.qubits.clone()
    }

    /// Seconds its longest frame takes, without what aligning to a grid adds.
    #[getter]
    fn duration(&self) -> f64 {
        self.inner.duration
    }

    /// The frames it names in what it does, each once; also those that it only waits on.
    #[getter]
    fn frames(&self) -> Vec<String> {
        self.inner.frames.clone()
    }

    fn __repr__(&self) -> String {
        format!(
            "CalibrationBlock(gate={:?}, qubits={:?}, duration={:?}, frames={:?})",
            self.inner.gate, self.inner.qubits, self.inner.duration, self.inner.frames
        )
    }
}

document!(
    /// A schedule of gates and pulse-level operations, without times.
    Schedule(RustSchedule) in "qrace.control",
    json = RustSchedule::from_json, nan = false,
    {
        #[getter]
        fn name(&self) -> &str {
            &self.inner.name
        }

        /// How many times the whole schedule is run.
        #[getter]
        fn repetitions(&self) -> u32 {
            self.inner.repetitions
        }

        /// The bit each numbered acquisition of a converted program is for, by its label, in
        /// the order of the program; None for a measurement it keeps nowhere. Empty unless
        /// the device's `program_rules.acquisitions` is `numbered`.
        #[getter]
        fn acquisitions<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
            let acquisitions = PyDict::new(py);
            for acquisition in &self.inner.acquisitions {
                acquisitions.set_item(&acquisition.label, &acquisition.bit)?;
            }
            Ok(acquisitions)
        }

        /// The calibrations of a program converted for a device with `program_rules`, in
        /// the order of the program: each `cal`, and each use of a `defcal`.
        #[getter]
        fn calibration_blocks(&self) -> Vec<CalibrationBlock> {
            let blocks = self.inner.calibration_blocks.iter();
            blocks
                .map(|inner| CalibrationBlock {
                    inner: inner.clone(),
                })
                .collect()
        }

        /// The bits that a converted program assigns to other than by measurement, as `c` or
        /// `c[1]`, with aliases resolved.
        #[getter]
        fn assigned_bits(&self) -> Vec<String> {
            self.inner.assigned_bits.clone()
        }

        /// The bits that a converted program declares with a value that is not measured.
        #[getter]
        fn initialized_bits(&self) -> Vec<String> {
            self.inner.initialized_bits.clone()
        }

        /// A copy that is run `repetitions` times.
        fn with_repetitions(&self, repetitions: &Bound<'_, PyAny>) -> PyResult<Self> {
            let mut inner = self.inner.clone();
            inner.repetitions = get_argument(repetitions, "repetitions")?;
            inner.check().map_err(|error| to_py_err(&error))?;
            Ok(Self { inner })
        }
    }
);

document!(
    /// What to play and acquire, and when. It names no instrument.
    TimedSchedule(RustTimedSchedule) in "qrace.control.qblox",
    json = RustTimedSchedule::from_json, nan = false,
    {
        #[getter]
        fn name(&self) -> &str {
            &self.inner.name
        }

        /// How many times the whole schedule is run.
        #[getter]
        fn repetitions(&self) -> u32 {
            self.inner.repetitions
        }

        /// The frequency, in hertz, of each clock an operation is on.
        #[getter]
        fn clocks(&self) -> BTreeMap<String, f64> {
            self.inner.clocks.clone()
        }

        /// Seconds from the start of a repetition until its last operation ends.
        #[getter]
        fn duration(&self) -> f64 {
            let mut duration = 0.0;
            for timed in &self.inner.operations {
                let end = timed.time + get_duration(&timed.operation);
                duration = f64::max(duration, end);
            }
            duration
        }

        /// Its operations, in the order it has them; made on each access.
        #[getter]
        fn operations(&self) -> Vec<TimedOperation> {
            (self.inner.operations.iter())
                .map(|inner| TimedOperation {
                    inner: inner.clone(),
                })
                .collect()
        }

        /// The operations that are not made of others: those of a `ConditionalOperation`,
        /// and those of the first pass of a `LoopOperation`, in its place.
        #[getter]
        fn leaf_operations(&self) -> Vec<TimedOperation> {
            (self.inner.get_leaf_operations().into_iter())
                .map(|inner| TimedOperation {
                    inner: inner.clone(),
                })
                .collect()
        }

        /// A copy that is run `repetitions` times.
        fn with_repetitions(&self, repetitions: &Bound<'_, PyAny>) -> PyResult<Self> {
            let mut inner = self.inner.clone();
            inner.repetitions = get_argument(repetitions, "repetitions")?;
            check_timed_schedule(&inner).map_err(|error| to_py_err(&error))?;
            Ok(Self { inner })
        }
    }
);

document!(
    /// An operation of a timed schedule, and when it starts.
    TimedOperation(RustTimedOperation) in "qrace.control.qblox",
    json = from_operation_json, nan = false,
    {
        /// Seconds from the start of a repetition.
        #[getter]
        fn time(&self) -> f64 {
            self.inner.time
        }

        /// Seconds it lasts; 0 for one that happens at an instant.
        #[getter]
        fn duration(&self) -> f64 {
            get_duration(&self.inner.operation)
        }

        /// What is done, as a class of `qrace.control.operations`: a `SquarePulse`, an
        /// `IQIntegration`, and so on. One made of others, a `LoopOperation` or a
        /// `ConditionalOperation`, is refused: see `TimedSchedule.leaf_operations`.
        #[getter]
        fn operation<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
            self.inner.operation.to_object(py)
        }
    }
);

document!(
    /// What one cluster is set up and run with.
    ClusterInstructions(RustClusterInstructions) in "qrace.control.qblox",
    json = from_instructions_json, nan = false,
    {
        /// How many times the schedule is run.
        #[getter]
        fn repetitions(&self) -> u32 {
            self.inner.repetitions
        }
    }
);

/// Everything needed to run a schedule: each cluster's instructions, and the settings of the
/// instruments qrace-control does not drive.
#[pyclass(module = "qrace.control.qblox", frozen)]
pub(crate) struct CompiledInstructions {
    // `Py` holds a Python object, so that `clusters` gives the same ones each time.
    clusters: BTreeMap<String, Py<ClusterInstructions>>,
    generic: BTreeMap<String, f64>,
}

impl CompiledInstructions {
    pub(crate) fn new(py: Python<'_>, compiled: RustCompiled) -> PyResult<Self> {
        let mut clusters = BTreeMap::new();
        for (name, inner) in compiled.clusters {
            clusters.insert(name, Py::new(py, ClusterInstructions { inner })?);
        }
        Ok(Self {
            clusters,
            generic: compiled.generic,
        })
    }

    fn read(py: Python<'_>, text: &str) -> PyResult<Self> {
        let compiled = read(py, |text| from_json(text, "compiled instructions"), text)?;
        Self::new(py, compiled)
    }

    /// What it writes: each cluster's instructions by name, and `generic` if it is not empty.
    fn get_value(&self, py: Python<'_>) -> Value {
        let mut map: serde_json::Map<String, Value> = (self.clusters.iter())
            .map(|(name, cluster)| (name.clone(), get_canonical(&cluster.bind(py).get().inner)))
            .collect();
        if !self.generic.is_empty() {
            map.insert("generic".to_owned(), get_canonical(&self.generic));
        }
        Value::Object(map)
    }
}

#[pymethods]
impl CompiledInstructions {
    /// Reads a dict of plain values, as `to_dict` gives them.
    #[classmethod]
    fn from_dict(_class: &Bound<'_, PyType>, data: &Bound<'_, PyAny>) -> PyResult<Self> {
        let text = get_json(data, "CompiledInstructions", false)?;
        Self::read(data.py(), &text)
    }

    /// Reads JSON text.
    #[classmethod]
    fn from_json(_class: &Bound<'_, PyType>, py: Python<'_>, text: &str) -> PyResult<Self> {
        Self::read(py, text)
    }

    /// Reads a file of JSON.
    #[classmethod]
    fn from_file(_class: &Bound<'_, PyType>, path: &Bound<'_, PyAny>) -> PyResult<Self> {
        let compiled = read_file(path, |text| from_json(text, "compiled instructions"), None)?;
        Self::new(path.py(), compiled)
    }

    /// Each cluster's instructions, by the cluster's name.
    #[getter]
    fn clusters<'py>(&self, py: Python<'py>) -> BTreeMap<String, Bound<'py, ClusterInstructions>> {
        (self.clusters.iter())
            .map(|(name, cluster)| (name.clone(), cluster.bind(py).clone()))
            .collect()
    }

    /// What to set the local oscillators outside the clusters to, which qrace-control does not
    /// drive: by the name of the oscillator, a dot, and what is set, such as `lo0.frequency`.
    #[getter]
    fn generic(&self) -> BTreeMap<String, f64> {
        self.generic.clone()
    }

    /// Its plain values: each cluster's instructions by name, and `generic` if it is not empty.
    fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let dict = PyDict::new(py);
        for (name, cluster) in &self.clusters {
            dict.set_item(name, pythonize(py, &cluster.bind(py).get().inner)?)?;
        }
        if !self.generic.is_empty() {
            dict.set_item("generic", &self.generic)?;
        }
        Ok(dict)
    }

    /// JSON text, which `from_json` reads.
    fn to_json(&self, py: Python<'_>) -> String {
        let mut map = serde_json::Map::new();
        for (name, cluster) in &self.clusters {
            let value = serde_json::to_value(&cluster.bind(py).get().inner);
            map.insert(name.clone(), value.unwrap_or(Value::Null));
        }
        if !self.generic.is_empty() {
            let value = serde_json::to_value(&self.generic);
            map.insert("generic".to_owned(), value.unwrap_or(Value::Null));
        }
        Value::Object(map).to_string()
    }

    fn __eq__(&self, py: Python<'_>, other: &Bound<'_, Self>) -> bool {
        self.get_value(py) == other.get().get_value(py)
    }

    fn __hash__(&self, py: Python<'_>) -> u64 {
        let mut state = DefaultHasher::new();
        self.get_value(py).to_string().hash(&mut state);
        state.finish()
    }

    fn __repr__(&self) -> String {
        let names: Vec<&str> = self.clusters.keys().map(String::as_str).collect();
        format!("<CompiledInstructions of {}>", names.join(", "))
    }

    fn __reduce__<'py>(
        slf: &Bound<'py, Self>,
    ) -> PyResult<(Bound<'py, PyAny>, Bound<'py, PyTuple>)> {
        let reader = slf.get_type().getattr("from_json")?;
        Ok((
            reader,
            PyTuple::new(slf.py(), [slf.get().to_json(slf.py())])?,
        ))
    }
}
