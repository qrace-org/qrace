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

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use num_complex::Complex64;
use rfqontrol::qblox::{AcquisitionResult, AcquisitionValues, Cluster, CompiledInstructions};
use rfqontrol::schedule::{ConversionOptions, Input, QuantumDevice};
use serde_json::{Value, json};

use crate::config::SessionConfig;
use crate::device_file::{self, get_device_file};
use crate::fit::{Axis, Dataset, Values, Variable, dataset};
use crate::nodes::{self, Node};
use crate::state::{DeviceState, ERROR_SUFFIX, Record, Status, get_number, merge, set_value};
use crate::{Error, ErrorKind, Fits};

/// Where the readout frequency starts before it is calibrated: the resonator's in the device configuration.
const RESONATOR_FREQUENCY: &str = "VNA_frequency";
const READOUT_FREQUENCY: &str = "clock_freqs:readout";
/// The bits each node's program measures into.
const MEASURED: &str = "measured";
/// The results of a run, in its folder.
const RESULTS_FILE: &str = "results.json";
const REPETITIONS: &str = "repetitions";
/// The acquisitions a QRM's sequencers hold together, each repetition of each point one.
const MAX_BINS: u64 = 3_000_000;
/// The prefix of an element's variable in a dataset, as tergite-tuner names it: `yq06`.
const VARIABLE_PREFIX: &str = "y";

/// A calibration session: the device state, and the clusters it opened. Calls block, and a session is used by
/// one thread at a time.
pub struct Session {
    config: SessionConfig,
    state: DeviceState,
    clusters: BTreeMap<String, Cluster>,
}

/// What a node found.
#[derive(Debug, Clone)]
pub struct NodeRun {
    /// What was measured, averaged over the repetitions.
    pub dataset: Dataset,
    /// Each element's fits, or why it is not calibrated.
    pub fits: BTreeMap<String, Result<Fits, Error>>,
}

impl Session {
    /// Starts the device state from the device configuration, with the earlier results over it, and connects
    /// to each cluster.
    pub fn open(config: SessionConfig) -> Result<Self, Error> {
        check_qubits(&config)?;
        for name in config.nodes.nodes.keys() {
            nodes::get_node(name).map_err(|_| {
                Error::invalid_input(format!(
                    "the node configuration has a section {name}, which is not a node"
                ))
            })?;
        }
        let state = get_start_state(&config);
        let clusters = (config.clusters.iter())
            .map(|(name, address)| Ok((name.clone(), Cluster::connect(address, config.timeout)?)))
            .collect::<Result<_, Error>>()?;
        Ok(Self {
            config,
            state,
            clusters,
        })
    }

    pub fn get_state(&self) -> &DeviceState {
        &self.state
    }

    /// Runs `node` for every qubit of the session, analyses what it measured, and stores each qubit's fits
    /// or marks it not calibrated. An element that fails is in the run's `fits`; an error is returned only
    /// when nothing could be measured.
    pub fn run_node(&mut self, name: &str) -> Result<NodeRun, Error> {
        let node = nodes::get_node(name)?;
        let records = self.get_node_records(node)?;
        let sweeps = get_sweeps(node, &records, &self.config)?;
        let device_file = get_device_file(&records)?;
        let repetitions = self.get_repetitions(node)?;
        let bins = sweeps.len() as u64 * sweeps[0].1.len() as u64 * u64::from(repetitions);
        if bins > MAX_BINS {
            return Err(Error::invalid_input(format!(
                "{name} would keep {bins} acquisitions, over the {MAX_BINS} a module holds: \
                 sweep fewer points or repeat fewer times"
            )));
        }
        let compiled = compile(node, &sweeps, &device_file, repetitions, &self.config)?;
        let results = self.run(&compiled)?;
        let dataset = get_dataset(node, &sweeps, &results)?;
        let fits = (sweeps.iter())
            .map(|(qubit, _)| (qubit.clone(), (node.analyse)(&dataset, qubit)))
            .collect();
        let run = NodeRun { dataset, fits };
        let mut state = self.state.clone();
        store(&mut state, node, &run);
        self.write_run(node, &run, &device_file, &state)?;
        self.state = state;
        Ok(run)
    }

    /// Each qubit's record with the node's configuration over it. A value the configuration gives must be a
    /// setting of the node's or one the qubit has, so a misspelt name is not ignored.
    fn get_node_records(&self, node: &Node) -> Result<Vec<(String, Record)>, Error> {
        (self.config.qubits.iter())
            .map(|qubit| {
                let mut record = self.state.transmons.get(qubit).cloned().unwrap_or_default();
                let overrides = self.config.nodes.get_overrides(node.name, qubit);
                for name in overrides.keys() {
                    let is_setting = node.settings.contains(&name.as_str()) || name == REPETITIONS;
                    if !is_setting && !record.contains_key(name) {
                        return Err(Error::invalid_input(format!(
                            "the node configuration gives {name} for {qubit} in {}: it is neither a \
                             setting of the node's ({}, {REPETITIONS}) nor a value {qubit} has",
                            node.name,
                            node.settings.join(", ")
                        )));
                    }
                }
                merge(&mut record, &overrides);
                Ok((qubit.clone(), record))
            })
            .collect()
    }

