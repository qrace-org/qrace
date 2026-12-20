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

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyComplex, PyDict, PyList};
use pythonize::{depythonize, pythonize};
use rfqontrol::Result;
use rfqontrol::qblox::{
    AcquisitionProtocol, AcquisitionResult, AcquisitionValues, ChannelMap, Cluster as RustCluster,
    ClusterInstructions, HardwareConfig, ModuleParameter, Sequence, compile as compile_schedule,
    join_bits as join_register_bits,
};
use rfqontrol::schedule::{Complex64, TimedSchedule};
use serde_json::{Map, Value};

use crate::error::{get_invalid_input_err, to_py_err};
use crate::text::get_json_text;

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

    /// Readies a sequencer to start. What it acquired before is kept until `delete_acquisition_data`.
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

    /// Sets the cluster up to run instructions: its settings, and each sequencer's program,
    /// waveforms, weights and acquisitions. `instructions` is one cluster's entry of what
    /// `compile` returned.
    fn prepare(&self, py: Python<'_>, instructions: &Bound<'_, PyAny>) -> PyResult<()> {
        let instructions = get_instructions(instructions)?;
        self.run(py, |cluster| cluster.prepare(&instructions))
    }

    /// Starts the sequencers of prepared instructions together. Anything still running on the
    /// cluster is stopped first, and what the sequencers acquired before is cleared.
    fn start(&self, py: Python<'_>, instructions: &Bound<'_, PyAny>) -> PyResult<()> {
        let instructions = get_instructions(instructions)?;
        self.run(py, |cluster| cluster.start(&instructions))
    }

    /// Waits until every sequencer of the instructions has stopped. Raises if one is still
    /// running after `timeout` seconds, or stopped on an error.
    #[pyo3(signature = (instructions, timeout=DEFAULT_TIMEOUT))]
    fn wait_done(
        &self,
        py: Python<'_>,
        instructions: &Bound<'_, PyAny>,
        timeout: f64,
    ) -> PyResult<()> {
        let instructions = get_instructions(instructions)?;
        let timeout = get_duration(timeout)?;
        self.run(py, |cluster| cluster.wait_done(&instructions, timeout))
    }

    /// What a run of the instructions measured, by acquisition label. Each is a dict of
    /// `protocol`, `bin_mode`, `repetitions` and `values`: complex numbers, or floats for a
    /// thresholded acquisition, a count of triggers and a time tag (nanoseconds), or a list of
    /// floats for each window of a trace of time tags. A value nothing was acquired for is
    /// NaN. The values of a distribution of counts are a dict of `counts` and
    /// `occurrences`, two lists of ints. Call it after `wait_done`.
    fn get_results<'py>(
        &self,
        py: Python<'py>,
        instructions: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyDict>> {
        let instructions = get_instructions(instructions)?;
        let results = self.run(py, |cluster| cluster.get_results(&instructions))?;
        let by_label = PyDict::new(py);
        for (label, result) in results {
            let entry = PyDict::new(py);
            entry.set_item("protocol", pythonize(py, &result.protocol)?)?;
            entry.set_item("bin_mode", pythonize(py, &result.bin_mode)?)?;
            entry.set_item("repetitions", result.repetitions)?;
            match result.values {
                AcquisitionValues::Iq(points) => {
                    let points = points
                        .iter()
                        .map(|point| PyComplex::from_doubles(py, point.re, point.im));
                    entry.set_item("values", PyList::new(py, points)?)?;
                }
                AcquisitionValues::Thresholded(values)
                | AcquisitionValues::Counts(values)
                | AcquisitionValues::Times(values) => {
                    entry.set_item("values", values)?;
                }
                AcquisitionValues::TimeTraces(traces) => {
                    entry.set_item("values", traces)?;
                }
                AcquisitionValues::Distribution {
                    counts,
                    occurrences,
                } => {
                    let distribution = PyDict::new(py);
                    distribution.set_item("counts", counts)?;
                    distribution.set_item("occurrences", occurrences)?;
                    entry.set_item("values", distribution)?;
                }
            }
            by_label.set_item(label, entry)?;
        }
        Ok(by_label)
    }

    /// Takes the 10 MHz reference from the cluster's own clock, or from its reference input.
    fn set_reference_source(&self, py: Python<'_>, is_internal: bool) -> PyResult<()> {
        self.run(py, |cluster| cluster.set_reference_source(is_internal))
    }

    /// Sets a setting of a module that is one number.
    ///
    /// `parameter` is 'output_attenuation' or 'input_attenuation' (decibels), 'input_gain'
    /// (decibels), 'dac_offset' or 'input_offset' (volts), 'output_amplifier_offset'
    /// (millivolts), 'lo_frequency' (hertz) or 'lo_enabled' (1 or 0). `index` says which
    /// output, input or oscillator of the module.
    fn set_module_parameter(
        &self,
        py: Python<'_>,
        slot: i64,
        parameter: &str,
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
        parameter: &str,
        index: i64,
    ) -> PyResult<f64> {
        let slot = get_index("slot", slot)?;
        let parameter = get_module_parameter(parameter, index)?;
        self.run(py, |cluster| cluster.get_module_parameter(slot, parameter))
    }

    /// The whole configuration of a sequencer, as the cluster keeps it.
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

    /// Sets some values of a sequencer's configuration and leaves the rest as it is.
    ///
    /// `changes` is a dict: each key is a JSON pointer into the configuration, such as
    /// '/awg/0/nco/freq_hz', and its value is what to put there.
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
            let changes: Vec<(&str, Value)> = changes
                .iter()
                .map(|(pointer, value)| (pointer.as_str(), value.clone()))
                .collect();
            cluster.update_sequencer_config(slot, sequencer, &changes)
        })
    }

    /// The outputs a sequencer's paths are connected to: two lists, those of path 0 (I) and
    /// those of path 1 (Q).
    fn get_channel_map(
        &self,
        py: Python<'_>,
        slot: i64,
        sequencer: i64,
    ) -> PyResult<(Vec<u32>, Vec<u32>)> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        let [path0, path1] = self.run(py, |cluster| cluster.get_channel_map(slot, sequencer))?;
        Ok((path0, path1))
    }

    /// Connects a sequencer's paths to the module's outputs; `([], [])` disconnects it.
    fn set_channel_map(
        &self,
        py: Python<'_>,
        slot: i64,
        sequencer: i64,
        channel_map: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        let map = get_channel_map(channel_map)?;
        self.run(py, |cluster| cluster.set_channel_map(slot, sequencer, &map))
    }

    /// The inputs a sequencer's acquisition paths are connected to. Readout modules only.
    fn get_acquisition_channel_map(
        &self,
        py: Python<'_>,
        slot: i64,
        sequencer: i64,
    ) -> PyResult<(Vec<u32>, Vec<u32>)> {
        let (slot, sequencer) = get_sequencer_address(slot, sequencer)?;
        let [path0, path1] = self.run(py, |cluster| {
            cluster.get_acquisition_channel_map(slot, sequencer)
        })?;
        Ok((path0, path1))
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
        let map = get_channel_map(channel_map)?;
        self.run(py, |cluster| {
            cluster.set_acquisition_channel_map(slot, sequencer, &map)
        })
    }

    /// The configuration of a readout module's scope, which records raw input.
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
            let changes: Vec<(&str, Value)> = changes
                .iter()
                .map(|(pointer, value)| (pointer.as_str(), value.clone()))
                .collect();
            cluster.update_scope_config(slot, &changes)
        })
    }

    /// The configuration of a channel of a QTM.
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
    /// is. `changes` is a dict from the name of a value, such as 'out_mode', to what to set it
    /// to.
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
            let changes: Vec<(&str, Value)> = changes
                .iter()
                .map(|(name, value)| (name.as_str(), value.clone()))
                .collect();
            cluster.update_io_channel_config(slot, channel, &changes)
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

