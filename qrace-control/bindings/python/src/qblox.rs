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

//! Qblox clusters from Python: what a cluster is given and answers, as Rust's types.

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use pyo3::prelude::*;
use pyo3::types::PyMapping;
use pythonize::{depythonize, pythonize};
use qrace_control::Result;
use qrace_control::qblox::{
    Acquisition as RustAcquisition, AcquisitionData as RustAcquisitionData,
    AcquisitionResult as RustAcquisitionResult, AcquisitionSpec as RustAcquisitionSpec,
    AcquisitionValues, Bins as RustBins, ChannelMap, Cluster as RustCluster,
    Identity as RustIdentity, Integration as RustIntegration, Module as RustModule, RunControl,
    Scope as RustScope, ScopePath as RustScopePath, ScpiVersion as RustScpiVersion,
    Sequence as RustSequence, SequencerStatus as RustSequencerStatus, Waveform as RustWaveform,
    compile as compile_schedule, join_bits as join_register_bits,
};
use qrace_control::schedule::Complex64;
use serde_json::{Map, Value};

use crate::documents::{ClusterInstructions, CompiledInstructions, HardwareConfig, TimedSchedule};
use crate::enums::ModuleParameter;
use crate::error::{get_invalid_input_err, to_py_err};
use crate::interrupts::run_interruptibly;
use crate::record::{Field, Place, get_argument, record};

const DEFAULT_TIMEOUT: f64 = 10.0;

record! {
    /// Samples a program plays, or integrates an input against.
    Waveform(RustWaveform) in "qrace.control.qblox" {
        data,
        index = None,
    }
    check |waveform| waveform.check("the waveform").map_err(|error| to_py_err(&error));
}

record! {
    /// Room for what a program acquires.
    AcquisitionSpec(RustAcquisitionSpec) in "qrace.control.qblox" {
        num_bins,
        index = None,
    }
}

record! {
    /// What one sequencer runs, as in the sequence files of qblox-instruments.
    Sequence(RustSequence) in "qrace.control.qblox" {
        program,
        waveforms = Default::default(),
        weights = Default::default(),
        acquisitions = Default::default(),
    }
    check |sequence| sequence.check().map_err(|error| to_py_err(&error));
    reader from_json(text: &str) => |py, text| read_sequence(py, text);
    reader from_file(path: PathBuf) => |py, path: PathBuf| read_sequence_file(py, &path);
}

/// A sequence of the JSON of a sequence file, read as `from_dict` reads its plain values.
fn read_sequence(py: Python<'_>, text: &str) -> PyResult<RustSequence> {
    let value: Value = serde_json::from_str(text)
        .map_err(|error| get_invalid_input_err(&format!("not a sequence: {error}")))?;
    let data = pythonize(py, &value)?;
    let sequence = Sequence::build(Some(&data), None, &Place::new("Sequence", true))?;
    // Both readers above keep the last of two entries of a name, and say nothing.
    RustSequence::from_json(text).map_err(|error| to_py_err(&error))?;
    Ok(sequence)
}

/// A sequence of a sequence file of JSON.
fn read_sequence_file(py: Python<'_>, path: &Path) -> PyResult<RustSequence> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| get_invalid_input_err(&format!("{}: {error}", path.display())))?;
    read_sequence(py, &text)
}

record! {
    /// The version of the SCPI command set a cluster's firmware speaks.
    ScpiVersion(RustScpiVersion) in "qrace.control.qblox" { major, minor }
}

record! {
    /// A cluster's answer to `*IDN?`.
    Identity(RustIdentity) in "qrace.control.qblox" {
        manufacturer,
        model,
        serial,
        firmware_version,
        scpi_version,
    }
}

record! {
    /// A module in one of a cluster's slots.
    Module(RustModule) in "qrace.control.qblox" { slot, model, is_rf }
}

record! {
    /// A sequencer's status.
    SequencerStatus(RustSequencerStatus) in "qrace.control.qblox" {
        status,
        state,
        exit_code,
        info_flags,
        warn_flags,
        err_flags,
        log,
    }
}

record! {
    /// The raw input of one path.
    ScopePath(RustScopePath) in "qrace.control.qblox" { data, is_out_of_range, avg_cnt }
}

