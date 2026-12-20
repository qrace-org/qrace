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

//! The native module of rfqontrol-tuner's Python wrapper. Structured values cross as JSON text, which
//! the package's Python turns into its own values and numpy arrays.

use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::{self, ThreadId};

use pyo3::create_exception;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use rfqontrol_tuner::fit::dataset::{self, Dataset, Values};
use rfqontrol_tuner::{
    Error, ErrorKind, Fits, NodeRun, Progress, Session as RustSession, SessionConfig, Stopper,
    nodes,
};
use rfqontrol_twin::{Emulators, Options, Twin as RustTwin};
use serde_json::{Value, json};

create_exception!(
    rfqontrol_tuner,
    TunerError,
    PyException,
    "Raised by every failing call. `kind` is one of 'connection', 'timeout', 'protocol', 'instrument', \
     'unsupported', 'invalid_input', 'stopped', 'io', 'analysis_failed' and 'internal'."
);

/// A calibration session: the device state, and the clusters it opened.
#[pyclass(frozen, module = "rfqontrol_tuner._native")]
struct Session {
    session: Mutex<Option<RustSession>>,
    stopper: Stopper,
    /// The thread in a call on the session, so that a call it makes again, from a progress callback, is
    /// refused rather than waiting on itself.
    holder: Mutex<Option<ThreadId>>,
}

#[pymethods]
impl Session {
    #[staticmethod]
    fn open(py: Python<'_>, session_json: &str) -> PyResult<Self> {
        let session = py
            .detach(|| RustSession::open(SessionConfig::from_json(session_json)?))
            .map_err(|error| to_py_err(&error))?;
        Ok(Self {
            stopper: session.get_stopper(),
            session: Mutex::new(Some(session)),
            holder: Mutex::new(None),
        })
    }

    /// `{"fits": ..., "dataset": ...}` of one node's run, the fits as the C ABI gives them.
    fn run_node(&self, py: Python<'_>, node: &str) -> PyResult<String> {
        let run = py
            .detach(|| self.with_session(|session| session.run_node(node)))
            .map_err(|error| to_py_err(&error))?;
        Ok(get_run_json(&run).to_string())
    }

    /// Each node's run, `[{"node": ..., "fits": ..., "dataset": ...}]`. `on_progress` is called with each
    /// event's JSON, as the C ABI's; an exception it raises, or an interrupt, stops the tune and is raised.
    #[pyo3(signature = (target, on_progress=None))]
    fn tune(
        &self,
        py: Python<'_>,
        target: &str,
        on_progress: Option<Py<PyAny>>,
    ) -> PyResult<String> {
        let mut raised: Option<PyErr> = None;
        let runs = py.detach(|| {
            self.with_session(|session| {
                session.tune_with(target, |progress| {
                    if raised.is_some() {
                        return;
                    }
                    let event = match progress {
                        Progress::Started { node, elements } => {
                            json!({"event": "started", "node": node, "elements": elements})
                        }
                        Progress::Finished { node, run } => {
                            let mut event = get_run_json(run);
                            event["event"] = json!("finished");
                            event["node"] = json!(node);
                            event
                        }
                    };
                    let result = Python::attach(|py| {
                        py.check_signals()?;
                        match &on_progress {
                            Some(on_progress) => {
                                on_progress.call1(py, (event.to_string(),)).map(drop)
                            }
                            None => Ok(()),
                        }
                    });
                    if let Err(error) = result {
                        raised = Some(error);
                        self.stopper.stop();
                    }
                })
            })
        });
        if let Some(error) = raised {
            return Err(error);
        }
        let runs = runs.map_err(|error| to_py_err(&error))?;
        let runs: Vec<Value> = (runs.iter())
            .map(|(node, run)| {
                let mut entry = get_run_json(run);
                entry["node"] = json!(node);
                entry
            })
            .collect();
        Ok(Value::Array(runs).to_string())
    }

    /// Asks a tune to stop before its next node, and a coupler node before its next current. It may be
    /// called from any thread, and from a progress callback.
    fn stop(&self) {
        self.stopper.stop();
    }

    /// The device state as tergite-tuner's `results.json`.
    fn get_results(&self, py: Python<'_>) -> PyResult<String> {
        py.detach(|| self.with_session(|session| Ok(session.get_state().to_json())))
            .map_err(|error| to_py_err(&error))
    }

    /// The device file of the device as calibrated, as OpenPulse.
    fn get_device_file(&self, py: Python<'_>) -> PyResult<String> {
        py.detach(|| self.with_session(|session| session.get_device_file()))
            .map_err(|error| to_py_err(&error))
    }

    /// Closes the session and its connections. A closed session refuses every call.
    fn close(&self, py: Python<'_>) -> PyResult<()> {
        py.detach(|| {
            self.with_slot(|slot| {
                *slot = None;
                Ok(())
            })
        })
        .map_err(|error| to_py_err(&error))
    }
}

impl Session {
    fn with_session<T>(
        &self,
        action: impl FnOnce(&mut RustSession) -> Result<T, Error>,
    ) -> Result<T, Error> {
        self.with_slot(|slot| match slot {
            Some(session) => action(session),
            None => Err(Error::invalid_input("the session is closed")),
        })
    }

