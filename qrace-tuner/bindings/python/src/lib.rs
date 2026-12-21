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

//! The native module of rfqontrol-tuner's Python wrapper. A run crosses as Python tuples, dictionaries and
//! the bytes of its arrays, which the package's Python turns into its own values and numpy arrays.

use std::collections::BTreeMap;
use std::panic::resume_unwind;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::{self, ThreadId};

use pyo3::create_exception;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use rfqontrol_tuner::fit::dataset::{self, Attributes, Dataset, Values};
use rfqontrol_tuner::{
    Error, ErrorKind, Fits, NodeRun, Progress, Session as RustSession, SessionConfig, Stopper,
    nodes,
};
use rfqontrol_twin::{Emulators, Options, Twin as RustTwin};
use serde_json::json;

create_exception!(
    rfqontrol_tuner,
    TunerError,
    PyException,
    "Raised by every failing call. `kind` is one of 'connection', 'timeout', 'protocol', 'instrument', \
     'unsupported', 'invalid_input', 'stopped', 'io', 'analysis_failed' and 'internal'."
);

/// The attribute of an exception a tune raises that holds the runs of the nodes that ended before it.
const RUNS_ATTRIBUTE: &str = "_runs";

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

    /// `(fits, dataset)` of one node's run.
    fn run_node(&self, py: Python<'_>, node: &str) -> PyResult<Py<PyAny>> {
        let (run, interrupted) = run_interruptibly(py, &self.stopper, || {
            self.with_session(|session| session.run_node(node))
        });
        if let Some(interrupted) = interrupted {
            return Err(interrupted);
        }
        let run = run.map_err(|error| to_py_err(&error))?;
        to_py_run(py, &run)
    }

    /// Each node's run, `[(node, fits, dataset)]`. `on_progress` is called with `("started", node,
    /// elements)` and `("finished", node, fits, dataset)`. An exception it raises, or an interrupt, stops
    /// the tune; the exception raised holds the runs of the nodes that ended before it.
    #[pyo3(signature = (target, on_progress=None))]
    fn tune(
        &self,
        py: Python<'_>,
        target: &str,
        on_progress: Option<Py<PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        self.run_with_progress(py, on_progress, |session, report| {
            session.tune_with(target, report)
        })
    }

    /// As `tune`, of `nodes` in the order given, each for every qubit or coupler, whatever they depend on.
    #[pyo3(signature = (nodes, on_progress=None))]
    fn run_nodes(
        &self,
        py: Python<'_>,
        nodes: Vec<String>,
        on_progress: Option<Py<PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let nodes: Vec<&str> = nodes.iter().map(String::as_str).collect();
        self.run_with_progress(py, on_progress, |session, report| {
            session.run_nodes_with(&nodes, report)
        })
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

    /// Closes the session and its connections, once a call in hand returns. A closed session refuses
    /// every call.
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
    /// Runs `start` with a progress callback that tells `on_progress`, and gives the runs it reported, or
    /// the error with the runs of the nodes that ended before it.
    fn run_with_progress(
        &self,
        py: Python<'_>,
        on_progress: Option<Py<PyAny>>,
        start: impl FnOnce(
            &mut RustSession,
            &mut dyn FnMut(Progress<'_>),
        ) -> Result<Vec<(String, NodeRun)>, Error>
        + Send,
    ) -> PyResult<Py<PyAny>> {
        let mut raised: Option<PyErr> = None;
        let mut runs: Vec<(String, NodeRun)> = Vec::new();
        let (result, interrupted) = run_interruptibly(py, &self.stopper, || {
            self.with_session(|session| {
                start(session, &mut |progress| {
                    if let Progress::Finished { node, run } = &progress {
                        runs.push((node.to_string(), (*run).clone()));
                    }
                    let Some(on_progress) = &on_progress else {
                        return;
                    };
                    if raised.is_some() {
                        return;
                    }
                    let result = Python::attach(|py| {
                        let event = match progress {
                            Progress::Started { node, elements } => {
                                ("started", node, elements.to_vec())
                                    .into_pyobject(py)?
                                    .into_any()
                            }
                            Progress::Finished { node, run } => {
                                let (fits, dataset) = to_py_parts(py, run)?;
                                ("finished", node, fits, dataset)
                                    .into_pyobject(py)?
                                    .into_any()
                            }
                        };
                        on_progress.call1(py, (event,)).map(drop)
                    });
                    if let Err(error) = result {
                        raised = Some(error);
                        self.stopper.stop();
                    }
                })
            })
        });
        let error = match (interrupted, raised, result) {
            (None, None, Ok(_)) => return to_py_runs(py, &runs),
            (Some(error), _, _) | (None, Some(error), _) => error,
            (None, None, Err(error)) => to_py_err(&error),
        };
        // An exception that takes no attribute is raised without the runs.
        let _ = error
            .value(py)
            .setattr(RUNS_ATTRIBUTE, to_py_runs(py, &runs)?);
        Err(error)
    }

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
        let _held = Held::new(&self.holder, thread);
        action(&mut session)
    }
}

/// The thread in a call, cleared when the call ends however it ends.
struct Held<'a> {
    holder: &'a Mutex<Option<ThreadId>>,
}

impl<'a> Held<'a> {
    fn new(holder: &'a Mutex<Option<ThreadId>>, thread: ThreadId) -> Self {
        *lock(holder) = Some(thread);
        Self { holder }
    }
}

impl Drop for Held<'_> {
    fn drop(&mut self) {
        *lock(self.holder) = None;
    }
}

