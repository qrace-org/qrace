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
use std::sync::{Arc, Mutex, MutexGuard};

use num_complex::Complex64;
use rfqontrol::qblox::{
    AcquisitionResult, AcquisitionValues, Cluster, CompiledInstructions, InstrumentDescription,
};
use rfqontrol::schedule::{ConversionOptions, Input, QuantumDevice};
use rfqontrol::spirack::{ModuleType, Ramp, RampControl, SpiRack};
use serde_json::{Value, json};

use crate::config::{SessionConfig, SpiDac};
use crate::device_file::{self, Readout, get_device_file, get_device_file_with};
use crate::fit::{Axis, Dataset, Values, Variable, dataset};
use crate::nodes::{Element, Graph, Node};
use crate::state::{
    DeviceState, ERROR_SUFFIX, Record, Status, get_number, get_value, merge, remove_value,
    set_value,
};
use crate::{Error, ErrorKind, Fits};

/// Where the readout frequency starts before it is calibrated: the resonator's in the device configuration.
const RESONATOR_FREQUENCY: &str = "VNA_frequency";
const READOUT_FREQUENCY: &str = "clock_freqs:readout";
/// Where each transition's drive frequency starts before it is calibrated: the qubit's in the device
/// configuration.
const DRIVE_FREQUENCIES: [(&str, &str); 2] = [
    ("VNA_f01_frequency", "clock_freqs:f01"),
    ("VNA_f12_frequency", "clock_freqs:f12"),
];
/// The axis of a node's shots, before the element's name.
const SHOTS: &str = "shots";
/// The bits each node's program measures into.
const MEASURED: &str = "measured";
/// The results of a run, in its folder.
const RESULTS_FILE: &str = "results.json";
const REPETITIONS: &str = "repetitions";
/// The acquisitions a QRM's sequencers hold together, each repetition of each point one.
const MAX_BINS: u64 = 3_000_000;
/// The prefix of an element's variable in a dataset, as tergite-tuner names it: `yq06`.
const VARIABLE_PREFIX: &str = "y";
/// The axis of a coupler node's currents, before the element's name, as tergite-tuner names it.
const CURRENTS: &str = "dc_currents";
/// What a coupler node's qubit has its coupler's record under.
const COUPLER: &str = "coupler";
/// What a coupler node's dataset keeps its coupler's record as, in each of its qubits' attributes.
pub const COUPLER_STATE: &str = "coupler_state";
/// The current a coupler is parked at.
const PARKING_CURRENT: &str = "parking_current";
/// The fields of a coupler's record that name its qubits.
const ROLES: [&str; 2] = ["control_qubit", "target_qubit"];

/// A calibration session: the device state, and the clusters it opened. Calls block, and a session is used by
/// one thread at a time.
pub struct Session {
    config: SessionConfig,
    state: DeviceState,
    clusters: BTreeMap<String, Cluster>,
    /// The SPI rack of the couplers' currents, if the session has couplers.
    rack: Option<SpiRack>,
    graph: Graph,
    tuning: Arc<Mutex<Tuning>>,
}

/// Whether a tune runs, and whether it was asked to stop: one lock for both, so that a stop is never
/// kept for a tune that has ended.
#[derive(Debug, Default)]
struct Tuning {
    is_running: bool,
    is_stopped: bool,
}

/// Stops a session's tune before its next node, and a tune's or `run_node`'s coupler node before its next
/// current. It may be cloned and sent to another thread.
#[derive(Clone)]
pub struct Stopper {
    tuning: Arc<Mutex<Tuning>>,
    ramps: Option<RampControl>,
}

impl std::fmt::Debug for Stopper {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Stopper").finish_non_exhaustive()
    }
}

impl Stopper {
    /// Asks the tune or `run_node` in hand to stop before its next node, or a coupler node's next current; a
    /// current ramping stops where it is, and is put back. While neither runs, it does nothing.
    pub fn stop(&self) {
        let mut tuning = lock(&self.tuning);
        tuning.is_stopped = tuning.is_running;
        if tuning.is_stopped
            && let Some(ramps) = &self.ramps
        {
            ramps.stop();
        }
    }
}