    fn get_repetitions(&self, node: &Node) -> Result<u32, Error> {
        for qubit in &self.config.qubits {
            let own =
                (self.config.nodes.nodes.get(node.name)).and_then(|sections| sections.get(qubit));
            if own.is_some_and(|record| record.contains_key(REPETITIONS)) {
                return Err(Error::invalid_input(format!(
                    "the node configuration gives {REPETITIONS} for {qubit} in {}: the qubits are \
                     measured together, so give it in the all section",
                    node.name
                )));
            }
        }
        let overrides = self.config.nodes.get_overrides(node.name, "all");
        if overrides.get(REPETITIONS).is_none() {
            return Ok(node.repetitions);
        }
        let repetitions = get_number(&overrides, node.name, "repetitions")?;
        if repetitions < 1.0 || repetitions.fract() != 0.0 || repetitions > f64::from(u32::MAX) {
            return Err(Error::invalid_input(format!(
                "{} repetitions is {repetitions}, not a whole number above 0",
                node.name
            )));
        }
        Ok(repetitions as u32)
    }

    /// Runs the instructions of each cluster, all prepared before any starts, and gathers their results.
    fn run(
        &mut self,
        compiled: &CompiledInstructions,
    ) -> Result<BTreeMap<String, AcquisitionResult>, Error> {
        for name in compiled.clusters.keys() {
            if !self.clusters.contains_key(name) {
                return Err(Error::invalid_input(format!(
                    "the hardware configuration's cluster {name} has no address"
                )));
            }
        }
        for (name, instructions) in &compiled.clusters {
            self.clusters
                .get_mut(name)
                .expect("checked above")
                .prepare(instructions)?;
        }
        for (name, instructions) in &compiled.clusters {
            self.clusters
                .get_mut(name)
                .expect("checked above")
                .start(instructions)?;
        }
        let mut results = BTreeMap::new();
        for (name, instructions) in &compiled.clusters {
            let cluster = self.clusters.get_mut(name).expect("checked above");
            cluster.wait_done(instructions, self.config.timeout)?;
            results.extend(cluster.get_results(instructions)?);
        }
        Ok(results)
    }

    /// Writes the node's dataset and device file into the run's folder, in place of an earlier run's, and
    /// the results beside them.
    fn write_run(
        &self,
        node: &Node,
        run: &NodeRun,
        device_file: &str,
        state: &DeviceState,
    ) -> Result<(), Error> {
        let Some(folder) = &self.config.output else {
            return Ok(());
        };
        let node_folder = folder.join(node.name);
        if node_folder.exists() {
            fs::remove_dir_all(&node_folder).map_err(|error| {
                Error::new(ErrorKind::Io, format!("{}: {error}", node_folder.display()))
            })?;
        }
        dataset::write(&run.dataset, &node_folder)?;
        write_file(&node_folder.join(device_file::FILE_NAME), device_file)?;
        write_file(&folder.join(RESULTS_FILE), &state.to_json())
    }
}

/// Stores each qubit's fits, or marks it not calibrated. A qubit that fails keeps what it had.
fn store(state: &mut DeviceState, node: &Node, run: &NodeRun) {
    for (qubit, fits) in &run.fits {
        let status = match fits {
            Ok(fits) => {
                let record = state.transmons.entry(qubit.clone()).or_default();
                store_fits(record, node, fits);
                Status::Calibrated
            }
            Err(_) => Status::NotCalibrated,
        };
        let statuses = state.cs.entry(qubit.clone()).or_default();
        statuses.insert(node.name.to_string(), status);
    }
}

fn check_qubits(config: &SessionConfig) -> Result<(), Error> {
    if config.qubits.is_empty() {
        return Err(Error::invalid_input("the session has no qubits"));
    }
    for (index, qubit) in config.qubits.iter().enumerate() {
        if config.qubits[..index].contains(qubit) {
            return Err(Error::invalid_input(format!("{qubit} is named twice")));
        }
        let is_plain = (qubit.chars()).all(|c| c.is_ascii_alphanumeric() || c == '_');
        if qubit.is_empty() || !is_plain {
            return Err(Error::invalid_input(format!(
                "{qubit:?} is not a qubit's name: use letters, digits and '_'"
            )));
        }
    }
    Ok(())
}

