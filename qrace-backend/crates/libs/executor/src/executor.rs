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

//! The executor: a device's instruments, or their twin, and what its circuits are compiled
//! with

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use bcc_calibrator::{CalibrationFiles, CalibrationHardware, RfqontrolTunerCalibrator};
use bcc_circuits::{CircuitExperiment, CompiledProgram, Compiler, QasmCircuit};
use bcc_config::device_parameters::{BackendConfig, DeviceCalibration, save_calibration_seed};
use bcc_config::hardware::load_hardware_config;
use bcc_config::instruments::{InstrumentConfig, Instruments};
use bcc_config::{Calibrator, DeviceSettings};
use bcc_results::{Acquisitions, Dataset, MeasReturn, NativeConfig};
use num_complex::Complex64;
use rfqontrol::qblox::{AcquisitionResult, AcquisitionValues, Cluster};
use rfqontrol::spirack::{ModuleType as SpiModuleType, SpiRack};
use rfqontrol::{Error, ErrorKind};
use rfqontrol_twin::{BiasLine, Emulators, Options, Twin};

use crate::twin::{get_chip, get_modules, get_wiring, read_biases};
use crate::{ExecutorError, ExperimentLogger};

/// The port of a cluster's SCPI server, where its address gives none
const SCPI_PORT: u16 = 5025;
/// How long the twin's SPI rack may take to answer
const RACK_TIMEOUT: Duration = Duration::from_secs(1);
const CLUSTER_INSTRUMENT_TYPE: &str = "Cluster";
const SPI_RACK_INSTRUMENT_TYPE: &str = "SPI-Rack";

/// How long the instruments may take
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeouts {
    /// for a cluster to answer, and to finish beyond what its program plays
    pub cluster: Duration,
    /// the same of the twin of a simulated chip, which answers once it has played the chip
    pub twin: Duration,
    /// for the twin to answer the calibrator, beyond how long a program plays: it
    /// simulates each shot, which takes far longer than the shot
    pub tuner_twin: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            cluster: Duration::from_secs(10),
            twin: Duration::from_secs(300),
            tuner_twin: Duration::from_secs(1800),
        }
    }
}

/// What an executor is made of
#[derive(Debug, Clone)]
pub struct ExecutorOptions {
    /// the clusters' Qblox hardware compilation config, which rfqontrol reads
    pub hardware_config_file: PathBuf,
    /// the instruments: the clusters' addresses and modules
    pub instruments_file: PathBuf,
    /// the device's backend config, with its calibration
    pub backend_config: BackendConfig,
    /// where each experiment's folder and log go
    pub data_dir: PathBuf,
    /// what the calibrator reads, and the seed that a recalibration writes to
    pub calibration: CalibrationFiles,
    /// what the device recalibrates with; none never recalibrates it
    pub calibrator: Calibrator,
    pub timeouts: Timeouts,
}

impl ExecutorOptions {
    /// The options of the device of the settings, its backend config read with its seed
    pub fn from_settings(settings: &DeviceSettings) -> Result<Self, ExecutorError> {
        Ok(Self {
            hardware_config_file: settings.hardware_config_file.clone(),
            instruments_file: settings.instruments_file.clone(),
            backend_config: BackendConfig::from_toml(
                &settings.backend_settings,
                &settings.calibration_seed,
            )?,
            data_dir: settings.executor_data_dir(),
            calibration: CalibrationFiles {
                seed_file: settings.calibration_seed.clone(),
                device_config: settings.calibration_device_config_file.clone(),
                spi_config: settings.calibration_spi_config_file.clone(),
                node_config: settings.calibration_node_config_file.clone(),
            },
            calibrator: settings.calibrator,
            timeouts: Timeouts::default(),
        })
    }
}

/// Runs a device's circuits with rfqontrol: on its clusters, or on rfqontrol's twin of the
/// chip of its backend config's simulator section
pub struct RfqontrolExecutor {
    compiler: Compiler,
    data_dir: PathBuf,
    seed_file: PathBuf,
    calibrator: Option<RfqontrolTunerCalibrator>,
    timeouts: Timeouts,
    experiment_delay: Duration,
    /// each cluster's address, by its name
    addresses: BTreeMap<String, String>,
    spi_port: Option<String>,
    biases: BTreeMap<String, BiasLine>,
    twin: Option<Emulators>,
}