fn get_module_parameter(name: &str, index: i64) -> PyResult<ModuleParameter> {
    let index = get_index("number of an output, an input or an oscillator", index)?;
    ModuleParameter::from_name(name, index).map_err(|error| to_py_err(&error))
}

fn get_changes(changes: &Bound<'_, PyAny>) -> PyResult<Map<String, Value>> {
    depythonize(changes).map_err(|error| {
        get_invalid_input_err(&format!("not a dict of settings and their values: {error}"))
    })
}

fn get_channel_map(channel_map: &Bound<'_, PyAny>) -> PyResult<ChannelMap> {
    depythonize(channel_map).map_err(|error| {
        get_invalid_input_err(&format!(
            "not two lists of channels, such as ([0], [1]): {error}"
        ))
    })
}

/// Compiles a timed schedule for the Qblox clusters of a hardware configuration.
///
/// `schedule` is a dict, or JSON text, with `name`, `repetitions`, `clocks` and `operations`.
/// `hardware_config` is a qblox-scheduler hardware configuration: a dict, or the text of a JSON
/// or YAML file. Returns each cluster's instructions by cluster name, for `Cluster.prepare`.
#[pyfunction]
pub(crate) fn compile<'py>(
    py: Python<'py>,
    schedule: &Bound<'py, PyAny>,
    hardware_config: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let schedule = get_json_text(schedule, "schedule", false)?;
    let hardware_config = get_json_text(hardware_config, "hardware_config", false)?;
    let compiled = py
        .detach(|| {
            let schedule = TimedSchedule::from_json(&schedule)?;
            let hardware_config = HardwareConfig::from_json_or_yaml(&hardware_config)?;
            compile_schedule(&schedule, &hardware_config)
        })
        .map_err(|error| to_py_err(&error))?;
    Ok(pythonize(py, &compiled)?)
}