/// Runs `action` on a thread of its own while this one waits for it with the GIL released, checking for
/// signals: an interrupt stops the session, before its next node or a coupler's next current, and is given
/// back with what `action` gave once it returns.
fn run_interruptibly<T: Send>(
    py: Python<'_>,
    stopper: &Stopper,
    action: impl FnOnce() -> T + Send,
) -> (T, Option<PyErr>) {
    let waiting = thread::current();
    let mut interrupted = None;
    let result = thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let result = action();
            waiting.unpark();
            result
        });
        while !worker.is_finished() {
            py.detach(|| thread::park_timeout(SIGNAL_CHECK_PERIOD));
            if interrupted.is_none()
                && let Err(error) = py.check_signals()
            {
                stopper.stop();
                interrupted = Some(error);
            }
        }
        worker.join()
    });
    match result {
        Ok(result) => (result, interrupted),
        Err(panic) => resume_unwind(panic),
    }
}

/// How often a thread waiting on a call checks for signals.
const SIGNAL_CHECK_PERIOD: std::time::Duration = std::time::Duration::from_millis(50);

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

/// The fits of one element of a recorded dataset, `{name: (value, error)}`.
#[pyfunction]
fn analyse(py: Python<'_>, node: &str, dataset_path: &str, element: &str) -> PyResult<Py<PyAny>> {
    let fits = py
        .detach(|| nodes::analyse(node, &dataset::read(Path::new(dataset_path))?, element))
        .map_err(|error: Error| to_py_err(&error))?;
    Ok(to_py_fits(&fits).into_pyobject(py)?.into_any().unbind())
}

/// The dataset recorded in a folder.
#[pyfunction]
fn read_dataset(py: Python<'_>, dataset_path: &str) -> PyResult<Py<PyAny>> {
    let dataset = py
        .detach(|| Ok(dataset::read(Path::new(dataset_path))?))
        .map_err(|error: Error| to_py_err(&error))?;
    to_py_dataset(py, &dataset)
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

fn to_py_fits(fits: &Fits) -> BTreeMap<String, (f64, Option<f64>)> {
    (fits.iter())
        .map(|(name, fit)| (name.clone(), (fit.value, fit.error)))
        .collect()
}

/// `[(node, fits, dataset)]`.
fn to_py_runs(py: Python<'_>, runs: &[(String, NodeRun)]) -> PyResult<Py<PyAny>> {
    let runs = (runs.iter())
        .map(|(node, run)| {
            let (fits, dataset) = to_py_parts(py, run)?;
            Ok((node, fits, dataset).into_pyobject(py)?.into_any().unbind())
        })
        .collect::<PyResult<Vec<_>>>()?;
    Ok(runs.into_pyobject(py)?.into_any().unbind())
}

/// `(fits, dataset)`.
fn to_py_run(py: Python<'_>, run: &NodeRun) -> PyResult<Py<PyAny>> {
    Ok(to_py_parts(py, run)?.into_pyobject(py)?.into_any().unbind())
}

/// A run's fits, `{element: ("fits", {name: (value, error)})}` or `{element: ("error", kind, message)}`,
/// and its dataset.
fn to_py_parts(py: Python<'_>, run: &NodeRun) -> PyResult<(Py<PyAny>, Py<PyAny>)> {
    let mut fits = BTreeMap::new();
    for (element, result) in &run.fits {
        let entry = match result {
            Ok(found) => ("fits", to_py_fits(found)).into_pyobject(py)?.into_any(),
            Err(error) => ("error", get_kind_name(error.kind), error.to_string())
                .into_pyobject(py)?
                .into_any(),
        };
        fits.insert(element.clone(), entry);
    }
    let fits = fits.into_pyobject(py)?.into_any().unbind();
    Ok((fits, to_py_dataset(py, &run.dataset)?))
}

/// `(attributes, {axis: (values, attributes)}, {variable: (axes, values, is_complex, attributes)})`: each
/// attributes as JSON, and each values as the bytes of little-endian float64s, complex ones as pairs.
fn to_py_dataset(py: Python<'_>, dataset: &Dataset) -> PyResult<Py<PyAny>> {
    let get_bytes = |values: &mut dyn Iterator<Item = f64>| {
        let bytes: Vec<u8> = values.flat_map(f64::to_le_bytes).collect();
        PyBytes::new(py, &bytes).unbind()
    };
    let axes: BTreeMap<&String, _> = (dataset.axes.iter())
        .map(|(name, axis)| {
            let values = get_bytes(&mut axis.values.iter().copied());
            (name, (values, get_attributes(&axis.attributes)))
        })
        .collect();
    let variables: BTreeMap<&String, _> = (dataset.variables.iter())
        .map(|(name, variable)| {
            let (values, is_complex) = match &variable.values {
                Values::Real(values) => (get_bytes(&mut values.iter().copied()), false),
                Values::Complex(values) => {
                    let parts = values.iter().flat_map(|value| [value.re, value.im]);
                    (get_bytes(&mut parts.into_iter()), true)
                }
            };
            let attributes = get_attributes(&variable.attributes);
            (
                name,
                (variable.axes.clone(), values, is_complex, attributes),
            )
        })
        .collect();
    let dataset = (get_attributes(&dataset.attributes), axes, variables);
    Ok(dataset.into_pyobject(py)?.into_any().unbind())
}

fn get_attributes(attributes: &Attributes) -> String {
    serde_json::to_string(attributes).unwrap_or_default()
}
