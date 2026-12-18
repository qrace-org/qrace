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

//! Qblox clusters from Python.

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use pyo3::prelude::*;
use pythonize::{depythonize, pythonize};
use rfqontrol::Result;
use rfqontrol::qblox::{Cluster as RustCluster, Sequence};

use crate::error::{get_invalid_input_err, to_py_err};

const DEFAULT_TIMEOUT: f64 = 10.0;

/// An open connection to a Qblox cluster.
///
/// Calls from several threads run one at a time. Close it when done, or use it in a `with`
/// statement.
#[pyclass(module = "rfqontrol.qblox")]
pub(crate) struct Cluster {
    cluster: Mutex<Option<RustCluster>>,
}

#[pymethods]
impl Cluster {
    /// Connects to the cluster at `address`: a host, or a `host:port` (the port defaults to
    /// 5025). `timeout`, in seconds (10 by default), bounds the connection attempt and every
    /// later exchange.
    #[staticmethod]
    #[pyo3(signature = (address, timeout=DEFAULT_TIMEOUT))]
    fn connect(py: Python<'_>, address: &str, timeout: f64) -> PyResult<Self> {
        let timeout = get_duration(timeout)?;
        let cluster = py
            .detach(|| RustCluster::connect(address, timeout))
            .map_err(|error| to_py_err(&error))?;
        Ok(Self {
            cluster: Mutex::new(Some(cluster)),
        })
    }

    /// Closes the connection. Closing twice does nothing; any other call after it fails.
    fn close(&self, py: Python<'_>) {
        let cluster = self.lock().take();
        py.detach(|| drop(cluster));
    }

    fn __enter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    #[pyo3(signature = (*_arguments))]
    fn __exit__(&self, py: Python<'_>, _arguments: &Bound<'_, PyAny>) {
        self.close(py);
    }

    /// What the cluster said it is when it was connected to: `manufacturer`, `model`,
    /// `serial`, `firmware_version` and `scpi_version`.
    fn get_identity<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let identity = self.run(py, |cluster| Ok(cluster.get_identity().clone()))?;
        Ok(pythonize(py, &identity)?)
    }

    /// The modules that were in the cluster when it was connected to, by slot.
    fn get_modules<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let modules = self.run(py, |cluster| Ok(cluster.get_modules().clone()))?;
        Ok(pythonize(py, &modules)?)
    }

    /// Empties the cluster's error queue, raising if it held anything.
    fn check_error_queue(&self, py: Python<'_>) -> PyResult<()> {
        self.run(py, RustCluster::check_error_queue)
    }

    /// Replaces the sequence of a sequencer. `sequence` is a dict in the layout of a
    /// qblox-instruments sequence file: `program`, `waveforms`, `weights`, `acquisitions`.
    fn upload_sequence(
        &self,
        py: Python<'_>,
        slot: i64,
        sequencer: i64,
        sequence: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        let sequence: Sequence = depythonize(sequence)
            .map_err(|error| get_invalid_input_err(&format!("not a sequence: {error}")))?;
        self.run(py, |cluster| {
            cluster.upload_sequence(slot, sequencer, &sequence)
        })
    }

    /// Readies a sequencer to start. Its acquisitions are cleared.
    fn arm_sequencer(&self, py: Python<'_>, slot: i64, sequencer: i64) -> PyResult<()> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        self.run(py, |cluster| cluster.arm_sequencer(slot, sequencer))
    }

    /// Starts an armed sequencer.
    fn start_sequencer(&self, py: Python<'_>, slot: i64, sequencer: i64) -> PyResult<()> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        self.run(py, |cluster| cluster.start_sequencer(slot, sequencer))
    }

    /// Stops a sequencer.
    fn stop_sequencer(&self, py: Python<'_>, slot: i64, sequencer: i64) -> PyResult<()> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        self.run(py, |cluster| cluster.stop_sequencer(slot, sequencer))
    }

    /// A sequencer's `status`, `state`, `exit_code`, `info_flags`, `warn_flags`, `err_flags`
    /// and `log`.
    fn get_sequencer_status<'py>(
        &self,
        py: Python<'py>,
        slot: i64,
        sequencer: i64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        let status = self.run(py, |cluster| cluster.get_sequencer_status(slot, sequencer))?;
        Ok(pythonize(py, &status)?)
    }

    /// Waits until a sequencer is no longer running, and returns its status then. Raises with
    /// kind 'timeout' if it is still running after `timeout` seconds (10 by default).
    #[pyo3(signature = (slot, sequencer, timeout=DEFAULT_TIMEOUT))]
    fn wait_for_sequencer<'py>(
        &self,
        py: Python<'py>,
        slot: i64,
        sequencer: i64,
        timeout: f64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        let timeout = get_duration(timeout)?;
        let status = self.run(py, |cluster| {
            cluster.wait_for_sequencer(slot, sequencer, timeout)
        })?;
        Ok(pythonize(py, &status)?)
    }

    /// Everything a sequencer acquired, by acquisition name, in the layout qblox-instruments
    /// returns. A bin nothing was acquired into is NaN.
    fn get_acquisitions<'py>(
        &self,
        py: Python<'py>,
        slot: i64,
        sequencer: i64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        let acquisitions = self.run(py, |cluster| cluster.get_acquisitions(slot, sequencer))?;
        Ok(pythonize(py, &acquisitions)?)
    }
}

impl Cluster {
    /// Runs `action` on the open cluster, without holding the interpreter lock meanwhile.
    fn run<T: Send>(
        &self,
        py: Python<'_>,
        action: impl FnOnce(&mut RustCluster) -> Result<T> + Send,
    ) -> PyResult<T> {
        py.detach(|| {
            let mut cluster = self.lock();
            let cluster = cluster.as_mut().ok_or(None)?;
            action(cluster).map_err(Some)
        })
        .map_err(|error| match error {
            Some(error) => to_py_err(&error),
            None => get_invalid_input_err("the cluster is closed"),
        })
    }

    /// A call that panicked mid-exchange leaves the connection usable or broken, not locked.
    fn lock(&self) -> std::sync::MutexGuard<'_, Option<RustCluster>> {
        self.cluster.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Python integers have no bounds; a slot and a sequencer are numbered from zero.
fn get_sequencer_address(slot: i64, sequencer: i64) -> PyResult<(u32, u32)> {
    Ok((get_index("slot", slot)?, get_index("sequencer", sequencer)?))
}

fn get_index(name: &str, value: i64) -> PyResult<u32> {
    u32::try_from(value).map_err(|_| {
        get_invalid_input_err(&format!(
            "{value} is not a {name}: it is a whole number, zero or more"
        ))
    })
}

fn get_duration(seconds: f64) -> PyResult<Duration> {
    Duration::try_from_secs_f64(seconds).map_err(|_| {
        get_invalid_input_err(&format!(
            "{seconds} is not a timeout: it is a number of seconds, zero or more"
        ))
    })
}