record! {
    /// The raw input traces.
    Scope(RustScope) in "qrace.control.qblox" { path0, path1 }
}

record! {
    /// The integrated input of each path, averaged over the bin's acquisitions.
    Integration(RustIntegration) in "qrace.control.qblox" { path0, path1 }
}

record! {
    /// One entry per bin. A bin nothing was acquired into is NaN, with an `avg_cnt` of 0.
    Bins(RustBins) in "qrace.control.qblox" { integration, threshold, avg_cnt }
}

record! {
    /// What one acquisition of a sequencer holds: its scope traces and its bins.
    AcquisitionData(RustAcquisitionData) in "qrace.control.qblox" { scope, bins }
}

record! {
    /// One named acquisition of a sequencer.
    Acquisition(RustAcquisition) in "qrace.control.qblox" { index, acquisition }
}

/// How many repetitions counted each number of triggers.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Counts {
    counts: Vec<u32>,
    occurrences: Vec<u32>,
}

record! {
    /// How many repetitions counted each number of triggers; a count that none had is left out.
    Distribution(Counts) in "qrace.control.qblox" { counts, occurrences }
    check |distribution| check_distribution(distribution);
}

fn check_distribution(distribution: &Counts) -> PyResult<()> {
    let (counts, occurrences) = (distribution.counts.len(), distribution.occurrences.len());
    if counts != occurrences {
        return Err(get_invalid_input_err(&format!(
            "a distribution has {counts} counts and {occurrences} occurrences; one of each"
        )));
    }
    Ok(())
}

impl Field for AcquisitionValues {
    /// Values of the shape they have in Python; what the protocol makes of them is up to the
    /// result, which reads them as Rust does.
    fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
        if value.is_instance_of::<Distribution>()
            || (place.is_read() && value.is_instance_of::<PyMapping>())
        {
            let Counts {
                counts,
                occurrences,
            } = Counts::from_py(value, place)?;
            return Ok(Self::Distribution {
                counts,
                occurrences,
            });
        }
        if let Ok(traces) = Vec::<Vec<f64>>::from_py(value, place)
            && !traces.is_empty()
        {
            return Ok(Self::TimeTraces(traces));
        }
        if let Ok(values) = Vec::<f64>::from_py(value, place) {
            return Ok(Self::Thresholded(values));
        }
        Vec::<Complex64>::from_py(value, place)
            .map(Self::Iq)
            .map_err(|_| place.get_type_err("a sequence of numbers, or a Distribution", value))
    }

    fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        match self {
            Self::Iq(points) => points.to_object(py),
            Self::Thresholded(values) | Self::Counts(values) | Self::Times(values) => {
                values.to_object(py)
            }
            Self::TimeTraces(traces) => traces.to_object(py),
            Self::Distribution {
                counts,
                occurrences,
            } => copy_counts(counts, occurrences).to_object(py),
        }
    }

    fn to_plain<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        match self {
            Self::Iq(points) => points.to_plain(py),
            Self::Thresholded(values) | Self::Counts(values) | Self::Times(values) => {
                values.to_plain(py)
            }
            Self::TimeTraces(traces) => traces.to_plain(py),
            Self::Distribution {
                counts,
                occurrences,
            } => copy_counts(counts, occurrences).to_plain(py),
        }
    }

    fn is_same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Iq(a), Self::Iq(b)) => a.is_same(b),
            (Self::Thresholded(a), Self::Thresholded(b))
            | (Self::Counts(a), Self::Counts(b))
            | (Self::Times(a), Self::Times(b)) => a.is_same(b),
            (Self::TimeTraces(a), Self::TimeTraces(b)) => a.is_same(b),
            (
                Self::Distribution {
                    counts,
                    occurrences,
                },
                Self::Distribution {
                    counts: other_counts,
                    occurrences: other_occurrences,
                },
            ) => counts == other_counts && occurrences == other_occurrences,
            _ => false,
        }
    }

    fn hash_into(&self, state: &mut DefaultHasher) {
        std::mem::discriminant(self).hash(state);
        match self {
            Self::Iq(points) => points.hash_into(state),
            Self::Thresholded(values) | Self::Counts(values) | Self::Times(values) => {
                values.hash_into(state);
            }
            Self::TimeTraces(traces) => traces.hash_into(state),
            Self::Distribution {
                counts,
                occurrences,
            } => {
                counts.hash(state);
                occurrences.hash(state);
            }
        }
    }
}

