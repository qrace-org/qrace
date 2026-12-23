// This code is part of Tergite
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! Each circuit of a job, as it was written, compiled by rfqontrol for the device's Qblox
//! clusters

use std::collections::BTreeMap;
use std::sync::Arc;

use bcc_config::device_parameters::{BackendConfig, DeviceCalibration};
use indexmap::IndexMap;
use rfqontrol::qasm;
use rfqontrol::qblox::{self, ClusterInstructions, HardwareConfig};
use rfqontrol::schedule::{self, ConversionOptions, LoopStrategy, QuantumDevice, TimedSchedule};
use serde_json::Value;

use crate::circuit::{CircuitExperiment, CircuitJobParams, QasmCircuit, get_experiment_name};
use crate::configuration::{BuildError, get_device_config};
use crate::defcals::add_pulse_calibration;
use crate::device::{Device, DeviceError, get_device, get_element_name, get_frame_frequencies};
use crate::limits::{check_pulse_limits, get_calibrated_frame_frequencies};
use crate::pulses::PulseOperation;
use crate::reading::{MAX_OPERATIONS, NeedKind, ReadCircuit, ReadingContext};
use crate::refusal::CircuitError;
use crate::waveforms::python_sum;

/// A circuit's program, compiled for the clusters
#[derive(Debug, Clone)]
pub struct CompiledProgram {
    /// the circuit as it was written
    pub qasm: String,
    /// the label of each acquisition channel's results, in the channels' order
    pub labels: Vec<String>,
    /// each cluster's instructions, by its name
    pub instructions: BTreeMap<String, ClusterInstructions>,
    /// the seconds one shot takes, its relaxation and trailing grid interval included
    pub shot_duration: f64,
}

/// A job's compiled circuits and the seconds they would take
#[derive(Debug, Clone)]
pub struct Preprocessed {
    pub experiments: Vec<CircuitExperiment<CompiledProgram>>,
    pub duration: f64,
}