/// Joins the bits of a register into one number for each repetition: bit `k` of the number is
/// what `register[k]` was measured as. A bit that was not measured into is 0.
///
/// `results` is what `Cluster.get_results` returned. `register` is the name of a register of
/// bits, or of one bit. Returns a list of ints, one for each repetition.
#[pyfunction]
pub(crate) fn join_bits(results: &Bound<'_, PyAny>, register: &str) -> PyResult<Vec<u64>> {
    let Ok(results) = results.cast::<PyDict>() else {
        return Err(PyTypeError::new_err(format!(
            "'results' must be a dict, not {}",
            results.get_type().name()?
        )));
    };
    let mut by_label = BTreeMap::new();
    for (label, entry) in results.iter() {
        let get_error = |name: &str| {
            get_invalid_input_err(&format!(
                "'results' is not what 'Cluster.get_results' returns: {name}"
            ))
        };
        let label: String = label
            .extract()
            .map_err(|_| get_error("a label is not a str"))?;
        let entry = entry
            .cast::<PyDict>()
            .map_err(|_| get_error(&format!("'{label}' is not a dict")))?;
        let get = |name: &str| {
            entry
                .get_item(name)?
                .ok_or_else(|| get_error(&format!("'{label}' has no '{name}'")))
        };
        let get_wrong = |name: &str| get_error(&format!("the '{name}' of '{label}' is wrong"));
        let protocol: AcquisitionProtocol =
            depythonize(&get("protocol")?).map_err(|_| get_wrong("protocol"))?;
        let values = get("values")?;
        let values = if let Ok(distribution) = values.cast::<PyDict>() {
            let get_list = |name: &str| -> PyResult<Vec<u32>> {
                distribution
                    .get_item(name)?
                    .ok_or_else(|| get_wrong("values"))?
                    .extract()
                    .map_err(|_| get_wrong("values"))
            };
            AcquisitionValues::Distribution {
                counts: get_list("counts")?,
                occurrences: get_list("occurrences")?,
            }
        } else if let Ok(numbers) = values.extract::<Vec<f64>>() {
            if protocol == AcquisitionProtocol::TriggerCount {
                AcquisitionValues::Counts(numbers)
            } else {
                AcquisitionValues::Thresholded(numbers)
            }
        } else {
            AcquisitionValues::Iq(
                values
                    .extract::<Vec<Bound<'_, PyComplex>>>()
                    .map_err(|_| get_wrong("values"))?
                    .iter()
                    .map(|point| Complex64::new(point.real(), point.imag()))
                    .collect(),
            )
        };
        let result = AcquisitionResult {
            protocol,
            bin_mode: depythonize(&get("bin_mode")?).map_err(|_| get_wrong("bin_mode"))?,
            repetitions: get("repetitions")?
                .extract()
                .map_err(|_| get_wrong("repetitions"))?,
            values,
        };
        by_label.insert(label, result);
    }
    join_register_bits(&by_label, register).map_err(|error| to_py_err(&error))
}

/// One cluster's instructions, from the dict `compile` returned or from its JSON text.
fn get_instructions(instructions: &Bound<'_, PyAny>) -> PyResult<ClusterInstructions> {
    let text = get_json_text(instructions, "instructions", false)?;
    serde_json::from_str(&text).map_err(|error| {
        get_invalid_input_err(&format!(
            "'instructions' is not a cluster's instructions: {error}"
        ))
    })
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