/// The class's struct of a distribution that a result holds.
fn copy_counts(counts: &[u32], occurrences: &[u32]) -> Counts {
    Counts {
        counts: counts.to_vec(),
        occurrences: occurrences.to_vec(),
    }
}

/// Puts the values of a result in the form Rust reads them in for its protocol, as from JSON.
fn read_values(result: &mut RustAcquisitionResult) -> PyResult<()> {
    let get_error = |error: serde_json::Error| {
        get_invalid_input_err(&format!(
            "the values of the result do not fit its protocol: {error}"
        ))
    };
    let value = serde_json::to_value(&*result).map_err(get_error)?;
    *result = serde_json::from_value(value).map_err(get_error)?;
    Ok(())
}

record! {
    /// What the acquisitions of one label measured. A value nothing was acquired for is NaN.
    AcquisitionResult(RustAcquisitionResult) in "qrace.control.qblox" {
        protocol,
        bin_mode,
        repetitions,
        values,
    }
    check |result| read_values(result);
}

/// An open connection to a Qblox cluster.
///
/// Calls from several threads run one at a time. Close it when done, or use it in a `with`
/// statement.
#[pyclass(module = "qrace.control.qblox")]
pub(crate) struct Cluster {
    // Python shares the object between threads, so the connection is behind a `Mutex`, a lock
    // that owns what it guards. None once it is closed.
    cluster: Mutex<Option<RustCluster>>,
    run_control: RunControl,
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
            run_control: cluster.get_run_control(),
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

