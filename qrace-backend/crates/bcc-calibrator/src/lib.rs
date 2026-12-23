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

//! Recalibration with rfqontrol-tuner, on the rfqontrol executor's clusters or twin, as
//! libs/quantum_executor/rfqontrol/calibrator.py does it

mod calibration;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use bcc_config::ConfigError;
use bcc_config::datetime::utc_now_str;
use bcc_config::device_parameters::{BackendConfig, DeviceCalibration};
use rfqontrol::qblox::HardwareConfig;
use rfqontrol_tuner::{DeviceConfig, DeviceState, NodeConfig, Session, SessionConfig, SpiConfig};
use serde_json::{Map, Value};

pub use calibration::get_calibration;
pub use rfqontrol_tuner;

/// The qubits' nodes, in order: tergite-tuner's of a recalibration
pub const QUBIT_NODES: [&str; 17] = [
    "resonator_spectroscopy",
    "qubit_01_spectroscopy",
    "rabi_oscillations",
    "ramsey_correction",
    "motzoi_parameter",
    "n_rabi_oscillations",
    "resonator_spectroscopy_1",
    "ro_frequency_two_state_optimization",
    "ro_amplitude_two_state_optimization",
    "qubit_12_spectroscopy",
    "rabi_oscillations_12",
    "ramsey_correction_12",
    "motzoi_12_parameter",
    "resonator_spectroscopy_2",
    "ro_frequency_three_state_optimization",
    "ro_amplitude_three_state_optimization",
    "three_state_discrimination",
];
/// The couplers' nodes, in order
pub const COUPLER_NODES: [&str; 4] = ["cz_chevron", "cz_calibration", "cz_local_phases", "cz_rb"];
/// What measures the qubits' gates, of which the backend keeps nothing: last, as the tuner
/// runs no coupler whose qubit fails a node before it
pub const BENCHMARKING_NODES: [&str; 1] = ["randomized_benchmarking"];

/// The configs a calibrator reads
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalibrationFiles {
    /// The calibration seed, beside which the tuner's device state is kept
    pub seed_file: PathBuf,
    pub device_config: PathBuf,
    pub spi_config: PathBuf,
    pub node_config: PathBuf,
}

/// The executor's instruments, or its twin's, that a recalibration runs on
#[derive(Debug, Clone)]
pub struct CalibrationHardware<'a> {
    /// The backend's config, with the calibration the device has now
    pub backend_config: &'a BackendConfig,
    /// The hardware config the executor compiles for
    pub hardware_config: &'a HardwareConfig,
    /// Each cluster's address, by the name the hardware config gives it
    pub clusters: &'a BTreeMap<String, String>,
    /// The SPI rack's port, a serial port or socket://HOST:PORT, if there is a rack that
    /// sets the couplers' currents
    pub spi_port: Option<&'a str>,
    /// The executor's data folder
    pub data_dir: &'a Path,
    /// How long a cluster may take to answer, beyond how long its program plays; none for
    /// the tuner's own
    pub timeout: Option<Duration>,
}

/// Why a calibrator could not be made, or could not recalibrate
#[derive(Debug, thiserror::Error)]
pub enum CalibratorError {
    /// A config the calibrator reads is missing
    #[error("rfqontrol-tuner's config {} not found", .0.display())]
    MissingConfig(PathBuf),
    /// What rfqontrol-tuner refuses or fails at
    #[error(transparent)]
    Tuner(#[from] rfqontrol_tuner::Error),
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error("{}: {error}", file.display())]
    Io {
        file: PathBuf,
        error: std::io::Error,
    },
    /// A tuner's value that is no calibration value
    #[error("{0}")]
    Invalid(String),
}

/// Recalibrates the device with rfqontrol-tuner, from tergite-tuner's configs
#[derive(Debug, Clone)]
pub struct RfqontrolTunerCalibrator {
    files: CalibrationFiles,
    device_config: DeviceConfig,
    node_config: NodeConfig,
    spi_config: Option<SpiConfig>,
}

impl RfqontrolTunerCalibrator {
    /// Reads the configs once, each checked by rfqontrol-tuner
    pub fn new(files: CalibrationFiles) -> Result<Self, CalibratorError> {
        for file in [&files.node_config, &files.device_config] {
            if !file.exists() {
                return Err(CalibratorError::MissingConfig(file.clone()));
            }
        }
        let device_config = DeviceConfig::read(&files.device_config)?;
        let node_config = NodeConfig::read(&files.node_config)?;
        let spi_config = if files.spi_config.is_file() {
            Some(SpiConfig::read(&files.spi_config)?)
        } else {
            None
        };
        Ok(Self {
            files,
            device_config,
            node_config,
            spi_config,
        })
    }

