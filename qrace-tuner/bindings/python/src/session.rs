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

//! A calibration session, opened with the configurations' own classes and checked here.

use std::collections::BTreeMap;
use std::panic::resume_unwind;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::{self, ThreadId};
use std::time::Duration;

use pyo3::prelude::*;
use qrace_control::qblox::HardwareConfig as RustHardwareConfig;
use qrace_tuner::{
    Error, NodeConfig as RustNodeConfig, NodeRun, Progress, Session as RustSession, SessionConfig,
    Stopper,
};

use crate::documents::{DeviceConfig, DeviceState, Limits, NodeConfig, SpiConfig};
use crate::error::{get_invalid_input_err, get_type_err, to_py_err};
use crate::runs::{to_py_event, to_py_run, to_py_runs};

/// The attribute of an exception a tune raises that holds the runs of the nodes that ended before it.
const RUNS_ATTRIBUTE: &str = "_runs";

/// The longest timeout, in seconds: what a `Duration` holds, well past any wait.
const MAX_TIMEOUT: f64 = 1e12;

/// How often a thread waiting on a call checks for signals.
const SIGNAL_CHECK_PERIOD: Duration = Duration::from_millis(50);

/// A calibration session: the device state, and the clusters it opened.
#[pyclass(frozen, module = "qrace_tuner._native")]
pub(crate) struct Session {
    // A `Mutex` lets one call at a time use the session, whichever thread makes it; `None` once closed.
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
        limits=None,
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
        limits: Option<&Bound<'_, Limits>>,
    ) -> PyResult<Self> {
        let nodes = match node_config {
            Some(config) => config.get().inner.clone(),
            None => RustNodeConfig::default(),
        };
        let config = SessionConfig {
            qubits,
            couplers,
            spi: spi_config.map(|config| config.get().inner.clone()),
            spi_port,
            device: device_config.get().inner.clone(),
            nodes,
            hardware: get_hardware_config(hardware_config)?,
            clusters,
            start: start.map(|state| state.get().inner.clone()),
            output,
            timeout: get_timeout(timeout)?,
            depends_on: depends_on.unwrap_or_default(),
            limits: limits.map(|limits| limits.get().inner.clone()),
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
        let (run, interrupted) =
            run_interruptibly(py, &self.stopper, || -> Result<NodeRun, Error> {
                let mut held = self.hold()?;
                held.get_session()?.run_node(node)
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
        self.run_with_progress(py, Tuning::Target(target.to_owned()), on_progress)
    }

    /// As `tune`, of `nodes` in the order given, each for every qubit or coupler, whatever they depend on.
    #[pyo3(signature = (nodes, on_progress=None))]
    fn run_nodes(
        &self,
        py: Python<'_>,
        nodes: Vec<String>,
        on_progress: Option<Py<PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        self.run_with_progress(py, Tuning::Nodes(nodes), on_progress)
    }

    /// Asks a tune to stop before its next node, and a coupler node before its next current. It may be
    /// called from any thread, and from a progress callback.
    fn stop(&self) {
        self.stopper.stop();
    }

    /// A copy of each element's values and statuses, as calibrated so far.
    fn get_device_state(&self, py: Python<'_>) -> PyResult<DeviceState> {
        let state: Result<_, Error> = py.detach(|| {
            let mut held = self.hold()?;
            Ok(held.get_session()?.get_state().clone())
        });
        let inner = state.map_err(|error| to_py_err(&error))?;
        Ok(DeviceState { inner })
    }

    /// The device file of the device as calibrated, as OpenPulse.
    fn get_device_file(&self, py: Python<'_>) -> PyResult<String> {
        let file = py.detach(|| -> Result<String, Error> {
            let mut held = self.hold()?;
            held.get_session()?.get_device_file()
        });
        file.map_err(|error| to_py_err(&error))
    }

    /// Closes the session and its connections, once a call in hand returns. A closed session refuses
    /// every call.
    fn close(&self, py: Python<'_>) -> PyResult<()> {
        let closed = py.detach(|| -> Result<(), Error> {
            let mut held = self.hold()?;
            *held.slot = None;
            Ok(())
        });
        closed.map_err(|error| to_py_err(&error))
    }
}

/// qrace-control's own hardware configuration, `qrace.control.qblox.HardwareConfig`, which qrace-control's Python
/// package read and checked. It is another extension's class, so what it holds crosses as the JSON it
/// writes, and is read again here as qrace-control reads it.
fn get_hardware_config(value: &Bound<'_, PyAny>) -> PyResult<RustHardwareConfig> {
    let class = value
        .py()
        .import("qrace.control.qblox")?
        .getattr("HardwareConfig")?;
    if !value.is_instance(&class)? {
        return Err(get_type_err(
            "'hardware_config'",
            "a qrace.control.qblox.HardwareConfig",
            value,
        ));
    }
    let json: String = value.call_method0("to_json")?.extract()?;
    RustHardwareConfig::from_json(&json).map_err(|error| get_invalid_input_err(error.to_string()))
}

/// The timeout of a session, the default if none is given.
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

/// Runs `action` on a thread of its own while this one waits for it with the GIL released, checking for
/// signals: an interrupt stops the session, before its next node or a coupler's next current, and is given
/// back with what `action` gave once it returns.
// `T: Send` and `+ Send`: the action and what it gives move between the two threads.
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

impl Session {
    /// Runs a tune, telling `on_progress` of each node, and gives each node's run, or the error with
    /// the runs of the nodes that ended before it.
    fn run_with_progress(
        &self,
        py: Python<'_>,
        tuning: Tuning,
        on_progress: Option<Py<PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let mut report = ProgressReport {
            on_progress,
            runs: Vec::new(),
            raised: None,
        };
        let (result, interrupted) =
            run_interruptibly(py, &self.stopper, || self.run_tuning(&tuning, &mut report));
        report.finish(py, result, interrupted)
    }

    /// Takes the session for one call: a call from another thread waits, and one from the thread in
    /// a call, as from a progress callback, is refused. The `'_` ties what is given to this session,
    /// which it borrows.
    fn hold(&self) -> Result<HeldSession<'_>, Error> {
        let thread = thread::current().id();
        if *lock(&self.holder) == Some(thread) {
            return Err(Error::invalid_input(
                "the session is in a call on this thread, such as a tune whose progress called back: \
                 call it after the call returns",
            ));
        }
        let slot = lock(&self.session);
        *lock(&self.holder) = Some(thread);
        Ok(HeldSession {
            slot,
            holder: &self.holder,
        })
    }

    /// Runs what `tuning` names on the session, keeping each node's progress in `report`.
    fn run_tuning(
        &self,
        tuning: &Tuning,
        report: &mut ProgressReport,
    ) -> Result<Vec<(String, NodeRun)>, Error> {
        let mut held = self.hold()?;
        let session = held.get_session()?;
        let record = |progress: Progress<'_>| report.record(progress, &self.stopper);
        match tuning {
            Tuning::Target(target) => session.tune_with(target, record),
            Tuning::Nodes(nodes) => {
                let nodes: Vec<&str> = nodes.iter().map(String::as_str).collect();
                session.run_nodes_with(&nodes, record)
            }
        }
    }
}

/// What a tune runs.
enum Tuning {
    /// A node and the nodes it depends on.
    Target(String),
    /// The nodes given, in their order.
    Nodes(Vec<String>),
}

/// What the progress of a tune leaves behind: the runs it reported, and what `on_progress` raised.
struct ProgressReport {
    on_progress: Option<Py<PyAny>>,
    runs: Vec<(String, NodeRun)>,
    raised: Option<PyErr>,
}

impl ProgressReport {
    /// Keeps the run of a node that ended, and tells `on_progress`. An exception it raises stops the
    /// tune, and it is not called again.
    fn record(&mut self, progress: Progress<'_>, stopper: &Stopper) {
        if let Progress::Finished { node, run } = &progress {
            self.runs.push((node.to_string(), (*run).clone()));
        }
        let Some(on_progress) = &self.on_progress else {
            return;
        };
        if self.raised.is_some() {
            return;
        }
        if let Err(error) = call_on_progress(on_progress, progress) {
            self.raised = Some(error);
            stopper.stop();
        }
    }

    /// The runs of a tune that succeeded, or else the exception to raise, which holds the runs. An
    /// interrupt comes before what `on_progress` raised, and that before the tune's own error.
    fn finish(
        self,
        py: Python<'_>,
        result: Result<Vec<(String, NodeRun)>, Error>,
        interrupted: Option<PyErr>,
    ) -> PyResult<Py<PyAny>> {
        let error = match (interrupted, self.raised, result) {
            (None, None, Ok(_)) => return to_py_runs(py, &self.runs),
            (Some(error), _, _) | (None, Some(error), _) => error,
            (None, None, Err(error)) => to_py_err(&error),
        };
        // An exception that takes no attribute is raised without the runs.
        let _ = error
            .value(py)
            .setattr(RUNS_ATTRIBUTE, to_py_runs(py, &self.runs)?);
        Err(error)
    }
}

/// The session, held for one call. Dropping it lets the next call in.
// `'a` is how long the `Session` it was taken from is borrowed: this cannot outlive it.
struct HeldSession<'a> {
    // The guard of the `Mutex`: the lock is let go of when this is dropped, as at the end of a `with`.
    slot: MutexGuard<'a, Option<RustSession>>,
    holder: &'a Mutex<Option<ThreadId>>,
}

impl HeldSession<'_> {
    /// The session, refused once it is closed.
    fn get_session(&mut self) -> Result<&mut RustSession, Error> {
        match self.slot.as_mut() {
            Some(session) => Ok(session),
            None => Err(Error::invalid_input("the session is closed")),
        }
    }
}

// `Drop` runs however the call ends, and before the lock in `slot` is let go of.
impl Drop for HeldSession<'_> {
    /// Forgets the thread in the call.
    fn drop(&mut self) {
        *lock(self.holder) = None;
    }
}

/// Calls `on_progress` with the start or the end of a node.
fn call_on_progress(on_progress: &Py<PyAny>, progress: Progress<'_>) -> PyResult<()> {
    Python::attach(|py| {
        let event = to_py_event(py, progress)?;
        on_progress.call1(py, (event,))?;
        Ok(())
    })
}

/// Locks a mutex, even one that a thread panicked while holding.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