    /// What the cluster said it is when it was connected to.
    fn get_identity<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.run(py, |cluster| Ok(cluster.get_identity().clone()))?
            .to_object(py)
    }

    /// The modules that were in the cluster when it was connected to, by slot.
    fn get_modules<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.run(py, |cluster| Ok(cluster.get_modules().clone()))?
            .to_object(py)
    }

    /// Empties the cluster's error queue, raising if it held anything.
    fn check_error_queue(&self, py: Python<'_>) -> PyResult<()> {
        self.run(py, RustCluster::check_error_queue)
    }

    /// Replaces the sequence of a sequencer.
    fn upload_sequence(
        &self,
        py: Python<'_>,
        slot: i64,
        sequencer: i64,
        sequence: &Bound<'_, Sequence>,
    ) -> PyResult<()> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        let sequence = &sequence.get().inner;
        self.run(py, |cluster| {
            cluster.upload_sequence(slot, sequencer, sequence)
        })
    }

    /// Readies a sequencer to start. What it acquired before is kept until
    /// `delete_acquisition_data`.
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

    /// Starts every armed sequencer of every module together.
    fn start_all_sequencers(&self, py: Python<'_>) -> PyResult<()> {
        self.run(py, |cluster| cluster.start_all_sequencers())
    }

    /// Stops every sequencer of every module, armed ones included.
    fn stop_all_sequencers(&self, py: Python<'_>) -> PyResult<()> {
        self.run(py, |cluster| cluster.stop_all_sequencers())
    }

    /// Clears what a sequencer acquired, keeping its acquisitions.
    fn delete_acquisition_data(&self, py: Python<'_>, slot: i64, sequencer: i64) -> PyResult<()> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        self.run(py, |cluster| {
            cluster.delete_acquisition_data(slot, sequencer)
        })
    }

    /// Moves the trace the module's scope recorded into an acquisition of a sequencer, where
    /// `get_acquisitions` finds it.
    fn store_scope_acquisition(
        &self,
        py: Python<'_>,
        slot: i64,
        sequencer: i64,
        name: &str,
    ) -> PyResult<()> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        self.run(py, |cluster| {
            cluster.store_scope_acquisition(slot, sequencer, name)
        })
    }

    /// A sequencer's status.
    fn get_sequencer_status<'py>(
        &self,
        py: Python<'py>,
        slot: i64,
        sequencer: i64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        self.run(py, |cluster| cluster.get_sequencer_status(slot, sequencer))?
            .to_object(py)
    }

    /// Waits until a sequencer is no longer running, and returns its status then. Raises with
    /// kind `TIMEOUT` if it is still running after `timeout` seconds (10 by default).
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
        self.run_until_stopped(py, |cluster| {
            cluster.wait_for_sequencer(slot, sequencer, timeout)
        })?
        .to_object(py)
    }

    /// Everything a sequencer acquired, by acquisition name. A bin nothing was acquired into
    /// is NaN.
    fn get_acquisitions<'py>(
        &self,
        py: Python<'py>,
        slot: i64,
        sequencer: i64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        self.run(py, |cluster| cluster.get_acquisitions(slot, sequencer))?
            .to_object(py)
    }

    /// Sets the cluster up to run instructions: its settings, and each sequencer's program,
    /// waveforms, weights and acquisitions.
    fn prepare(
        &self,
        py: Python<'_>,
        instructions: &Bound<'_, ClusterInstructions>,
    ) -> PyResult<()> {
        let instructions = &instructions.get().inner;
        self.run(py, |cluster| cluster.prepare(instructions))
    }

    /// Starts the sequencers of prepared instructions together: `arm`, then
    /// `start_all_sequencers`.
    fn start(&self, py: Python<'_>, instructions: &Bound<'_, ClusterInstructions>) -> PyResult<()> {
        let instructions = &instructions.get().inner;
        self.run(py, |cluster| cluster.start(instructions))
    }

    /// Arms the sequencers of prepared instructions, to be started by `start_all_sequencers`.
    /// Anything still running on the cluster is stopped first, and what the sequencers
    /// acquired before is cleared. Clusters joined by SYNQ play together when each is armed
    /// before any is started.
    fn arm(&self, py: Python<'_>, instructions: &Bound<'_, ClusterInstructions>) -> PyResult<()> {
        let instructions = &instructions.get().inner;
        self.run(py, |cluster| cluster.arm(instructions))
    }

    /// Waits until every sequencer of the instructions has stopped. Raises if one is still
    /// running after `timeout` seconds, or stopped on an error. Ctrl-C stops the run.
    #[pyo3(signature = (instructions, timeout=DEFAULT_TIMEOUT))]
    fn wait_done(
        &self,
        py: Python<'_>,
        instructions: &Bound<'_, ClusterInstructions>,
        timeout: f64,
    ) -> PyResult<()> {
        let instructions = &instructions.get().inner;
        let timeout = get_duration(timeout)?;
        self.run_until_stopped(py, |cluster| cluster.wait_done(instructions, timeout))
    }

    /// Stops the run that another thread waits for: every sequencer of the cluster stops, and
    /// the call that waits raises with kind `STOPPED`. The next run is not stopped.
    fn stop_run(&self) {
        self.run_control.stop();
    }

    /// What a run of the instructions measured, by acquisition label. Call it after `wait_done`.
    fn get_results<'py>(
        &self,
        py: Python<'py>,
        instructions: &Bound<'py, ClusterInstructions>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let instructions = &instructions.get().inner;
        self.run(py, |cluster| cluster.get_results(instructions))?
            .to_object(py)
    }

    /// Takes the 10 MHz reference from the cluster's own clock, or from its reference input.
    fn set_reference_source(&self, py: Python<'_>, is_internal: &Bound<'_, PyAny>) -> PyResult<()> {
        let is_internal: bool = get_argument(is_internal, "is_internal")?;
        self.run(py, |cluster| cluster.set_reference_source(is_internal))
    }

    /// Sets a setting of a module that is one number. `index` says which output, input or
    /// oscillator of the module.
    fn set_module_parameter(
        &self,
        py: Python<'_>,
        slot: i64,
        parameter: &Bound<'_, PyAny>,
        index: i64,
        value: f64,
    ) -> PyResult<()> {
        let slot = get_index("slot", slot)?;
        let parameter = get_module_parameter(parameter, index)?;
        self.run(py, |cluster| {
            cluster.set_module_parameter(slot, parameter, value)
        })
    }

    /// A setting of a module, as `set_module_parameter` sets it.
    fn get_module_parameter(
        &self,
        py: Python<'_>,
        slot: i64,
        parameter: &Bound<'_, PyAny>,
        index: i64,
    ) -> PyResult<f64> {
        let slot = get_index("slot", slot)?;
        let parameter = get_module_parameter(parameter, index)?;
        self.run(py, |cluster| cluster.get_module_parameter(slot, parameter))
    }

    /// The whole configuration of a sequencer, as the cluster keeps it: its own JSON.
    fn get_sequencer_config<'py>(
        &self,
        py: Python<'py>,
        slot: i64,
        sequencer: i64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        let config = self.run(py, |cluster| cluster.get_sequencer_config(slot, sequencer))?;
        Ok(pythonize(py, &config)?)
    }

    /// Sets some values of a sequencer's configuration and leaves the rest as it is. Each key
    /// of `changes` is a JSON pointer into the configuration, such as '/awg/0/nco/freq_hz'.
    fn update_sequencer_config(
        &self,
        py: Python<'_>,
        slot: i64,
        sequencer: i64,
        changes: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        let changes = get_changes(changes)?;
        self.run(py, |cluster| {
            cluster.update_sequencer_config(slot, sequencer, &get_pairs(&changes))
        })
    }

    /// The outputs a sequencer's paths are connected to: those of path 0 (I) and of path 1 (Q).
    fn get_channel_map<'py>(
        &self,
        py: Python<'py>,
        slot: i64,
        sequencer: i64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        let map = self.run(py, |cluster| cluster.get_channel_map(slot, sequencer))?;
        map.to_vec().to_object(py)
    }

    /// Connects a sequencer's paths to the module's outputs; `((), ())` disconnects it.
    fn set_channel_map(
        &self,
        py: Python<'_>,
        slot: i64,
        sequencer: i64,
        channel_map: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        let map = get_argument(channel_map, "channel_map")?;
        self.run(py, |cluster| cluster.set_channel_map(slot, sequencer, &map))
    }

    /// The inputs a sequencer's acquisition paths are connected to. Readout modules only.
    fn get_acquisition_channel_map<'py>(
        &self,
        py: Python<'py>,
        slot: i64,
        sequencer: i64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        let map = self.run(py, |cluster| {
            cluster.get_acquisition_channel_map(slot, sequencer)
        })?;
        map.to_vec().to_object(py)
    }

    /// Connects a sequencer's acquisition paths to the module's inputs. Readout modules only.
    fn set_acquisition_channel_map(
        &self,
        py: Python<'_>,
        slot: i64,
        sequencer: i64,
        channel_map: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        let map: ChannelMap = get_argument(channel_map, "channel_map")?;
        self.run(py, |cluster| {
            cluster.set_acquisition_channel_map(slot, sequencer, &map)
        })
    }

    /// The configuration of a readout module's scope, which records raw input: its own JSON.
    fn get_scope_config<'py>(&self, py: Python<'py>, slot: i64) -> PyResult<Bound<'py, PyAny>> {
        let slot = get_index("slot", slot)?;
        let config = self.run(py, |cluster| cluster.get_scope_config(slot))?;
        Ok(pythonize(py, &config)?)
    }

    /// Sets some values of a scope's configuration, as `update_sequencer_config` does.
    fn update_scope_config(
        &self,
        py: Python<'_>,
        slot: i64,
        changes: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let slot = get_index("slot", slot)?;
        let changes = get_changes(changes)?;
        self.run(py, |cluster| {
            cluster.update_scope_config(slot, &get_pairs(&changes))
        })
    }

    /// The configuration of a channel of a QTM: its own JSON.
    fn get_io_channel_config<'py>(
        &self,
        py: Python<'py>,
        slot: i64,
        channel: i64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let slot = get_index("slot", slot)?;
        let channel = get_index("channel", channel)?;
        let config = self.run(py, |cluster| cluster.get_io_channel_config(slot, channel))?;
        Ok(pythonize(py, &config)?)
    }

    /// Sets some values of the configuration of a channel of a QTM and leaves the rest as it
    /// is. Each key of `changes` is the name of a value, such as 'out_mode'.
    fn update_io_channel_config(
        &self,
        py: Python<'_>,
        slot: i64,
        channel: i64,
        changes: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let slot = get_index("slot", slot)?;
        let channel = get_index("channel", channel)?;
        let changes = get_changes(changes)?;
        self.run(py, |cluster| {
            cluster.update_io_channel_config(slot, channel, &get_pairs(&changes))
        })
    }

    /// What the scope of a channel of a QTM recorded since it was last read: its level each
    /// nanosecond, or `[kind, time]` for each event, as the channel's 'scope_mode' says.
    fn get_io_channel_scope_data<'py>(
        &self,
        py: Python<'py>,
        slot: i64,
        channel: i64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let slot = get_index("slot", slot)?;
        let channel = get_index("channel", channel)?;
        let data = self.run(py, |cluster| {
            cluster.get_io_channel_scope_data(slot, channel)
        })?;
        Ok(pythonize(py, &data)?)
    }
}