impl RfqontrolExecutor {
    /// Reads the device's files and, for a simulated chip, starts its twin
    pub fn new(options: ExecutorOptions) -> Result<Self, ExecutorError> {
        let calibrator = match options.calibrator {
            Calibrator::RfqontrolTuner => {
                Some(RfqontrolTunerCalibrator::new(options.calibration.clone())?)
            }
            Calibrator::None => None,
        };
        let hardware_config = load_hardware_config(&options.hardware_config_file)?;
        let config = Arc::new(options.backend_config);
        let compiler = Compiler::new(config.clone(), hardware_config)?;
        let instruments = Instruments::from_yaml(&options.instruments_file)?;
        let clusters: Vec<(&str, &InstrumentConfig)> = instruments
            .0
            .iter()
            .filter(|(_, conf)| conf.instrument_type == CLUSTER_INSTRUMENT_TYPE)
            .map(|(name, conf)| (name.as_str(), conf))
            .collect();
        let rack = instruments
            .0
            .iter()
            .find(|(_, conf)| conf.instrument_type == SPI_RACK_INSTRUMENT_TYPE)
            .map(|(name, conf)| (name.as_str(), conf));

        let (twin, biases) =
            start_twin(&compiler, &clusters, rack, &options.calibration.spi_config)?;
        let mut executor = Self {
            data_dir: options.data_dir,
            seed_file: options.calibration.seed_file,
            calibrator,
            timeouts: options.timeouts,
            experiment_delay: Duration::try_from_secs_f64(instruments.experiment_delay().max(0.0))
                .map_err(|error| ExecutorError::Refused(format!("experiment_delay: {error}")))?,
            addresses: BTreeMap::new(),
            spi_port: None,
            biases,
            twin,
            compiler,
        };
        executor.set_parking_currents(rack.map(|(name, _)| name))?;
        match &executor.twin {
            Some(twin) => {
                let (address, racks) = twin.get_addresses();
                executor.addresses = clusters
                    .iter()
                    .map(|(name, _)| ((*name).to_owned(), address.clone()))
                    .collect();
                executor.spi_port = rack.and_then(|(name, _)| racks.get(name).cloned());
            }
            None => {
                executor.addresses = clusters
                    .iter()
                    .map(|(name, conf)| ((*name).to_owned(), get_address(conf)))
                    .collect();
                executor.spi_port = rack
                    .filter(|(_, conf)| !conf.is_dummy.unwrap_or(false))
                    .and_then(|(_, conf)| conf.port.clone());
            }
        }
        Ok(executor)
    }

    pub fn backend_config(&self) -> &Arc<BackendConfig> {
        self.compiler.backend_config()
    }