    /// Where the tuner's device state of the last recalibration is kept, beside the seed,
    /// which the next starts from
    pub fn results_file(&self) -> PathBuf {
        self.files.seed_file.with_extension("rfqontrol-tuner.json")
    }

    /// Recalibrates the device, from the tuner's device state of the last recalibration,
    /// or from its device config the first time
    ///
    /// Its couplers are recalibrated where an SPI rack sets their currents; without one,
    /// they keep the calibration the device has. It blocks for as long as the nodes run.
    pub fn recalibrate(
        &self,
        hardware: &CalibrationHardware<'_>,
    ) -> Result<DeviceCalibration, CalibratorError> {
        let backend_config = hardware.backend_config;
        let device = &backend_config.device_config;
        let couplers: Vec<String> = match (hardware.spi_port, &self.spi_config) {
            (Some(_), Some(_)) => device
                .coupling_dict
                .values()
                .map(|(first, second)| format!("{first}_{second}"))
                .collect(),
            _ => Vec::new(),
        };
        let results_file = self.results_file();
        let start = if results_file.exists() {
            Some(DeviceState::read(&results_file)?)
        } else {
            None
        };
        let mut nodes = QUBIT_NODES.to_vec();
        if !couplers.is_empty() {
            nodes.extend(COUPLER_NODES);
        }
        nodes.extend(BENCHMARKING_NODES);
        tracing::info!("recalibrating {:?} and {couplers:?}...", device.qubit_ids);
        let has_couplers = !couplers.is_empty();
        let mut session = Session::open(SessionConfig {
            qubits: device.qubit_ids.clone(),
            couplers: couplers.clone(),
            spi: self.spi_config.clone().filter(|_| has_couplers),
            spi_port: hardware
                .spi_port
                .filter(|_| has_couplers)
                .map(str::to_owned),
            device: self.device_config.clone(),
            nodes: self.node_config.clone(),
            hardware: hardware.hardware_config.clone(),
            clusters: hardware.clusters.clone(),
            start,
            output: Some(
                hardware
                    .data_dir
                    .join("rfqontrol-tuner")
                    .join(utc_now_str()),
            ),
            timeout: hardware.timeout.unwrap_or(SessionConfig::DEFAULT_TIMEOUT),
            depends_on: BTreeMap::new(),
        })?;
        for (node, run) in session.run_nodes(&nodes)? {
            for (element, fits) in &run.fits {
                if let Err(failure) = fits {
                    tracing::warn!("{node}: {element} not calibrated: {failure}");
                }
            }
        }
        let state = session.get_state().clone();
        drop(session);
        std::fs::write(&results_file, to_compact_json(&state)?).map_err(|error| {
            CalibratorError::Io {
                file: results_file.clone(),
                error,
            }
        })?;
        get_calibration(
            &state,
            backend_config,
            &self.coupler_roles(),
            Some(&couplers.into_iter().collect::<BTreeSet<_>>()),
        )
    }

    /// Each coupler's control and target qubits, by its name, as the device config gives
    /// them, those of couplers it gives none left out
    pub fn coupler_roles(&self) -> BTreeMap<String, (String, String)> {
        let text = |value: &Value| value.as_str().map(str::to_owned);
        self.device_config
            .couplers
            .iter()
            .filter_map(|(name, coupler)| {
                let control = text(coupler.get("control_qubit")?)?;
                let target = text(coupler.get("target_qubit")?)?;
                Some((name.clone(), (control, target)))
            })
            .collect()
    }
}

/// The state as the Python binding's `to_json` writes it: compact, every table's keys
/// sorted
pub fn to_compact_json(state: &DeviceState) -> Result<String, CalibratorError> {
    let mut state = state.clone();
    for record in state
        .transmons
        .values_mut()
        .chain(state.couplers.values_mut())
    {
        *record = sorted(std::mem::take(record));
    }
    serde_json::to_string(&state).map_err(|error| CalibratorError::Invalid(error.to_string()))
}

fn sorted(table: Map<String, Value>) -> Map<String, Value> {
    let mut entries: Vec<_> = table.into_iter().collect();
    entries.sort_by(|first, second| first.0.cmp(&second.0));
    entries
        .into_iter()
        .map(|(key, value)| (key, sorted_value(value)))
        .collect()
}

fn sorted_value(value: Value) -> Value {
    match value {
        Value::Object(table) => Value::Object(sorted(table)),
        Value::Array(items) => Value::Array(items.into_iter().map(sorted_value).collect()),
        other => other,
    }
}