fn get_module_parameter(
    parameter: &Bound<'_, PyAny>,
    index: i64,
) -> PyResult<qrace_control::qblox::ModuleParameter> {
    let parameter: ModuleParameter = get_argument(parameter, "parameter")?;
    let index = get_index("number of an output, an input or an oscillator", index)?;
    Ok(parameter.at(index))
}

/// The changes to a configuration of the instrument's own, open-ended JSON: a dict of where to
/// what, which the instrument refuses if it has no such setting.
fn get_changes(changes: &Bound<'_, PyAny>) -> PyResult<Map<String, Value>> {
    if !changes.is_instance_of::<PyMapping>() {
        return Err(Place::argument("changes").get_type_err("a mapping", changes));
    }
    depythonize(changes).map_err(|error| {
        get_invalid_input_err(&format!("not a dict of settings and their values: {error}"))
    })
}

fn get_pairs(changes: &Map<String, Value>) -> Vec<(&str, Value)> {
    (changes.iter())
        .map(|(key, value)| (key.as_str(), value.clone()))
        .collect()
}

/// Compiles a timed schedule for the Qblox clusters of a hardware configuration. Returns each
/// cluster's instructions, for `Cluster.prepare`.
#[pyfunction]
pub(crate) fn compile(
    py: Python<'_>,
    schedule: &Bound<'_, TimedSchedule>,
    hardware_config: &Bound<'_, HardwareConfig>,
) -> PyResult<CompiledInstructions> {
    let (schedule, hardware) = (&schedule.get().inner, &hardware_config.get().inner);
    let compiled = py
        .detach(|| compile_schedule(schedule, hardware))
        .map_err(|error| to_py_err(&error))?;
    CompiledInstructions::new(py, compiled)
}