    /// The session, for one call at a time: a call from another thread waits, and one from the thread in
    /// a call, as from a progress callback, is refused.
    fn with_slot<T>(
        &self,
        action: impl FnOnce(&mut Option<RustSession>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let thread = thread::current().id();
        if *lock(&self.holder) == Some(thread) {
            return Err(Error::invalid_input(
                "the session is in a call on this thread, such as a tune whose progress called back: \
                 call it after the call returns",
            ));
        }
        let mut session = lock(&self.session);
        *lock(&self.holder) = Some(thread);
        let result = action(&mut session);
        *lock(&self.holder) = None;
        result
    }
}

/// rfqontrol's twin: a chip behind an emulated cluster and SPI racks, which a session connects to as to
/// real instruments.
#[pyclass(frozen, module = "rfqontrol_tuner._native")]
struct Twin {
    emulators: Mutex<Option<Emulators>>,
}

#[pymethods]
impl Twin {
    /// Starts a twin on free local ports. `options_json` is rfqontrol's JSON of a twin's options.
    #[staticmethod]
    #[pyo3(signature = (chip, wiring, options_json=None))]
    fn start(
        py: Python<'_>,
        chip: &str,
        wiring: &str,
        options_json: Option<&str>,
    ) -> PyResult<Self> {
        let options: Options = match options_json {
            Some(text) => serde_json::from_str(text).map_err(|error| {
                to_py_err(&Error::invalid_input(format!(
                    "the options are not those of a twin: {error}"
                )))
            })?,
            None => Options::default(),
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

    /// `{"cluster": "HOST:PORT", "racks": {name: "socket://HOST:PORT"}}`.
    fn get_addresses(&self) -> PyResult<String> {
        let emulators = lock(&self.emulators);
        let emulators = (emulators.as_ref())
            .ok_or_else(|| to_py_err(&Error::invalid_input("the twin is stopped")))?;
        let (cluster, racks) = emulators.get_addresses();
        Ok(json!({"cluster": cluster, "racks": racks}).to_string())
    }

    /// Stops the twin: its instruments stop listening. Stopping it again does nothing.
    fn stop(&self, py: Python<'_>) {
        py.detach(|| drop(lock(&self.emulators).take()));
    }
}

/// The fits of one element of a recorded dataset, as JSON.
#[pyfunction]
fn analyse(py: Python<'_>, node: &str, dataset_path: &str, element: &str) -> PyResult<String> {
    py.detach(|| {
        let fits = nodes::analyse(node, &dataset::read(Path::new(dataset_path))?, element)?;
        Ok(serde_json::to_string(&fits).unwrap_or_default())
    })
    .map_err(|error: Error| to_py_err(&error))
}

/// The dataset recorded in a folder, as JSON.
#[pyfunction]
fn read_dataset(py: Python<'_>, dataset_path: &str) -> PyResult<String> {
    py.detach(|| Ok(get_dataset_json(&dataset::read(Path::new(dataset_path))?).to_string()))
        .map_err(|error: Error| to_py_err(&error))
}

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("TunerError", module.py().get_type::<TunerError>())?;
    module.add_class::<Session>()?;
    module.add_class::<Twin>()?;
    module.add_function(wrap_pyfunction!(analyse, module)?)?;
    module.add_function(wrap_pyfunction!(read_dataset, module)?)?;
    Ok(())
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn to_py_err(error: &Error) -> PyErr {
    let raised = TunerError::new_err(error.to_string());
    Python::attach(|py| {
        // An exception without its kind is still the right exception.
        let _ = raised.value(py).setattr("kind", get_kind_name(error.kind));
    });
    raised
}

fn get_kind_name(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::Connection => "connection",
        ErrorKind::Timeout => "timeout",
        ErrorKind::Protocol => "protocol",
        ErrorKind::Instrument => "instrument",
        ErrorKind::Unsupported => "unsupported",
        ErrorKind::InvalidInput => "invalid_input",
        ErrorKind::Stopped => "stopped",
        ErrorKind::Io => "io",
        ErrorKind::AnalysisFailed => "analysis_failed",
        #[allow(unreachable_patterns)]
        _ => "internal",
    }
}

fn get_run_json(run: &NodeRun) -> Value {
    let get = |fits: &Result<Fits, Error>| match fits {
        Ok(fits) => json!({"fits": fits}),
        Err(error) => {
            json!({"error": {"kind": get_kind_name(error.kind), "message": error.to_string()}})
        }
    };
    let fits: serde_json::Map<String, Value> = (run.fits.iter())
        .map(|(element, fits)| (element.clone(), get(fits)))
        .collect();
    json!({"fits": fits, "dataset": get_dataset_json(&run.dataset)})
}

fn get_dataset_json(dataset: &Dataset) -> Value {
    let axes: serde_json::Map<String, Value> = (dataset.axes.iter())
        .map(|(name, axis)| {
            let axis = json!({"values": axis.values, "attributes": axis.attributes});
            (name.clone(), axis)
        })
        .collect();
    let variables: serde_json::Map<String, Value> = (dataset.variables.iter())
        .map(|(name, variable)| {
            let mut entry = json!({"axes": variable.axes, "attributes": variable.attributes});
            match &variable.values {
                Values::Real(values) => entry["real"] = json!(values),
                Values::Complex(values) => {
                    entry["real"] = json!(values.iter().map(|value| value.re).collect::<Vec<_>>());
                    entry["imag"] = json!(values.iter().map(|value| value.im).collect::<Vec<_>>());
                }
            }
            (name.clone(), entry)
        })
        .collect();
    json!({"attributes": dataset.attributes, "axes": axes, "variables": variables})
}