    /// What the circuits are compiled with
    pub fn compiler(&self) -> &Compiler {
        &self.compiler
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// Each cluster's address, by its name
    pub fn cluster_addresses(&self) -> &BTreeMap<String, String> {
        &self.addresses
    }

    /// The port of the SPI rack that sets the couplers' currents, if there is one
    pub fn spi_port(&self) -> Option<&str> {
        self.spi_port.as_deref()
    }

    /// Whether the circuits run on the twin of a simulated chip
    pub fn is_simulated(&self) -> bool {
        self.twin.is_some()
    }

    /// The SPI rack's DAC of each coupler that the twin biases
    pub fn biases(&self) -> &BTreeMap<String, BiasLine> {
        &self.biases
    }

    /// Compiles the circuits of a gate-level job for the clusters
    ///
    /// This needs the stack of a [`CircuitPool`](bcc_circuits::CircuitPool) thread.
    pub fn to_circuit_experiments(
        &self,
        circuits: &[QasmCircuit],
        native_config: &NativeConfig,
    ) -> Result<Vec<CircuitExperiment<CompiledProgram>>, ExecutorError> {
        Ok(self
            .compiler
            .to_circuit_experiments(circuits, native_config.shots)?)
    }

    /// Runs a circuit's program on the clusters, and gets the IQ point of each shot of each
    /// acquisition channel, or their mean
    pub fn run_native(
        &self,
        experiment: &CircuitExperiment<CompiledProgram>,
        native_config: &NativeConfig,
        logger: &ExperimentLogger,
    ) -> Result<Dataset, ExecutorError> {
        if !self.experiment_delay.is_zero() {
            std::thread::sleep(self.experiment_delay);
        }
        let compiled = &experiment.schedule;
        logger.info(&format!(
            "Program of {}:\n{}",
            experiment.name, compiled.qasm
        ));
        let answer_timeout = if self.twin.is_none() {
            self.timeouts.cluster
        } else {
            self.timeouts.twin
        };
        let timeout = Duration::try_from_secs_f64(experiment.duration.max(0.0))
            .ok()
            .and_then(|duration| duration.checked_add(answer_timeout))
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidInput,
                    format!("{} s is no time to wait", experiment.duration),
                )
            })?;
        let mut clusters = Vec::with_capacity(compiled.instructions.len());
        for (name, instructions) in &compiled.instructions {
            let address = self.addresses.get(name).ok_or_else(|| {
                ExecutorError::Refused(format!("the instruments file lists no cluster {name}"))
            })?;
            clusters.push((Cluster::connect(address, answer_timeout)?, instructions));
        }
        for (cluster, instructions) in &mut clusters {
            cluster.prepare(instructions)?;
        }
        for (cluster, instructions) in &mut clusters {
            cluster.start(instructions)?;
        }
        let mut results = BTreeMap::new();
        for (cluster, instructions) in &mut clusters {
            cluster.wait_done(instructions, timeout)?;
            results.extend(cluster.get_results(instructions)?);
        }
        drop(clusters);
        get_dataset(
            results,
            &compiled.labels,
            native_config.meas_return == MeasReturn::Averaged,
        )
    }

    /// Adds to the calibration the frames the device's pulse-level jobs may play on and its
    /// gates' defcals, where its backend config sets pulse limits
    pub fn add_pulse_calibration(
        &self,
        calibration: DeviceCalibration,
    ) -> Result<DeviceCalibration, ExecutorError> {
        Ok(self.compiler.add_pulse_calibration(calibration)?)
    }

    /// Recalibrates the device with its calibrator, on its clusters or twin, and keeps the
    /// calibration in the seed file and for the jobs after it; none if the device has no
    /// calibrator
    pub fn recalibrate(&mut self) -> Result<Option<DeviceCalibration>, ExecutorError> {
        let Some(calibrator) = &self.calibrator else {
            return Ok(None);
        };
        let calibration = calibrator.recalibrate(&CalibrationHardware {
            backend_config: self.compiler.backend_config(),
            hardware_config: self.compiler.hardware(),
            clusters: &self.addresses,
            spi_port: self.spi_port.as_deref(),
            data_dir: &self.data_dir,
            timeout: self.twin.is_some().then_some(self.timeouts.tuner_twin),
        })?;
        self.keep_calibration(&calibration)?;
        Ok(Some(calibration))
    }

    /// Keeps a new calibration in the seed file, and runs the jobs after it on it
    pub fn keep_calibration(
        &mut self,
        calibration: &DeviceCalibration,
    ) -> Result<(), ExecutorError> {
        tracing::info!(
            "calibration complete. Saving to {}...",
            self.seed_file.display()
        );
        save_calibration_seed(calibration, &self.seed_file)?;
        // so that the jobs after it run on it, not on the calibration it began with
        let mut config = BackendConfig::clone(self.compiler.backend_config());
        config.calibration_config = Some(calibration.to_calibration_config()?);
        self.compiler = self.compiler.recalibrated(Arc::new(config))?;
        Ok(())
    }

    /// Stops the twin of a simulated chip
    pub fn close(&mut self) {
        self.twin = None;
    }

    /// Sets each coupler the twin biases to the parking current of its calibration, as a
    /// real rack keeps it from the recalibration before; the twin's starts at 0 A
    fn set_parking_currents(&self, rack: Option<&str>) -> Result<(), ExecutorError> {
        let (Some(twin), Some(rack)) = (&self.twin, rack) else {
            return Ok(());
        };
        let config = self.compiler.backend_config();
        if self.biases.is_empty() || config.calibration_config.is_none() {
            return Ok(());
        }
        let couplers = DeviceCalibration::from_config(config)?.couplers;
        let currents: BTreeMap<String, f64> = couplers
            .into_iter()
            .flatten()
            .filter_map(|coupler| Some((coupler.full_name?, coupler.cz_pulse_dc_bias?.value)))
            .collect();
        let biases: Vec<(&BiasLine, f64)> = self
            .biases
            .iter()
            .filter_map(|(name, bias)| {
                let current = *currents.get(name)?;
                (current != 0.0).then_some((bias, current))
            })
            .collect();
        if biases.is_empty() {
            return Ok(());
        }
        let (_, racks) = twin.get_addresses();
        let address = racks
            .get(rack)
            .ok_or_else(|| ExecutorError::Refused(format!("the twin has no SPI rack {rack}")))?;
        let mut rack = SpiRack::connect(address, RACK_TIMEOUT)?;
        let mut modules: Vec<u8> = biases.iter().map(|(bias, _)| bias.module).collect();
        modules.sort_unstable();
        modules.dedup();
        for module in modules {
            rack.add_spi_module(module, SpiModuleType::S4g)?;
        }
        for (bias, current) in biases {
            rack.set_current(bias.module, bias.dac, current)?;
        }
        tracing::info!("parked the twin's couplers at {currents:?}");
        Ok(())
    }
}