/// Joins the bits of a register into one number for each repetition: bit `k` of the number is
/// what `register[k]` was measured as. A bit that was not measured into is 0.
#[pyfunction]
pub(crate) fn join_bits(results: &Bound<'_, PyAny>, register: &str) -> PyResult<Vec<u64>> {
    let results: BTreeMap<String, RustAcquisitionResult> = get_argument(results, "results")?;
    join_register_bits(&results, register).map_err(|error| to_py_err(&error))
}

impl Cluster {
    /// Runs `action` on the open cluster, without holding the interpreter lock meanwhile.
    fn run<T: Send>(
        &self,
        py: Python<'_>,
        action: impl FnOnce(&mut RustCluster) -> Result<T> + Send,
    ) -> PyResult<T> {
        get_outcome(py.detach(|| self.run_locked(action)))
    }

    /// Runs an `action` that waits for the run of the cluster, which Ctrl-C stops.
    fn run_until_stopped<T: Send>(
        &self,
        py: Python<'_>,
        action: impl FnOnce(&mut RustCluster) -> Result<T> + Send,
    ) -> PyResult<T> {
        let stop = || self.run_control.stop();
        get_outcome(run_interruptibly(py, stop, || self.run_locked(action))?)
    }

    /// Runs `action` once no other call has the cluster. Returns `None` if it is closed.
    fn run_locked<T>(
        &self,
        action: impl FnOnce(&mut RustCluster) -> Result<T>,
    ) -> Option<Result<T>> {
        let mut cluster = self.lock();
        Some(action(cluster.as_mut()?))
    }

    /// A call that panicked mid-exchange leaves the connection usable or broken, not locked.
    fn lock(&self) -> MutexGuard<'_, Option<RustCluster>> {
        self.cluster.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What an action on a cluster came to, as Python takes it.
fn get_outcome<T>(outcome: Option<Result<T>>) -> PyResult<T> {
    match outcome {
        Some(Ok(value)) => Ok(value),
        Some(Err(error)) => Err(to_py_err(&error)),
        None => Err(get_invalid_input_err("the cluster is closed")),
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