/// Why a device cannot be set up to compile for
#[derive(Debug, thiserror::Error)]
pub enum SetupError {
    #[error(transparent)]
    Build(#[from] BuildError),
    #[error(transparent)]
    Rfqontrol(#[from] rfqontrol::Error),
    #[error(transparent)]
    Device(#[from] DeviceError),
    #[error("{0}")]
    Config(String),
}

/// What a device's circuits are compiled with: its backend config and calibration, and its
/// clusters' hardware config. A new calibration needs a new one, see [`Compiler::recalibrated`]
#[derive(Debug, Clone)]
pub struct Compiler {
    config: Arc<BackendConfig>,
    hardware_document: Arc<Value>,
    hardware: Arc<HardwareConfig>,
    reading: ReadingContext,
    device: Device,
    frame_frequencies: IndexMap<String, f64>,
    device_config: Arc<QuantumDevice>,
}

impl Compiler {
    /// `hardware_config` is the clusters' Qblox hardware compilation config, as
    /// `bcc_config::hardware::load_hardware_config` reads it
    pub fn new(config: Arc<BackendConfig>, hardware_config: Value) -> Result<Self, SetupError> {
        let text = bcc_config::pyjson::to_dumps(&hardware_config)
            .map_err(|error| SetupError::Config(error.to_string()))?;
        let hardware = Arc::new(HardwareConfig::from_json(&text)?);
        Self::with(config, Arc::new(hardware_config), hardware)
    }

    fn with(
        config: Arc<BackendConfig>,
        hardware_document: Arc<Value>,
        hardware: Arc<HardwareConfig>,
    ) -> Result<Self, SetupError> {
        let device = get_device(&config)?;
        let frame_frequencies = get_frame_frequencies(&config)?;
        let device_config = Arc::new(get_device_config(&config, Some(&hardware_document))?);
        Ok(Self {
            reading: ReadingContext::new(&config),
            config,
            hardware_document,
            hardware,
            device,
            frame_frequencies,
            device_config,
        })
    }

    /// The same device with the backend config of a new calibration
    pub fn recalibrated(&self, config: Arc<BackendConfig>) -> Result<Self, SetupError> {
        Self::with(
            config,
            self.hardware_document.clone(),
            self.hardware.clone(),
        )
    }

    pub fn backend_config(&self) -> &Arc<BackendConfig> {
        &self.config
    }

    /// The hardware config as rfqontrol reads it, for its executor and calibrator
    pub fn hardware(&self) -> &Arc<HardwareConfig> {
        &self.hardware
    }

    /// The hardware config's document
    pub fn hardware_document(&self) -> &Value {
        &self.hardware_document
    }

    pub fn device(&self) -> &Device {
        &self.device
    }

    /// The device configuration circuits are compiled with
    pub fn device_config(&self) -> &Arc<QuantumDevice> {
        &self.device_config
    }

    /// Adds to the calibration the frames the device's pulse-level jobs may play on and its
    /// gates' defcals, where its backend config sets pulse limits
    pub fn add_pulse_calibration(
        &self,
        calibration: DeviceCalibration,
    ) -> Result<DeviceCalibration, DeviceError> {
        add_pulse_calibration(calibration, &self.config, Some(&self.hardware_document))
    }

    /// Checks a job's pulse-level blocks keep to the device's limits, compiles its circuits and
    /// gets the seconds they would take, as the job's preprocessing does
    ///
    /// This needs the stack of a [`CircuitPool`](crate::CircuitPool) thread.
    pub fn preprocess(&self, params: &CircuitJobParams) -> Result<Preprocessed, CircuitError> {
        // checked again here, where the job runs, whatever way its file came
        let reads = params
            .circuits
            .iter()
            .map(|circuit| self.reading.read(circuit))
            .collect::<Result<Vec<_>, _>>()?;
        let frequencies = get_calibrated_frame_frequencies(&self.config)
            .map_err(|error| CircuitError::Internal(error.to_string()))?;
        check_pulse_limits(
            reads.iter().map(|read| read.pulses.as_ref()),
            params.shots,
            self.config.pulse_limits.as_ref(),
            &frequencies,
        )?;
        let experiments = self.compile_read(&params.circuits, reads, params.shots)?;
        // an experiment without acquisitions has no results to save, which would leave every
        // other circuit's results without their own on reading them back
        let unmeasured: Vec<&str> = params
            .circuits
            .iter()
            .zip(&experiments)
            .filter(|(_, experiment)| experiment.readout.measurements.is_empty())
            .map(|(circuit, _)| circuit.name.as_str())
            .collect();
        if !unmeasured.is_empty() {
            return Err(CircuitError::unsupported(format!(
                "circuits {} measure no qubit",
                unmeasured.join(", ")
            )));
        }
        let duration = python_sum(experiments.iter().map(|experiment| experiment.duration));
        Ok(Preprocessed {
            experiments,
            duration,
        })
    }

    /// Compiles the circuits of a job for the clusters, each circuit qubit i being the i-th
    /// qubit of the device by its number, as before the job runs
    ///
    /// This needs the stack of a [`CircuitPool`](crate::CircuitPool) thread.
    pub fn to_circuit_experiments(
        &self,
        circuits: &[QasmCircuit],
        shots: u64,
    ) -> Result<Vec<CircuitExperiment<CompiledProgram>>, CircuitError> {
        let mut experiments = Vec::with_capacity(circuits.len());
        for (index, circuit) in circuits.iter().enumerate() {
            let read = self.reading.read(circuit)?;
            experiments.push(self.experiment(index, circuit, read, shots)?);
        }
        Ok(experiments)
    }

    fn compile_read(
        &self,
        circuits: &[QasmCircuit],
        reads: Vec<ReadCircuit>,
        shots: u64,
    ) -> Result<Vec<CircuitExperiment<CompiledProgram>>, CircuitError> {
        circuits
            .iter()
            .zip(reads)
            .enumerate()
            .map(|(index, (circuit, read))| self.experiment(index, circuit, read, shots))
            .collect()
    }

    fn experiment(
        &self,
        index: usize,
        circuit: &QasmCircuit,
        read: ReadCircuit,
        shots: u64,
    ) -> Result<CircuitExperiment<CompiledProgram>, CircuitError> {
        if let Some(refusal) = &read.refusal {
            return Err(CircuitError::unsupported(refusal.clone()));
        }
        self.check_calibration(&read)?;
        self.check_sample_time(&read)?;
        let compiled = self.compile(&circuit.qasm, read.labels, shots)?;
        Ok(CircuitExperiment {
            name: get_experiment_name(&circuit.name, index + 1),
            duration: round_to_12(compiled.shot_duration * shots as f64),
            schedule: compiled,
            readout: read.readout,
        })
    }

    /// Refuses waveforms whose samples are not rfqontrol's, which would be played at the wrong
    /// rate
    fn check_sample_time(&self, read: &ReadCircuit) -> Result<(), CircuitError> {
        let dt = self.config.general_config.dt;
        let plays = read.pulses.iter().any(|pulses| {
            pulses
                .operations
                .iter()
                .any(|op| matches!(op, PulseOperation::Play { .. }))
        });
        if (dt - 1e-9).abs() > 1e-9 * dt.abs().max(1e-9) && plays {
            return Err(CircuitError::unsupported(format!(
                "a block's samples are {} s apart, but rfqontrol plays one a nanosecond",
                bcc_config::pyjson::float_repr(dt)
            )));
        }
        Ok(())
    }

    /// Refuses a circuit that needs a frame or a pulse the calibration lacks
    fn check_calibration(&self, read: &ReadCircuit) -> Result<(), CircuitError> {
        for frame in &read.frames {
            if !self.frame_frequencies.contains_key(frame) {
                let mut names: Vec<&str> =
                    self.frame_frequencies.keys().map(String::as_str).collect();
                names.sort_unstable();
                let names = if names.is_empty() {
                    "none".to_owned()
                } else {
                    names.join(", ")
                };
                return Err(CircuitError::unsupported(format!(
                    "frame {frame} is not one of the device's: {names}"
                )));
            }
        }
        for need in &read.needs {
            // a CZ plays on its coupler's flux and shifts the phases of its drives
            let is_read = need.kind == NeedKind::Read;
            for &qubit_id in &need.qubit_ids {
                let is_calibrated = self.device.qubits.get(&qubit_id).is_some_and(|qubit| {
                    if is_read {
                        qubit.is_read()
                    } else {
                        qubit.is_driven()
                    }
                });
                if !is_calibrated {
                    return Err(CircuitError::unsupported(format!(
                        "qubit {} is not calibrated",
                        get_element_name(qubit_id)
                    )));
                }
            }
            if need.kind == NeedKind::Coupler
                && let [first, second] = need.qubit_ids[..]
                && self.device.get_coupler(first, second).is_none()
            {
                return Err(CircuitError::unsupported(format!(
                    "qubits {} and {} have no coupler",
                    get_element_name(first),
                    get_element_name(second)
                )));
            }
        }
        Ok(())
    }

    /// Compiles a circuit's program to each cluster's instructions
    fn compile(
        &self,
        qasm: &str,
        labels: Vec<String>,
        shots: u64,
    ) -> Result<CompiledProgram, CircuitError> {
        let refused = |error: rfqontrol::Error| {
            CircuitError::unsupported(format!("rfqontrol refuses the circuit: {error}"))
        };
        let timed = self.schedule(qasm, shots).map_err(refused)??;
        let compiled = qblox::compile(&timed, &self.hardware).map_err(refused)?;
        // the longest of the operations, as the Python binding's duration is
        let shot_duration = timed
            .operations
            .iter()
            .map(|timed| timed.time + schedule::get_duration(&timed.operation))
            .fold(0.0, f64::max);
        Ok(CompiledProgram {
            qasm: qasm.to_owned(),
            labels,
            instructions: compiled.clusters,
            shot_duration,
        })
    }

    /// The circuit's timed schedule, run `shots` times
    fn schedule(
        &self,
        qasm: &str,
        shots: u64,
    ) -> Result<Result<TimedSchedule, CircuitError>, rfqontrol::Error> {
        let Ok(repetitions) = u32::try_from(shots) else {
            // as the Python binding refuses them
            return Ok(Err(CircuitError::unsupported(format!(
                "rfqontrol refuses the circuit: invalid input: 'repetitions' is {shots}, and \
                 must be from 0 to {}",
                u32::MAX
            ))));
        };
        let program = qasm::parse(qasm)?;
        let mut options = ConversionOptions::default();
        options.time_step = Some(self.config.general_config.dt);
        options.loop_strategy = Some(LoopStrategy::Unrolled);
        options.device = Some(QuantumDevice::clone(&self.device_config));
        options.max_operations = Some(MAX_OPERATIONS);
        let mut converted = schedule::convert_to_schedule_with(&program, &options)?;
        converted.repetitions = repetitions;
        converted.check()?;
        Ok(Ok(schedule::compile_to_device(
            &converted,
            &self.device_config,
        )?))
    }
}

/// `round(value, 12)`, which rounds the value's exact decimal expansion
fn round_to_12(value: f64) -> f64 {
    format!("{value:.12}").parse().unwrap_or(value)
}