/// How a tune goes, as each node starts and ends.
#[derive(Debug)]
pub enum Progress<'a> {
    /// A node starts, for these qubits or couplers.
    Started {
        node: &'a str,
        elements: &'a [String],
    },
    Finished {
        node: &'a str,
        run: &'a NodeRun,
    },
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
    /// to each cluster, and to the SPI rack if there are couplers. The session runs this library's nodes.
    pub fn open(config: SessionConfig) -> Result<Self, Error> {
        Self::open_with(config, Graph::default())
    }

    /// As `open`, with the nodes of `graph`: this library's with the caller's own, or with what they run
    /// after changed. The configuration's `depends_on` is laid over it.
    pub fn open_with(config: SessionConfig, mut graph: Graph) -> Result<Self, Error> {
        check_qubits(&config)?;
        check_couplers(&config)?;
        check_clusters(&config)?;
        for (node, depends_on) in &config.depends_on {
            let depends_on: Vec<&str> = depends_on.iter().map(String::as_str).collect();
            graph.set_depends_on(node, &depends_on)?;
        }
        for name in config.nodes.nodes.keys() {
            graph.get_node(name).map_err(|_| {
                Error::invalid_input(format!(
                    "the node configuration has a section {name}, which is not a node"
                ))
            })?;
        }
        let state = get_start_state(&config);
        check_roles(&config, &state)?;
        // A folder that cannot be written is found before anything is measured.
        if let Some(folder) = &config.output {
            fs::create_dir_all(folder).map_err(|error| {
                Error::new(ErrorKind::Io, format!("{}: {error}", folder.display()))
            })?;
            write_file(&folder.join(RESULTS_FILE), &state.to_json())?;
        }
        let clusters = (config.clusters.iter())
            .map(|(name, address)| Ok((name.clone(), Cluster::connect(address, config.timeout)?)))
            .collect::<Result<_, Error>>()?;
        let rack = match (&config.spi, config.couplers.is_empty()) {
            (Some(spi), false) => Some(connect_rack(spi, &config, &state)?),
            _ => None,
        };
        Ok(Self {
            config,
            state,
            clusters,
            rack,
            graph,
            tuning: Arc::default(),
        })
    }

    pub fn get_state(&self) -> &DeviceState {
        &self.state
    }

    /// Runs `node` for every qubit, or every coupler, of the session, analyses what it measured, and stores
    /// each element's fits or marks it not calibrated. An element that fails is in the run's `fits`; an error
    /// is returned only when nothing could be measured. A stop asked for by a [`Stopper`] ends a coupler
    /// node before its next current, with an error of kind `Stopped`; a qubit node runs to its end.
    pub fn run_node(&mut self, name: &str) -> Result<NodeRun, Error> {
        let node = self.graph.get_node(name)?;
        let elements = match node.element {
            Element::Qubit => self.config.qubits.clone(),
            Element::Coupler { .. } => self.config.couplers.clone(),
        };
        if elements.is_empty() {
            return Err(Error::invalid_input(format!(
                "{name} calibrates couplers, and the session has none"
            )));
        }
        *lock(&self.tuning) = Tuning {
            is_running: true,
            is_stopped: false,
        };
        let run = self.run_node_on(node, &elements);
        *lock(&self.tuning) = Tuning::default();
        run
    }

    /// Runs `target`, and the nodes it depends on first, for each element that is not calibrated for them.
    /// An element is run for a node once it is calibrated for each node the node depends on, a coupler for a
    /// qubit's node once both its qubits are: one that fails a node is not run for the nodes after it. Returns
    /// each node that ran, in order, with what it found.
    pub fn tune(&mut self, target: &str) -> Result<Vec<(String, NodeRun)>, Error> {
        self.tune_with(target, |_| {})
    }

    /// As `tune`, telling `on_progress` as each node starts and ends. A stop asked for by a [`Stopper`]
    /// while it runs ends it before the next node, with an error of kind `Stopped`; what the nodes before it
    /// stored is kept.
    pub fn tune_with(
        &mut self,
        target: &str,
        on_progress: impl FnMut(Progress<'_>),
    ) -> Result<Vec<(String, NodeRun)>, Error> {
        *lock(&self.tuning) = Tuning {
            is_running: true,
            is_stopped: false,
        };
        let runs = self.tune_inner(target, on_progress);
        *lock(&self.tuning) = Tuning::default();
        runs
    }

    fn tune_inner(
        &mut self,
        target: &str,
        mut on_progress: impl FnMut(Progress<'_>),
    ) -> Result<Vec<(String, NodeRun)>, Error> {
        let mut runs = Vec::new();
        for node in self.graph.get_ancestors(target)? {
            let depends_on = self.graph.get_depends_on(node.name)?;
            let is_calibrated = |element: &str, name: &str| {
                (self.state.cs.get(element)).and_then(|statuses| statuses.get(name))
                    == Some(&Status::Calibrated)
            };
            let candidates = match node.element {
                Element::Qubit => &self.config.qubits,
                Element::Coupler { .. } => &self.config.couplers,
            };
            let mut elements = Vec::new();
            for element in candidates {
                let mut is_ready = !is_calibrated(element, node.name);
                for name in depends_on {
                    let is_done = match (node.element, self.graph.get_node(name)?.element) {
                        (Element::Coupler { .. }, Element::Qubit) => {
                            (self.get_roles(element)?.iter())
                                .all(|qubit| is_calibrated(qubit, name))
                        }
                        _ => is_calibrated(element, name),
                    };
                    is_ready &= is_done;
                }
                if is_ready {
                    elements.push(element.clone());
                }
            }
            if elements.is_empty() {
                continue;
            }
            if lock(&self.tuning).is_stopped {
                return Err(Error::new(
                    ErrorKind::Stopped,
                    format!("the tune was stopped before {}", node.name),
                ));
            }
            on_progress(Progress::Started {
                node: node.name,
                elements: &elements,
            });
            let run = self.run_node_on(node, &elements)?;
            on_progress(Progress::Finished {
                node: node.name,
                run: &run,
            });
            runs.push((node.name.to_string(), run));
        }
        Ok(runs)
    }

    /// What stops a tune from another thread.
    pub fn get_stopper(&self) -> Stopper {
        Stopper {
            tuning: Arc::clone(&self.tuning),
            ramps: self.rack.as_ref().map(SpiRack::get_ramp_control),
        }
    }

    /// The device file of the device as calibrated: OpenPulse that a program of the caller's includes, as a
    /// node's does, to run the calibrated gates through rfqontrol. Each coupler's gates are on its control
    /// and target qubit, `cz` among them once it is calibrated.
    pub fn get_device_file(&self) -> Result<String, Error> {
        let records = get_records(&self.config.qubits, &self.state);
        let empty = Record::new();
        let mut couplers = Vec::new();
        for name in &self.config.couplers {
            let [control, target] = self.get_roles(name)?;
            let place = |qubit: &str| {
                (self.config.qubits.iter())
                    .position(|other| other == qubit)
                    .expect("open checks that a coupler's qubits are the session's")
            };
            couplers.push(device_file::Coupler {
                name,
                record: self.state.couplers.get(name).unwrap_or(&empty),
                control: place(&control),
                target: place(&target),
            });
        }
        get_device_file_with(&records, &couplers, Readout::Bits)
    }

    /// Runs `node` for `elements`; an error names the node.
    fn run_node_on(&mut self, node: &'static Node, elements: &[String]) -> Result<NodeRun, Error> {
        self.run_node_inner(node, elements).map_err(|mut error| {
            error.message = format!("{}: {}", node.name, error.message);
            error
        })
    }

    fn run_node_inner(
        &mut self,
        node: &'static Node,
        elements: &[String],
    ) -> Result<NodeRun, Error> {
        // A folder that cannot be written is found before the instruments run, not after.
        if let Some(folder) = &self.config.output {
            fs::create_dir_all(folder).map_err(|error| {
                Error::new(ErrorKind::Io, format!("{}: {error}", folder.display()))
            })?;
            write_file(&folder.join(RESULTS_FILE), &self.state.to_json())?;
            check_node_folder(&folder.join(node.name))?;
        }
        let (run, device_file) = match node.element {
            Element::Qubit => {
                let records = self.get_node_records(node, elements)?;
                let measured = self.measure(node, &records, &[], &[])?;
                let parts: Vec<DatasetElement> =
                    (records.iter().zip(measured.sweeps).zip(measured.values))
                        .map(|(((qubit, record), (_, points)), values)| DatasetElement {
                            key: qubit.clone(),
                            attributes: [("qubit".to_string(), json!(qubit))].into(),
                            record: record.clone(),
                            points,
                            values,
                        })
                        .collect();
                let dataset = get_dataset(node, node.sweeps, parts);
                let fits = (elements.iter())
                    .map(|qubit| (qubit.clone(), node.analyse_dataset(&dataset, qubit)))
                    .collect();
                (NodeRun { dataset, fits }, measured.device_file)
            }
            Element::Coupler { get_currents } => self.run_couplers(node, elements, get_currents)?,
        };
        let mut state = self.state.clone();
        store(&mut state, node, &run);
        self.write_run(node, &run, &device_file, &state)?;
        self.state = state;
        Ok(run)
    }

    /// Runs a coupler node: its couplers in rounds, none of whose couplers share a qubit, each round's
    /// qubits measured together at each of its couplers' currents. The dataset names each qubit's axes and
    /// variable by its coupler and itself, `<coupler>_<qubit>`, its attributes saying which is which.
    fn run_couplers(
        &mut self,
        node: &'static Node,
        couplers: &[String],
        get_currents: fn(&str, &Record) -> Result<Vec<f64>, Error>,
    ) -> Result<(NodeRun, String), Error> {
        let mut plans = Vec::new();
        for coupler in couplers {
            let record = self.get_coupler_record(node, coupler)?;
            let roles = self.get_roles(coupler)?;
            let currents = get_currents(coupler, &record)?;
            let dac = self.get_dac(coupler)?;
            if currents.is_empty()
                || !(currents.iter())
                    .all(|current| current.is_finite() && current.abs() <= dac.max_current)
            {
                return Err(Error::invalid_input(format!(
                    "{coupler} sweeps currents {currents:?}: give at least one, each within ±{} A, its DAC's \
                     max_current",
                    dac.max_current
                )));
            }
            plans.push((coupler.clone(), roles, currents, dac, record));
        }
        let mut rounds: Vec<Vec<usize>> = Vec::new();
        for (index, (_, roles, ..)) in plans.iter().enumerate() {
            let shares = |round: &Vec<usize>| {
                (round.iter())
                    .any(|other| plans[*other].1.iter().any(|qubit| roles.contains(qubit)))
            };
            match rounds.iter_mut().find(|round| !shares(round)) {
                Some(round) => round.push(index),
                None => rounds.push(vec![index]),
            }
        }
        for round in &rounds {
            let count = plans[round[0]].2.len();
            if let Some(index) = round.iter().find(|index| plans[**index].2.len() != count) {
                return Err(Error::invalid_input(format!(
                    "{} and {} are measured together and sweep {} and {} currents: give each as many",
                    plans[round[0]].0,
                    plans[*index].0,
                    count,
                    plans[*index].2.len()
                )));
            }
        }
        let mut parts = Vec::new();
        let mut device_file = None;
        for round in &rounds {
            let qubits: Vec<String> = (round.iter())
                .flat_map(|index| plans[*index].1.clone())
                .collect();
            let mut records = self.get_node_records(node, &qubits)?;
            // Each qubit reads its coupler's values under `coupler`, such as `coupler:cz_pulse_frequency`, and
            // its pair's under `control` and `target`.
            let pairs: Vec<Record> = records.iter().map(|(_, record)| record.clone()).collect();
            for (position, (_, record)) in records.iter_mut().enumerate() {
                let coupler = &plans[round[position / 2]].4;
                record.insert(COUPLER.into(), Value::Object(coupler.clone()));
                for (role, offset) in [("control", 0), ("target", 1)] {
                    let other = pairs[position / 2 * 2 + offset].clone();
                    record.insert(role.into(), Value::Object(other));
                }
            }
            let couplers: Vec<(String, Record)> = (round.iter())
                .map(|index| (plans[*index].0.clone(), plans[*index].4.clone()))
                .collect();
            let biases: Vec<(SpiDac, Vec<f64>)> = (round.iter())
                .map(|index| (plans[*index].3, plans[*index].2.clone()))
                .collect();
            let measured = self.measure(node, &records, &couplers, &biases)?;
            device_file.get_or_insert(measured.device_file);
            let elements = records
                .into_iter()
                .zip(measured.sweeps)
                .zip(measured.values);
            for (position, (((qubit, record), (_, points)), values)) in elements.enumerate() {
                let (coupler, _, currents, _, coupler_record) = &plans[round[position / 2]];
                let role = ["control", "target"][position % 2];
                parts.push(DatasetElement {
                    key: format!("{coupler}_{qubit}"),
                    attributes: [
                        ("qubit".to_string(), json!(qubit)),
                        ("coupler".to_string(), json!(coupler)),
                        ("role".to_string(), json!(role)),
                        (
                            COUPLER_STATE.to_string(),
                            Value::Object(coupler_record.clone()),
                        ),
                    ]
                    .into(),
                    record,
                    points: [vec![currents.clone()], points].concat(),
                    values,
                });
            }
        }
        let names = [&[CURRENTS][..], node.sweeps].concat();
        let mut dataset = get_dataset(node, &names, parts);
        dataset
            .attributes
            .insert("couplers".into(), json!(couplers));
        let fits = (couplers.iter())
            .map(|coupler| (coupler.clone(), node.analyse_dataset(&dataset, coupler)))
            .collect();
        let device_file = device_file.expect("a node has a coupler, so a round");
        Ok((NodeRun { dataset, fits }, device_file))
    }

    /// Compiles the node's runs for `records`, each before any runs, and runs them: at each step of the
    /// `biases`, each a coupler's DAC and its currents, all of them once. The currents are put back after,
    /// however it ends. `couplers` are between the qubits of `records`, each between two in a row: the first
    /// its control and the second its target.
    fn measure(
        &mut self,
        node: &Node,
        records: &[(String, Record)],
        couplers: &[(String, Record)],
        biases: &[(SpiDac, Vec<f64>)],
    ) -> Result<Measured, Error> {
        let sweeps = get_sweeps(node, records, &self.config)?;
        let repetitions = self.get_repetitions(node, records)?;
        let outer = get_outer_points(node, &sweeps);
        let inner: Vec<Sweeps> = get_run_sweeps(node, &sweeps, &outer[0]);
        let bins = inner.len() as u64 * get_point_count(&inner) as u64 * u64::from(repetitions);
        if bins > MAX_BINS {
            return Err(Error::invalid_input(format!(
                "it would keep {bins} acquisitions, over the {MAX_BINS} a module holds: \
                 sweep fewer points or repeat fewer times"
            )));
        }
        // Each outer point is compiled before any runs, so that a program that does not compile runs
        // nothing.
        let device_files = (outer.iter())
            .map(|point| {
                let couplers: Vec<device_file::Coupler> = (couplers.iter().enumerate())
                    .map(|(index, (name, record))| device_file::Coupler {
                        name,
                        record,
                        control: 2 * index,
                        target: 2 * index + 1,
                    })
                    .collect();
                let records = get_run_records(node, records, &sweeps, point);
                get_device_file_with(&records, &couplers, Readout::Iq)
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let compiled = (outer.iter().zip(&device_files))
            .map(|(point, device_file)| {
                let run_sweeps = get_run_sweeps(node, &sweeps, point);
                let run_records = get_run_records(node, records, &sweeps, point);
                let inputs = get_inputs(node, &run_records, &run_sweeps)?;
                compile(
                    node,
                    &run_sweeps,
                    &inputs,
                    device_file,
                    repetitions,
                    &self.config,
                )
                .map_err(|error| match node.outer_sweeps {
                    0 => error,
                    _ => Error::new(
                        error.kind,
                        format!(
                            "the run of {}: {}",
                            get_run_name(node, &run_sweeps),
                            error.message
                        ),
                    ),
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let count = get_point_count(&inner);
        let mut values = vec![Vec::new(); sweeps.len()];
        let previous = (biases.iter())
            .map(|(dac, _)| {
                self.get_rack()?
                    .get_current(dac.module, dac.dac)
                    .map_err(Error::from)
            })
            .collect::<Result<Vec<f64>, Error>>()?;
        let steps = biases.first().map_or(1, |(_, currents)| currents.len());
        let mut measured = Ok(());
        for step in 0..steps {
            measured = self.measure_step(node, &compiled, biases, step, count, &mut values);
            if measured.is_err() {
                break;
            }
        }
        if !biases.is_empty() {
            let put_back = (biases.iter().zip(&previous)).try_for_each(|((dac, _), current)| {
                Ok::<_, Error>(
                    self.get_rack()?
                        .set_current(dac.module, dac.dac, *current)?,
                )
            });
            if let Err(error) = put_back {
                return Err(match measured {
                    Ok(()) => error,
                    Err(first) => Error::new(
                        first.kind,
                        format!(
                            "{}; then putting the currents back: {}",
                            first.message, error.message
                        ),
                    ),
                });
            }
        }
        measured?;
        Ok(Measured {
            sweeps,
            values,
            // The run's folder keeps the device file of the first run.
            device_file: device_files.into_iter().next().expect("a node has a run"),
        })
    }

    /// Sets each bias to its current at `step`, unless the tune was stopped, and runs each program once.
    fn measure_step(
        &mut self,
        node: &Node,
        compiled: &[CompiledInstructions],
        biases: &[(SpiDac, Vec<f64>)],
        step: usize,
        count: usize,
        values: &mut [Vec<Complex64>],
    ) -> Result<(), Error> {
        for (dac, currents) in biases {
            if lock(&self.tuning).is_stopped {
                return Err(Error::new(
                    ErrorKind::Stopped,
                    format!("the tune was stopped at the current {}", currents[step]),
                ));
            }
            self.get_rack()?
                .set_current(dac.module, dac.dac, currents[step])?;
        }
        for compiled in compiled {
            let results = self.run(compiled)?;
            for (element, values) in values.iter_mut().enumerate() {
                for point in 0..count {
                    let shots = get_shots(&results, element * count + point)?;
                    if node.keeps_shots {
                        values.extend_from_slice(shots);
                    } else {
                        values.push(shots.iter().sum::<Complex64>() / shots.len() as f64);
                    }
                }
            }
        }
        Ok(())
    }

    fn get_rack(&mut self) -> Result<&mut SpiRack, Error> {
        self.rack
            .as_mut()
            .ok_or_else(|| Error::invalid_input("the session has no SPI rack: give it couplers"))
    }

    /// The DAC that biases `coupler`.
    fn get_dac(&self, coupler: &str) -> Result<SpiDac, Error> {
        (self.config.spi.as_ref())
            .and_then(|spi| spi.dacs.get(coupler))
            .copied()
            .ok_or_else(|| Error::invalid_input(format!("the SPI configuration has no {coupler}")))
    }

    /// A coupler's control and target qubit, from its record.
    fn get_roles(&self, coupler: &str) -> Result<[String; 2], Error> {
        let record = self.state.couplers.get(coupler);
        let get = |role: &str| {
            (record.and_then(|record| get_value(record, role)))
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| Error::invalid_input(format!("{coupler} has no {role}")))
        };
        Ok([get(ROLES[0])?, get(ROLES[1])?])
    }

    /// A coupler's record with the node's configuration over it, which gives only the node's settings and
    /// the coupler's own values.
    fn get_coupler_record(&self, node: &Node, coupler: &str) -> Result<Record, Error> {
        let mut record = self
            .state
            .couplers
            .get(coupler)
            .cloned()
            .unwrap_or_default();
        let own = (self.config.nodes.nodes.get(node.name))
            .and_then(|sections| sections.get(coupler))
            .cloned()
            .unwrap_or_default();
        for path in get_paths(&own) {
            if !node.settings.contains(&path.as_str()) && get_value(&record, &path).is_none() {
                return Err(Error::invalid_input(format!(
                    "the node configuration gives {path} for {coupler} in {}: it is neither a setting of \
                     the node's ({}) nor a value {coupler} has",
                    node.name,
                    node.settings.join(", ")
                )));
            }
        }
        merge(
            &mut record,
            &self.config.nodes.get_overrides(node.name, coupler),
        );
        Ok(record)
    }

    /// Each qubit's record with the node's configuration over it. A value the configuration gives must be a
    /// setting of the node's or one the qubit has, so a misspelt name is not ignored.
    fn get_node_records(
        &self,
        node: &Node,
        qubits: &[String],
    ) -> Result<Vec<(String, Record)>, Error> {
        (qubits.iter())
            .map(|qubit| {
                let mut record = self.state.transmons.get(qubit).cloned().unwrap_or_default();
                let overrides = self.config.nodes.get_overrides(node.name, qubit);
                for path in get_paths(&overrides) {
                    let is_setting = node.settings.contains(&path.as_str()) || path == REPETITIONS;
                    let is_known = device_file::FIELDS.contains(&path.as_str());
                    if !is_setting && !is_known && get_value(&record, &path).is_none() {
                        return Err(Error::invalid_input(format!(
                            "the node configuration gives {path} for {qubit} in {}: it is neither a \
                             setting of the node's ({}), nor a value of the device file, nor one {qubit} has",
                            node.name,
                            [node.settings, &[REPETITIONS]].concat().join(", ")
                        )));
                    }
                }
                merge(&mut record, &overrides);
                for path in node.needs {
                    get_number(&record, qubit, path)?;
                }
                Ok((qubit.clone(), record))
            })
            .collect()
    }

    fn get_repetitions(&self, node: &Node, records: &[(String, Record)]) -> Result<u32, Error> {
        for (qubit, _) in records {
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
        let repetitions = get_number(&overrides, "the all section", REPETITIONS)?;
        if repetitions < 1.0 || repetitions.fract() != 0.0 || repetitions > f64::from(u32::MAX) {
            return Err(Error::invalid_input(format!(
                "repetitions is {repetitions}, not a whole number above 0"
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
        check_node_folder(&node_folder)?;
        if node_folder.exists() {
            fs::remove_dir_all(&node_folder).map_err(|error| {
                Error::new(ErrorKind::Io, format!("{}: {error}", node_folder.display()))
            })?;
        }
        dataset::write(&run.dataset, &node_folder)?;
        write_file(&node_folder.join(device_file::FILE_NAME), device_file)?;
        // The device as calibrated so far, for programs of the caller's. A qubit without the values of a
        // measurement yet has none.
        if let Ok(text) = get_device_file(&get_records(&self.config.qubits, state), Readout::Bits) {
            write_file(&folder.join(device_file::FILE_NAME), &text)?;
        }
        write_file(&folder.join(RESULTS_FILE), &state.to_json())
    }
}

/// The lock's value: a panic while it was held leaves nothing half done in it.
fn lock(tuning: &Mutex<Tuning>) -> MutexGuard<'_, Tuning> {
    tuning
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A node's folder is replaced only if a run wrote it: one holding no dataset is someone else's.
fn check_node_folder(folder: &Path) -> Result<(), Error> {
    if folder.exists() && !folder.join(dataset::DESCRIPTION_FILE).exists() {
        return Err(Error::new(
            ErrorKind::Io,
            format!(
                "{} holds no dataset, so it is not a run's and is not replaced: move it",
                folder.display()
            ),
        ));
    }
    Ok(())
}

/// Each qubit's record in `state`, of those it has.
fn get_records(qubits: &[String], state: &DeviceState) -> Vec<(String, Record)> {
    (qubits.iter())
        .filter_map(|qubit| Some((qubit.clone(), state.transmons.get(qubit)?.clone())))
        .collect()
}

/// Stores each element's fits, or marks it not calibrated. An element that fails keeps what it had.
fn store(state: &mut DeviceState, node: &Node, run: &NodeRun) {
    for (element, fits) in &run.fits {
        let status = match fits {
            Ok(fits) => {
                let records = match node.element {
                    Element::Qubit => &mut state.transmons,
                    Element::Coupler { .. } => &mut state.couplers,
                };
                let record = records.entry(element.clone()).or_default();
                store_fits(record, node, fits);
                Status::Calibrated
            }
            Err(_) => Status::NotCalibrated,
        };
        let statuses = state.cs.entry(element.clone()).or_default();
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
        if !config.device.qubits.contains_key(qubit) {
            return Err(Error::invalid_input(format!(
                "{qubit} is not a qubit of the device configuration"
            )));
        }
    }
    Ok(())
}

/// Each coupler is the device configuration's, named once, of two different qubits of the session, and has a
/// DAC of its own in the SPI configuration.
/// That each coupler's control_qubit and target_qubit, of the device configuration with `start` over it, are
/// two different qubits of the session.
fn check_roles(config: &SessionConfig, state: &DeviceState) -> Result<(), Error> {
    for coupler in &config.couplers {
        let record = state.couplers.get(coupler);
        let mut qubits = Vec::new();
        for role in ROLES {
            let value = record.and_then(|record| get_value(record, role));
            let Some(qubit) = value.and_then(Value::as_str) else {
                return Err(Error::invalid_input(format!(
                    "{coupler}'s {role} is {}: give the name of a qubit of the session",
                    value.map_or("not given".to_string(), Value::to_string)
                )));
            };
            if !config.qubits.iter().any(|name| name == qubit) {
                return Err(Error::invalid_input(format!(
                    "{coupler}'s {role} is {qubit}, which is not a qubit of the session ({}): add it",
                    config.qubits.join(", ")
                )));
            }
            qubits.push(qubit);
        }
        if qubits[0] == qubits[1] {
            return Err(Error::invalid_input(format!(
                "{coupler}'s control_qubit and target_qubit are both {}: give two different qubits",
                qubits[0]
            )));
        }
    }
    Ok(())
}

fn check_couplers(config: &SessionConfig) -> Result<(), Error> {
    if config.couplers.is_empty() {
        return Ok(());
    }
    let Some(spi) = &config.spi else {
        return Err(Error::invalid_input(
            "the session has couplers and no SPI configuration: give one",
        ));
    };
    for (index, coupler) in config.couplers.iter().enumerate() {
        if config.couplers[..index].contains(coupler) {
            return Err(Error::invalid_input(format!("{coupler} is named twice")));
        }
        if !config.device.couplers.contains_key(coupler) {
            return Err(Error::invalid_input(format!(
                "{coupler} is not a coupler of the device configuration"
            )));
        }
        let Some(dac) = spi.dacs.get(coupler) else {
            return Err(Error::invalid_input(format!(
                "the SPI configuration has no {coupler}"
            )));
        };
        for other in &config.couplers[..index] {
            if spi
                .dacs
                .get(other)
                .is_some_and(|other| (other.module, other.dac) == (dac.module, dac.dac))
            {
                return Err(Error::invalid_input(format!(
                    "{coupler} and {other} are on one DAC: give each its own"
                )));
            }
        }
    }
    Ok(())
}

/// The SPI rack, with the S4g of each coupler's DAC, and each DAC's ramp.
/// The SPI rack of the couplers, each DAC ramping as the SPI configuration says, and each coupler with a
/// `parking_current` parked at it, as tergite-tuner parks them for the session.
fn connect_rack(
    spi: &crate::config::SpiConfig,
    config: &SessionConfig,
    state: &DeviceState,
) -> Result<SpiRack, Error> {
    let mut parked = Vec::new();
    for coupler in &config.couplers {
        let dac = spi.dacs[coupler];
        let Some(record) = state.couplers.get(coupler) else {
            continue;
        };
        if get_value(record, PARKING_CURRENT).is_some() {
            let current = get_number(record, coupler, PARKING_CURRENT)?;
            if current.abs() > dac.max_current {
                return Err(Error::invalid_input(format!(
                    "{coupler} {PARKING_CURRENT} is {current} A, beyond its DAC's max_current, ±{} A",
                    dac.max_current
                )));
            }
            parked.push((dac, current));
        }
    }
    let mut rack = SpiRack::connect(&spi.port, config.timeout)?;
    let dacs: Vec<&SpiDac> = (config.couplers.iter())
        .filter_map(|coupler| spi.dacs.get(coupler))
        .collect();
    let mut modules: Vec<u8> = dacs.iter().map(|dac| dac.module).collect();
    modules.sort_unstable();
    modules.dedup();
    for module in modules {
        rack.add_spi_module(module, ModuleType::S4g)?;
    }
    for dac in dacs {
        let ramp = Ramp {
            rate: dac.ramp_rate,
            max_step: dac.ramp_max_step,
        };
        rack.set_ramp(dac.module, dac.dac, Some(ramp))?;
    }
    for (dac, current) in parked {
        rack.set_current(dac.module, dac.dac, current)?;
    }
    Ok(rack)
}

/// Each cluster of the hardware configuration must have an address, and the timeout must be above 0.
fn check_clusters(config: &SessionConfig) -> Result<(), Error> {
    for (name, description) in &config.hardware.hardware_description {
        if matches!(description, InstrumentDescription::Cluster(_))
            && !config.clusters.contains_key(name)
        {
            return Err(Error::invalid_input(format!(
                "the hardware configuration's cluster {name} has no address"
            )));
        }
    }
    if config.timeout.is_zero() {
        return Err(Error::invalid_input("the timeout is 0: give one above 0"));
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
        for (from, field) in DRIVE_FREQUENCIES {
            if let Some(frequency) = record.get(from).cloned() {
                set_value(&mut record, field, frequency);
            }
        }
        state.transmons.insert(qubit.clone(), record);
    }
    for coupler in &config.couplers {
        let record = config
            .device
            .couplers
            .get(coupler)
            .cloned()
            .unwrap_or_default();
        state.couplers.insert(coupler.clone(), record);
    }
    if let Some(start) = &config.start {
        state.load(start);
    }
    state
}

/// A qubit's points of each sweep of a node.
type Sweeps = (String, Vec<Vec<f64>>);

/// Each qubit's points of each sweep, all as many.
fn get_sweeps(
    node: &Node,
    records: &[(String, Record)],
    config: &SessionConfig,
) -> Result<Vec<Sweeps>, Error> {
    let sweeps = (records.iter())
        .map(|(qubit, record)| {
            Ok((
                qubit.clone(),
                (node.get_points)(qubit, record, &config.device)?,
            ))
        })
        .collect::<Result<Vec<_>, Error>>()?;
    let get_counts = |points: &[Vec<f64>]| points.iter().map(Vec::len).collect::<Vec<_>>();
    let counts: Vec<Vec<usize>> = sweeps
        .iter()
        .map(|(_, points)| get_counts(points))
        .collect();
    if let Some((qubit, points)) =
        (sweeps.iter()).find(|(_, points)| points.iter().any(Vec::is_empty))
    {
        let empty: Vec<&str> = (node.sweeps.iter().zip(points))
            .filter(|(_, points)| points.is_empty())
            .map(|(name, _)| *name)
            .collect();
        return Err(Error::invalid_input(format!(
            "it sweeps no points of {empty:?} for {qubit}: each sweep needs at least one"
        )));
    }
    if counts.windows(2).any(|pair| pair[0] != pair[1]) || counts[0].len() != node.sweeps.len() {
        return Err(Error::invalid_input(format!(
            "it sweeps {counts:?} points for the qubits: each must sweep as many"
        )));
    }
    Ok(sweeps)
}

/// The index of each outer point, the first sweep slowest; one of none where the node has no outer sweeps.
fn get_outer_points(node: &Node, sweeps: &[Sweeps]) -> Vec<Vec<usize>> {
    let counts: Vec<usize> = sweeps[0].1[..node.outer_sweeps]
        .iter()
        .map(Vec::len)
        .collect();
    let mut points = vec![Vec::new()];
    for count in counts {
        points = (points.into_iter())
            .flat_map(|point| {
                (0..count).map(move |index| {
                    let mut point = point.clone();
                    point.push(index);
                    point
                })
            })
            .collect();
    }
    points
}

/// Each qubit's record for one run: the node's outer fields set to the run's points.
fn get_run_records(
    node: &Node,
    records: &[(String, Record)],
    sweeps: &[Sweeps],
    outer: &[usize],
) -> Vec<(String, Record)> {
    (records.iter().zip(sweeps))
        .map(|((qubit, record), (_, points))| {
            let mut record = record.clone();
            for (field, from) in node.reads_from {
                if let Some(value) = get_value(&record, from).cloned() {
                    crate::state::set_value(&mut record, field, value);
                }
            }
            for (sweep, field) in node.outer_fields {
                let index = node.sweeps.iter().position(|name| name == sweep);
                if let Some(&point) = index.and_then(|index| outer.get(index)) {
                    let value = points[index.expect("found above")][point];
                    crate::state::set_value(&mut record, field, json!(value));
                }
            }
            (qubit.clone(), record)
        })
        .collect()
}

/// The sweeps of one run: each outer sweep cut to its point at `outer`, the inner ones whole.
fn get_run_sweeps(node: &Node, sweeps: &[Sweeps], outer: &[usize]) -> Vec<Sweeps> {
    (sweeps.iter())
        .map(|(qubit, points)| {
            let points = (points.iter().enumerate())
                .map(|(index, values)| match outer.get(index) {
                    Some(&point) if index < node.outer_sweeps => vec![values[point]],
                    _ => values.clone(),
                })
                .collect();
            (qubit.clone(), points)
        })
        .collect()
}

/// How many points a qubit has: the product of its sweeps'.
fn get_point_count(sweeps: &[Sweeps]) -> usize {
    sweeps[0].1.iter().map(Vec::len).product()
}

/// A run's inputs besides its sweeps: each an array over the elements, padded with 0 to the longest.
fn get_inputs(
    node: &Node,
    records: &[(String, Record)],
    sweeps: &[Sweeps],
) -> Result<Vec<(String, Value)>, Error> {
    let Some(get) = node.get_inputs else {
        return Ok(Vec::new());
    };
    let mut names: Vec<&'static str> = Vec::new();
    let mut arrays: Vec<Vec<Vec<f64>>> = Vec::new();
    for (element, ((qubit, record), (_, points))) in records.iter().zip(sweeps).enumerate() {
        let inputs = get(qubit, record, points)?;
        let these: Vec<&str> = inputs.iter().map(|(name, _)| *name).collect();
        if element == 0 {
            names = these.clone();
            arrays = vec![Vec::new(); names.len()];
        }
        if these != names {
            return Err(Error::invalid_input(format!(
                "{qubit}'s inputs are {these:?}, where the first element's are {names:?}"
            )));
        }
        for (array, (_, values)) in arrays.iter_mut().zip(inputs) {
            array.push(values);
        }
    }
    for (index, name) in names.iter().enumerate() {
        let is_taken = names[..index].contains(name)
            || ["elements", "points"].contains(name)
            || (node.sweeps.iter())
                .any(|sweep| *name == *sweep || *name == format!("{sweep}_points"));
        if is_taken || !is_identifier(name) {
            return Err(Error::invalid_input(format!(
                "{}'s inputs name {name:?}: an input's name is an identifier that no other input, sweep, \
                 elements or points takes",
                node.name
            )));
        }
    }
    let mut inputs = Vec::new();
    for (name, mut array) in names.into_iter().zip(arrays) {
        // An array of OpenQASM has at least one element in each dimension.
        let length = array.iter().map(Vec::len).max().unwrap_or(0).max(1);
        for values in &mut array {
            values.resize(length, 0.0);
        }
        inputs.push((name.to_string(), json!(array)));
        inputs.push((format!("{name}_points"), json!(length)));
    }
    Ok(inputs)
}

/// Whether `name` is an identifier of OpenQASM: a letter or `_`, then letters, digits and `_`.
fn is_identifier(name: &str) -> bool {
    let mut characters = name.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

/// Where a run is in the node's outer sweeps, for its errors: each outer sweep's value of each qubit.
fn get_run_name(node: &Node, sweeps: &[Sweeps]) -> String {
    (node.sweeps[..node.outer_sweeps].iter().enumerate())
        .map(|(index, name)| {
            let values: Vec<String> = (sweeps.iter())
                .map(|(qubit, points)| format!("{qubit} {}", points[index][0]))
                .collect();
            format!("{name} {}", values.join(", "))
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn compile(
    node: &Node,
    sweeps: &[Sweeps],
    extra: &[(String, Value)],
    device_file: &str,
    repetitions: u32,
    config: &SessionConfig,
) -> Result<CompiledInstructions, Error> {
    let mut options = ConversionOptions::default();
    options
        .includes
        .insert(device_file::FILE_NAME.into(), device_file.into());
    let mut inputs = vec![
        ("elements".to_string(), json!(sweeps.len())),
        ("points".to_string(), json!(get_point_count(sweeps))),
    ];
    for (index, name) in node.sweeps.iter().enumerate() {
        let values: Vec<&Vec<f64>> = sweeps.iter().map(|(_, points)| &points[index]).collect();
        inputs.push((name.to_string(), json!(values)));
        if node.sweeps.len() > 1 {
            inputs.push((format!("{name}_points"), json!(values[0].len())));
        }
    }
    inputs.extend_from_slice(extra);
    for (name, value) in inputs {
        let input: Input = serde_json::from_value(value)
            .map_err(|error| Error::invalid_input(format!("the input {name}: {error}")))?;
        options.inputs.insert(name, input);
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

/// What a node measured of its elements, and the device file of its first run.
struct Measured {
    sweeps: Vec<Sweeps>,
    values: Vec<Vec<Complex64>>,
    device_file: String,
}

/// One element of a dataset: its name in it, its variable's attributes, and what was measured.
struct DatasetElement {
    key: String,
    attributes: BTreeMap<String, Value>,
    record: Record,
    points: Vec<Vec<f64>>,
    values: Vec<Complex64>,
}

/// What was measured at each point, averaged over the repetitions: an axis of each sweep in `names` and a
/// variable for each element.
fn get_dataset(node: &Node, names: &[&str], elements: Vec<DatasetElement>) -> Dataset {
    let mut dataset = Dataset::default();
    dataset.attributes.insert("name".into(), json!(node.name));
    let keys: Vec<&String> = elements.iter().map(|element| &element.key).collect();
    dataset.attributes.insert("elements".into(), json!(keys));
    for element in elements {
        let DatasetElement {
            key,
            attributes,
            record,
            points,
            values,
        } = element;
        let mut kept = attributes.clone();
        for field in node.keeps_fields {
            if let Some(value) = get_value(&record, field) {
                kept.insert(field.to_string(), value.clone());
            }
        }
        let mut axes = Vec::new();
        for (name, points) in names.iter().zip(&points) {
            let axis = format!("{name}{key}");
            let values_axis = Axis {
                values: points.clone(),
                attributes: attributes.clone(),
            };
            dataset.axes.insert(axis.clone(), values_axis);
            axes.push(axis);
        }
        if node.keeps_shots {
            let count = values.len() / points.iter().map(Vec::len).product::<usize>().max(1);
            let axis = format!("{SHOTS}{key}");
            let shots = Axis {
                values: (0..count).map(|shot| shot as f64).collect(),
                attributes: attributes.clone(),
            };
            dataset.axes.insert(axis.clone(), shots);
            axes.push(axis);
        }
        let variable = Variable {
            axes,
            values: Values::Complex(values),
            attributes: kept,
        };
        dataset
            .variables
            .insert(format!("{VARIABLE_PREFIX}{key}"), variable);
    }
    dataset
}

/// Each repetition's measurement into a bit of `measured`.
fn get_shots(
    results: &BTreeMap<String, AcquisitionResult>,
    bit: usize,
) -> Result<&[Complex64], Error> {
    let label = format!("{MEASURED}[{bit}]");
    let missing = || {
        Error::new(
            ErrorKind::Protocol,
            format!("nothing was measured into {label}"),
        )
    };
    let result = results.get(&label).ok_or_else(missing)?;
    match &result.values {
        AcquisitionValues::Iq(values) if !values.is_empty() => Ok(values),
        _ => Err(missing()),
    }
}

/// The colon-separated path of each value that is not a table.
fn get_paths(record: &Record) -> Vec<String> {
    let mut paths = Vec::new();
    for (name, value) in record {
        match value {
            Value::Object(table) => {
                paths.extend(
                    get_paths(table)
                        .into_iter()
                        .map(|path| format!("{name}:{path}")),
                );
            }
            _ => paths.push(name.clone()),
        }
    }
    paths
}

/// Stores each of the node's fits; a field whose fit the run did not find, or found with no error, loses
/// what an earlier run stored, which it no longer stands beside. A list is fits `<fit>[]`, its length, and
/// `<fit>[<index>]`, each item, stored as an array.
fn store_fits(record: &mut Record, node: &Node, fits: &Fits) {
    for (fit, field) in node.stored {
        let error_field = format!("{field}{ERROR_SUFFIX}");
        if let Some(count) = fits.get(&format!("{fit}[]")) {
            let items: Vec<Option<&crate::Fit>> = (0..count.value as usize)
                .map(|index| fits.get(&format!("{fit}[{index}]")))
                .collect();
            let values: Vec<f64> = items.iter().flatten().map(|item| item.value).collect();
            set_value(record, field, json!(values));
            let errors: Vec<f64> = items
                .iter()
                .flatten()
                .filter_map(|item| item.error)
                .collect();
            match errors.len() == values.len() && !values.is_empty() {
                true => set_value(record, &error_field, json!(errors)),
                false => remove_value(record, &error_field),
            }
            continue;
        }
        match fits.get(*fit) {
            Some(fit) => {
                set_value(record, field, json!(fit.value));
                match fit.error {
                    Some(error) => set_value(record, &error_field, json!(error)),
                    None => remove_value(record, &error_field),
                }
            }
            None => {
                remove_value(record, field);
                remove_value(record, &error_field);
            }
        }
    }
}

fn write_file(path: &Path, text: &str) -> Result<(), Error> {
    fs::write(path, text)
        .map_err(|error| Error::new(ErrorKind::Io, format!("{}: {error}", path.display())))
}