/// A real cluster's address
fn get_address(conf: &InstrumentConfig) -> String {
    let address = conf.ip_address.as_deref().unwrap_or("None");
    if address.contains(':') {
        address.to_owned()
    } else {
        format!("{address}:{SCPI_PORT}")
    }
}

/// Starts the twin of the simulated chip of the backend config's simulator section, behind
/// the instruments' one dummy cluster; none for a device on clusters
fn start_twin(
    compiler: &Compiler,
    clusters: &[(&str, &InstrumentConfig)],
    rack: Option<(&str, &InstrumentConfig)>,
    spi_config: &Path,
) -> Result<(Option<Emulators>, BTreeMap<String, BiasLine>), ExecutorError> {
    let is_dummy = |conf: &InstrumentConfig| conf.is_dummy.unwrap_or(false);
    let Some(simulator) = &compiler.backend_config().simulator else {
        let dummies: Vec<&str> = clusters
            .iter()
            .filter(|(_, conf)| is_dummy(conf))
            .map(|(name, _)| *name)
            .collect();
        if !dummies.is_empty() {
            return Err(ExecutorError::Refused(format!(
                "{} is a dummy cluster, which plays on a simulated chip: add a \
                 [simulator.chip] section to the backend config, or set is_dummy to false for \
                 a real cluster",
                dummies.join(", ")
            )));
        }
        return Ok((None, BTreeMap::new()));
    };
    let real: Vec<&str> = clusters
        .iter()
        .copied()
        .chain(rack)
        .filter(|(_, conf)| !is_dummy(conf))
        .map(|(name, _)| name)
        .collect();
    if !real.is_empty() {
        return Err(ExecutorError::Refused(format!(
            "a simulated chip plays behind dummy instruments, but {} is not one",
            real.join(", ")
        )));
    }
    let [(name, conf)] = clusters else {
        return Err(ExecutorError::Refused(format!(
            "a simulated chip plays behind one cluster, but the instruments file lists {}",
            clusters.len()
        )));
    };
    let biases = match rack {
        Some((rack, _)) if spi_config.is_file() => read_biases(spi_config, rack)?,
        _ => BTreeMap::new(),
    };
    let chip = get_chip(&simulator.chip, compiler.hardware_document())?;
    let wiring = get_wiring(&simulator.chip, compiler.hardware_document(), name, &biases)?;
    let options = Options {
        cluster: (*name).to_owned(),
        modules: match &conf.modules {
            Some(modules) => get_modules(modules)?,
            None => BTreeMap::new(),
        },
        ..Options::default()
    };
    let twin = Twin::start_with_options(chip, wiring, &options).map_err(|error| {
        let kind = if error.is_listening() {
            ErrorKind::Connection
        } else {
            ErrorKind::InvalidInput
        };
        Error::new(kind, error.to_string())
    })?;
    Ok((Some(twin), biases))
}

/// The dataset of a run's results, per acquisition channel its IQ point of each shot, or
/// their mean
fn get_dataset(
    mut results: BTreeMap<String, AcquisitionResult>,
    labels: &[String],
    is_averaged: bool,
) -> Result<Dataset, ExecutorError> {
    let mut dataset = Dataset::new();
    for (label, channel) in labels.iter().zip(0..) {
        let result = results.remove(label).ok_or_else(|| {
            ExecutorError::Refused(format!("the clusters kept no results of {label}"))
        })?;
        let values = match result.values {
            AcquisitionValues::Iq(values) => values,
            AcquisitionValues::Thresholded(values)
            | AcquisitionValues::Counts(values)
            | AcquisitionValues::Times(values) => values
                .into_iter()
                .map(|value| Complex64::new(value, 0.0))
                .collect(),
            _ => {
                return Err(ExecutorError::Refused(format!(
                    "the results of {label} are not IQ points"
                )));
            }
        };
        let acquisitions = if is_averaged {
            Acquisitions::averaged(&values)
        } else {
            Acquisitions::per_shot(values)
        };
        dataset.insert(channel, acquisitions);
    }
    Ok(dataset)
}