/// The device configuration's qubits, each reading out at its resonator's frequency, with the earlier
/// results over them.
fn get_start_state(config: &SessionConfig) -> DeviceState {
    let mut state = DeviceState::default();
    for qubit in &config.qubits {
        let mut record = config.device.qubits.get(qubit).cloned().unwrap_or_default();
        let resonator = config.device.resonators.get(qubit);
        if let Some(frequency) = resonator.and_then(|resonator| resonator.get(RESONATOR_FREQUENCY))
        {
            set_value(&mut record, READOUT_FREQUENCY, frequency.clone());
        }
        state.transmons.insert(qubit.clone(), record);
    }
    if let Some(start) = &config.start {
        state.load(start);
    }
    state
}

/// Each qubit's points, all as many.
fn get_sweeps(
    node: &Node,
    records: &[(String, Record)],
    config: &SessionConfig,
) -> Result<Vec<(String, Vec<f64>)>, Error> {
    let sweeps = (records.iter())
        .map(|(qubit, record)| {
            Ok((
                qubit.clone(),
                (node.get_points)(qubit, record, &config.device)?,
            ))
        })
        .collect::<Result<Vec<_>, Error>>()?;
    let counts: Vec<usize> = sweeps.iter().map(|(_, points)| points.len()).collect();
    if counts.windows(2).any(|pair| pair[0] != pair[1]) {
        return Err(Error::invalid_input(format!(
            "{} sweeps {counts:?} points for the qubits: each must sweep as many",
            node.name
        )));
    }
    Ok(sweeps)
}

fn compile(
    node: &Node,
    sweeps: &[(String, Vec<f64>)],
    device_file: &str,
    repetitions: u32,
    config: &SessionConfig,
) -> Result<CompiledInstructions, Error> {
    let mut options = ConversionOptions::default();
    options
        .includes
        .insert(device_file::FILE_NAME.into(), device_file.into());
    let points = sweeps[0].1.len();
    let values: Vec<Vec<f64>> = sweeps.iter().map(|(_, points)| points.clone()).collect();
    let inputs = [
        ("elements", json!(sweeps.len())),
        ("points", json!(points)),
        (node.sweep, json!(values)),
    ];
    for (name, value) in inputs {
        let input: Input = serde_json::from_value(value)
            .map_err(|error| Error::invalid_input(format!("the input {name}: {error}")))?;
        options.inputs.insert(name.into(), input);
    }
    // Every gate of a node has a defcal in the device file, so rfqontrol is given no gates of its own.
    let device = QuantumDevice::from_json(r#"{"elements": {}}"#)?;
    Ok(rfqontrol::compile_with(
        node.program,
        repetitions,
        &device,
        &config.hardware,
        &options,
    )?)
}

/// What was measured at each point, averaged over the repetitions: an axis and a variable for each qubit.
fn get_dataset(
    node: &Node,
    sweeps: &[(String, Vec<f64>)],
    results: &BTreeMap<String, AcquisitionResult>,
) -> Result<Dataset, Error> {
    let mut dataset = Dataset::default();
    dataset.attributes.insert("name".into(), json!(node.name));
    let qubits: Vec<&String> = sweeps.iter().map(|(qubit, _)| qubit).collect();
    dataset.attributes.insert("elements".into(), json!(qubits));
    for (element, (qubit, points)) in sweeps.iter().enumerate() {
        let values = (0..points.len())
            .map(|point| get_mean(results, element * points.len() + point))
            .collect::<Result<Vec<_>, Error>>()?;
        let axis = format!("{}{qubit}", node.sweep);
        let attributes: BTreeMap<String, Value> = [("qubit".to_string(), json!(qubit))].into();
        let values_axis = Axis {
            values: points.clone(),
            attributes: attributes.clone(),
        };
        dataset.axes.insert(axis.clone(), values_axis);
        let variable = Variable {
            axes: vec![axis],
            values: Values::Complex(values),
            attributes,
        };
        dataset
            .variables
            .insert(format!("{VARIABLE_PREFIX}{qubit}"), variable);
    }
    Ok(dataset)
}

fn get_mean(results: &BTreeMap<String, AcquisitionResult>, bit: usize) -> Result<Complex64, Error> {
    let label = format!("{MEASURED}[{bit}]");
    let missing = || {
        Error::new(
            ErrorKind::Protocol,
            format!("nothing was measured into {label}"),
        )
    };
    let result = results.get(&label).ok_or_else(missing)?;
    match &result.values {
        AcquisitionValues::Iq(values) if !values.is_empty() => {
            Ok(values.iter().sum::<Complex64>() / values.len() as f64)
        }
        _ => Err(missing()),
    }
}

fn store_fits(record: &mut Record, node: &Node, fits: &Fits) {
    for (fit, field) in node.stored {
        if let Some(fit) = fits.get(*fit) {
            set_value(record, field, json!(fit.value));
            if let Some(error) = fit.error {
                set_value(record, &format!("{field}{ERROR_SUFFIX}"), json!(error));
            }
        }
    }
}

fn write_file(path: &Path, text: &str) -> Result<(), Error> {
    fs::write(path, text)
        .map_err(|error| Error::new(ErrorKind::Io, format!("{}: {error}", path.display())))
}
