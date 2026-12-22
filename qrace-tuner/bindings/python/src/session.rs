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

//! A calibration session, opened with the configurations' own classes and checked here.

use std::collections::BTreeMap;
use std::panic::resume_unwind;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::{self, ThreadId};
use std::time::Duration;

use pyo3::prelude::*;
use rfqontrol::qblox::HardwareConfig as RustHardwareConfig;
use rfqontrol_tuner::{Error, NodeRun, Progress, Session as RustSession, SessionConfig, Stopper};

use crate::documents::{DeviceConfig, DeviceState, NodeConfig, SpiConfig};
use crate::enums::get_event;
use crate::error::{get_invalid_input_err, get_type_err, to_py_err};
use crate::runs::{to_py_parts, to_py_run, to_py_runs};

/// The attribute of an exception a tune raises that holds the runs of the nodes that ended before it.
const RUNS_ATTRIBUTE: &str = "_runs";

/// The longest timeout, in seconds: what a `Duration` holds, well past any wait.
const MAX_TIMEOUT: f64 = 1e12;

/// A calibration session: the device state, and the clusters it opened.
#[pyclass(frozen, module = "rfqontrol_tuner._native")]
pub(crate) struct Session {
    session: Mutex<Option<RustSession>>,
    stopper: Stopper,
    /// The thread in a call on the session, so that a call it makes again, from a progress callback, is
    /// refused rather than waiting on itself.
    holder: Mutex<Option<ThreadId>>,
}

#[pymethods]
impl Session {
    /// Checks the configuration, connects to each cluster, and opens a session.
    #[staticmethod]
    #[pyo3(signature = (
        *, qubits, device_config, hardware_config, clusters, couplers=Vec::new(), node_config=None,
        spi_config=None, spi_port=None, start=None, output=None, timeout=None, depends_on=None,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn open(
        py: Python<'_>,
        qubits: Vec<String>,
        device_config: &Bound<'_, DeviceConfig>,
        hardware_config: &Bound<'_, PyAny>,
        clusters: BTreeMap<String, String>,
        couplers: Vec<String>,
        node_config: Option<&Bound<'_, NodeConfig>>,
        spi_config: Option<&Bound<'_, SpiConfig>>,
        spi_port: Option<String>,
        start: Option<&Bound<'_, DeviceState>>,
        output: Option<PathBuf>,
        timeout: Option<f64>,
        depends_on: Option<BTreeMap<String, Vec<String>>>,
    ) -> PyResult<Self> {
        let config = SessionConfig {
            qubits,
            couplers,
            spi: spi_config.map(|config| config.get().inner.clone()),
            spi_port,
            device: device_config.get().inner.clone(),
            nodes: (node_config.map(|config| config.get().inner.clone())).unwrap_or_default(),
            hardware: get_hardware_config(hardware_config)?,
            clusters,
            start: start.map(|state| state.get().inner.clone()),
            output,
            timeout: get_timeout(timeout)?,
            depends_on: depends_on.unwrap_or_default(),
        };
        let session = py
            .detach(|| RustSession::open(config))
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

    /// Each node's run, `[(node, fits, dataset)]`. `on_progress` is called with `(Event.STARTED, node,
    /// elements)` and `(Event.FINISHED, node, fits, dataset)`. An exception it raises, or an interrupt,
    /// stops the tune; the exception raised holds the runs of the nodes that ended before it.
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

    /// The device state.
    fn get_device_state(&self, py: Python<'_>) -> PyResult<DeviceState> {
        py.detach(|| self.with_session(|session| Ok(session.get_state().clone())))
            .map(|inner| DeviceState { inner })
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

/// rfqontrol's own hardware configuration, `rfqontrol.qblox.HardwareConfig`, which rfqontrol's Python
/// package read and checked. It is another extension's class, so what it holds crosses as the JSON it
/// writes, and is read again here as rfqontrol reads it.
fn get_hardware_config(value: &Bound<'_, PyAny>) -> PyResult<RustHardwareConfig> {
    let class = value
        .py()
        .import("rfqontrol.qblox")?
        .getattr("HardwareConfig")?;
    if !value.is_instance(&class)? {
        return Err(get_type_err(
            "'hardware_config'",
            "an rfqontrol.qblox.HardwareConfig",
            value,
        ));
    }
    let json: String = value.call_method0("to_json")?.extract()?;
    RustHardwareConfig::from_json(&json).map_err(|error| get_invalid_input_err(error.to_string()))
}

fn get_timeout(seconds: Option<f64>) -> PyResult<Duration> {
    let Some(seconds) = seconds else {
        return Ok(SessionConfig::DEFAULT_TIMEOUT);
    };
    if !(seconds.is_finite() && seconds > 0.0 && seconds <= MAX_TIMEOUT) {
        return Err(get_invalid_input_err(format!(
            "the timeout is {seconds} s, not a number of seconds above 0"
        )));
    }
    Ok(Duration::from_secs_f64(seconds))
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
                                (get_event(py, true)?, node, elements.to_vec())
                                    .into_pyobject(py)?
                                    .into_any()
                            }
                            Progress::Finished { node, run } => {
                                let (fits, dataset) = to_py_parts(py, run)?;
                                (get_event(py, false)?, node, fits, dataset)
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
const SIGNAL_CHECK_PERIOD: Duration = Duration::from_millis(50);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
