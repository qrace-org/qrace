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

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use num_complex::Complex64;
use rfqontrol::qblox::{
    AcquisitionResult, AcquisitionValues, Cluster, CompiledInstructions, InstrumentDescription,
};
use rfqontrol::schedule::{ConversionOptions, Input, QuantumDevice, TimedSchedule, get_duration};
use rfqontrol::spirack::{ModuleType, Ramp, RampControl, SpiRack};
use serde_json::{Value, json};

use crate::config::{SessionConfig, SpiDac};
use crate::device_file::{self, Readout, get_device_file, get_device_file_with};
use crate::fit::{Axis, Dataset, Values, Variable, dataset};
use crate::nodes::common::get_points;
use crate::nodes::{Element, Graph, Node, Search, SearchAxis, Strategy, coupler_spectroscopy};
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
/// The settings of every node, in its all section, that say which qubits are measured apart: those a coupler
/// joins whose static ZZ is not known to be below `max_zz`, in hertz, and those with transition frequencies
/// closer than `min_detuning`.
const MAX_ZZ: &str = "max_zz";
const MIN_DETUNING: &str = "min_detuning";
/// Their defaults. A Ramsey of a qubit whose neighbour is in a superposition fits its frequency off by up to
/// half the ZZ; 10 kHz is below what a Ramsey of a few microseconds resolves. A drive of a few tens of
/// nanoseconds spans some tens of megahertz.
const DEFAULT_MAX_ZZ: f64 = 10e3;
const DEFAULT_MIN_DETUNING: f64 = 30e6;
/// The transitions whose frequencies a qubit's record may have.
const TRANSITIONS: [&str; 2] = ["clock_freqs:f01", "clock_freqs:f12"];
/// The acquisitions a QRM's sequencers hold together, each repetition of each point one.
const MAX_BINS: u64 = 3_000_000;
/// The prefix of an element's variable in a dataset, as tergite-tuner names it: `yq06`.
const VARIABLE_PREFIX: &str = "y";
/// The axis of a coupler node's currents, before the element's name, as tergite-tuner names it.
const CURRENTS: &str = "dc_currents";
/// What a coupler node's qubit has its coupler's record under.
const COUPLER: &str = "coupler";
/// A coupler node's settings of its search's stride and strategy.
const STRIDE: &str = "coarse_stride";
/// The fewest points a search's first pass measures: enough for the change between each two
/// neighbours to have a neighbouring change on either side, a trend to hold it against.
const FIRST_PASS: usize = 5;
const STRATEGY: &str = "search";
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
    /// Whether a coupler node is putting its currents back, which a stop does not interrupt.
    is_putting_back: bool,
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
    /// current ramping stops where it is, and is put back. A stop does not interrupt the currents being put
    /// back, so that a coupler is never left biased. While neither runs, it does nothing.
    pub fn stop(&self) {
        let mut tuning = lock(&self.tuning);
        tuning.is_stopped = tuning.is_running;
        if tuning.is_stopped
            && !tuning.is_putting_back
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
            let node = graph.get_node(name).map_err(|_| {
                Error::invalid_input(format!(
                    "the node configuration has a section {name}, which is not a node"
                ))
            })?;
            // A search's settings, and a coupler's currents around its parking current, are checked before
            // anything runs.
            if let Element::Coupler {
                search,
                get_currents,
            } = node.element
            {
                for coupler in &config.couplers {
                    let record = config.nodes.get_overrides(name, coupler);
                    if let Some(search) = search {
                        get_points(&record, coupler, STRIDE, 1.0, search.stride as f64)?;
                        get_strategy(&record, coupler, search.strategy)?;
                    }
                    let mut parked = config
                        .device
                        .couplers
                        .get(coupler)
                        .cloned()
                        .unwrap_or_default();
                    if node.is_parked() && parked.contains_key(PARKING_CURRENT) {
                        merge(&mut parked, &record);
                        get_currents(coupler, &parked).map_err(|mut error| {
                            error.message = format!("{name}: {}", error.message);
                            error
                        })?;
                    }
                }
            }
        }
        let state = get_start_state(&config);
        check_roles(&config, &state)?;
        // A folder that cannot be written is found before anything is measured.
        if let Some(folder) = &config.output {
            if folder.as_os_str().is_empty() {
                return Err(Error::invalid_input(
                    "the output is an empty path: give a folder, or none",
                ));
            }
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
        let elements = match node.element.is_coupler() {
            false => self.config.qubits.clone(),
            true => self.config.couplers.clone(),
        };
        if elements.is_empty() {
            return Err(Error::invalid_input(format!(
                "{name} calibrates couplers, and the session has none"
            )));
        }
        *lock(&self.tuning) = Tuning {
            is_running: true,
            is_stopped: false,
            is_putting_back: false,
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
            is_putting_back: false,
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
        // A node that parks a coupler elsewhere leaves its qubits to be calibrated again there, and the tune
        // goes over its nodes again from the first.
        'pass: loop {
            for node in self.graph.get_ancestors(target)? {
                let depends_on = self.graph.get_depends_on(node.name)?;
                let is_calibrated = |element: &str, name: &str| {
                    (self.state.cs.get(element)).and_then(|statuses| statuses.get(name))
                        == Some(&Status::Calibrated)
                };
                let candidates = match node.element.is_coupler() {
                    false => &self.config.qubits,
                    true => &self.config.couplers,
                };
                // A coupler's node waits for its qubits to be calibrated for every qubit node it runs after,
                // not only those it depends on itself: a coupler parked elsewhere leaves them to be calibrated
                // again.
                let qubit_ancestors: Vec<&str> = match node.element.is_coupler() {
                    false => Vec::new(),
                    true => (self.graph.get_ancestors(node.name)?.into_iter())
                        .filter(|other| matches!(other.element, Element::Qubit))
                        .map(|other| other.name)
                        .collect(),
                };
                let mut elements = Vec::new();
                for element in candidates {
                    let mut is_ready = !is_calibrated(element, node.name);
                    if node.element.is_coupler() {
                        for qubit in self.get_roles(element)? {
                            is_ready &= qubit_ancestors
                                .iter()
                                .all(|name| is_calibrated(&qubit, name));
                        }
                    }
                    for name in depends_on {
                        let is_done = match (node.element, self.graph.get_node(name)?.element) {
                            (coupler, Element::Qubit) if coupler.is_coupler() => {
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
                let parked = self.get_parking_currents();
                let run = self.run_node_on(node, &elements)?;
                on_progress(Progress::Finished {
                    node: node.name,
                    run: &run,
                });
                runs.push((node.name.to_string(), run));
                if self.get_parking_currents() != parked {
                    continue 'pass;
                }
            }
            break;
        }
        Ok(runs)
    }

    /// Runs `nodes` in the order given, each for every qubit, or every coupler, of the session, calibrated
    /// or not, whatever the graph says they depend on: as `run_node` each, but that a qubit or coupler that
    /// fails one is not run for the nodes after it, nor a coupler whose qubit fails one. A node left with
    /// none is skipped. Every name is checked before anything runs. Returns each node that ran, in order,
    /// with what it found.
    pub fn run_nodes(&mut self, nodes: &[&str]) -> Result<Vec<(String, NodeRun)>, Error> {
        self.run_nodes_with(nodes, |_| {})
    }

    /// As `run_nodes`, telling `on_progress` as each node starts and ends. A stop asked for by a
    /// [`Stopper`] while it runs ends it before the next node, or a coupler node before its next current,
    /// with an error of kind `Stopped`; what the nodes before it stored is kept.
    pub fn run_nodes_with(
        &mut self,
        nodes: &[&str],
        on_progress: impl FnMut(Progress<'_>),
    ) -> Result<Vec<(String, NodeRun)>, Error> {
        let nodes = (nodes.iter())
            .map(|name| self.graph.get_node(name))
            .collect::<Result<Vec<_>, _>>()?;
        if nodes.is_empty() {
            return Err(Error::invalid_input("no node is given to run"));
        }
        if let Some(node) = nodes.iter().find(|node| node.element.is_coupler())
            && self.config.couplers.is_empty()
        {
            return Err(Error::invalid_input(format!(
                "{} calibrates couplers, and the session has none",
                node.name
            )));
        }
        *lock(&self.tuning) = Tuning {
            is_running: true,
            is_stopped: false,
            is_putting_back: false,
        };
        let runs = self.run_nodes_inner(&nodes, on_progress);
        *lock(&self.tuning) = Tuning::default();
        runs
    }

    fn run_nodes_inner(
        &mut self,
        nodes: &[&'static Node],
        mut on_progress: impl FnMut(Progress<'_>),
    ) -> Result<Vec<(String, NodeRun)>, Error> {
        let mut runs = Vec::new();
        // The qubits and couplers that failed a node of these.
        let mut failed: BTreeSet<String> = BTreeSet::new();
        for node in nodes {
            let candidates = match node.element.is_coupler() {
                false => &self.config.qubits,
                true => &self.config.couplers,
            };
            let mut elements = Vec::new();
            for element in candidates {
                let mut is_ready = !failed.contains(element);
                if node.element.is_coupler() {
                    is_ready &=
                        !(self.get_roles(element)?.iter()).any(|qubit| failed.contains(qubit));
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
                    format!("the run was stopped before {}", node.name),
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
            for (element, fit) in &run.fits {
                if fit.is_err() {
                    failed.insert(element.clone());
                }
            }
            runs.push((node.name.to_string(), run));
        }
        Ok(runs)
    }

    /// Each coupler's parking current, as its state has it.
    fn get_parking_currents(&self) -> Vec<Option<f64>> {
        (self.config.couplers.iter())
            .map(|coupler| {
                (self.state.couplers.get(coupler))
                    .and_then(|record| record.get(PARKING_CURRENT))
                    .and_then(Value::as_f64)
            })
            .collect()
    }

    /// Marks what a coupler's new parking current leaves to be calibrated again: every node of its qubits,
    /// whose frequencies it moves; and the nodes of each coupler of those qubits that measure at or around
    /// its parking current, but `node`, which found it.
    fn set_parked(&mut self, node: &'static Node, coupler: &str) -> Result<(), Error> {
        let qubits = self.get_roles(coupler)?;
        let mut couplers = Vec::new();
        for other in &self.config.couplers {
            let roles = self.get_roles(other)?;
            if roles.iter().any(|qubit| qubits.contains(qubit)) {
                couplers.push(other.clone());
            }
        }
        let graph = &self.graph;
        let mut set = |element: &str, is_stale: &dyn Fn(&'static Node) -> bool| {
            if let Some(statuses) = self.state.cs.get_mut(element) {
                for (name, status) in statuses.iter_mut() {
                    if graph.get_node(name).is_ok_and(is_stale) {
                        *status = Status::NotCalibrated;
                    }
                }
            }
        };
        for qubit in &qubits {
            set(qubit, &|other| matches!(other.element, Element::Qubit));
        }
        for other in &couplers {
            set(other, &|other| other.name != node.name && other.is_parked());
        }
        Ok(())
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
                let measured = self.measure_apart(node, &records)?;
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
            Element::Coupler {
                get_currents,
                search,
            } => self.run_couplers(node, elements, get_currents, search)?,
            Element::CouplerFit => self.fit_couplers(node, elements)?,
        };
        let mut state = self.state.clone();
        store(&mut state, node, &run);
        self.write_run(node, &run, &device_file, &state)?;
        // A coupler whose parking current the node found is parked at it, as `open` parks it.
        let parked: Vec<(String, f64)> = (run.fits.iter())
            .filter(|(_, fits)| node.element.is_coupler() && fits.is_ok())
            .filter_map(|(coupler, _)| {
                let current = state
                    .couplers
                    .get(coupler)?
                    .get(PARKING_CURRENT)?
                    .as_f64()?;
                let before = (self.state.couplers.get(coupler))
                    .and_then(|record| record.get(PARKING_CURRENT))
                    .and_then(Value::as_f64);
                (before != Some(current)).then(|| (coupler.clone(), current))
            })
            .collect();
        // The coupler is ramped before the state says it is there, and never beyond its DAC's max_current,
        // whichever node stored the current.
        for (coupler, current) in &parked {
            let dac = self.get_dac(coupler)?;
            if current.abs() > dac.max_current {
                return Err(Error::invalid_input(format!(
                    "{} stores {coupler} {PARKING_CURRENT} as {current} A, beyond its DAC's max_current, ±{} \
                     A: the coupler stays where it is",
                    node.name, dac.max_current
                )));
            }
        }
        for (coupler, current) in &parked {
            let dac = self.get_dac(coupler)?;
            self.get_rack()?
                .set_current(dac.module, dac.dac, *current)?;
        }
        self.state = state;
        for (coupler, _) in parked {
            self.set_parked(node, &coupler)?;
        }
        Ok(run)
    }

    /// Runs a coupler node: its couplers in rounds, none of whose couplers share a qubit, each round's
    /// qubits measured together at each of its couplers' currents. The dataset names each qubit's axes and
    /// variable by its coupler and itself, `<coupler>_<qubit>`, its attributes saying which is which. A node
    /// with a search measures a part of its grid: see [`Search`].
    fn run_couplers(
        &mut self,
        node: &'static Node,
        couplers: &[String],
        get_currents: fn(&str, &Record) -> Result<Vec<f64>, Error>,
        search: Option<Search>,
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
            let (stride, strategy) = match search {
                Some(search) => (
                    get_points(&record, coupler, STRIDE, 1.0, search.stride as f64)?,
                    get_strategy(&record, coupler, search.strategy)?,
                ),
                None => (1, Strategy::Grid),
            };
            plans.push(Plan {
                coupler: coupler.clone(),
                roles,
                currents,
                dac,
                record,
                stride,
                strategy,
            });
        }
        // Couplers measured together share no qubit, and none of their qubits are to be measured apart.
        let apart = self.get_apart(node)?;
        let mut rounds: Vec<Vec<usize>> = Vec::new();
        for (index, plan) in plans.iter().enumerate() {
            let shares = |round: &Vec<usize>| {
                (round.iter()).any(|other| {
                    (plans[*other].roles.iter()).any(|qubit| {
                        plan.roles.contains(qubit)
                            || (plan.roles.iter()).any(|own| self.are_apart(own, qubit, apart))
                    })
                })
            };
            match rounds.iter_mut().find(|round| !shares(round)) {
                Some(round) => round.push(index),
                None => rounds.push(vec![index]),
            }
        }
        for round in &rounds {
            let first = &plans[round[0]];
            if let Some(index) = round
                .iter()
                .find(|index| plans[**index].strategy != first.strategy)
            {
                return Err(Error::invalid_input(format!(
                    "{} and {} are measured together and search differently: give each the same search",
                    first.coupler, plans[*index].coupler
                )));
            }
            if let Some(index) = round
                .iter()
                .find(|index| plans[**index].stride != first.stride)
            {
                return Err(Error::invalid_input(format!(
                    "{} and {} are measured together with a coarse_stride of {} and {}: give each the same",
                    first.coupler, plans[*index].coupler, first.stride, plans[*index].stride
                )));
            }
            let count = plans[round[0]].currents.len();
            if let Some(index) = round
                .iter()
                .find(|index| plans[**index].currents.len() != count)
            {
                return Err(Error::invalid_input(format!(
                    "{} and {} are measured together and sweep {} and {} currents: give each as many",
                    plans[round[0]].coupler,
                    plans[*index].coupler,
                    count,
                    plans[*index].currents.len()
                )));
            }
        }
        let mut parts = Vec::new();
        let mut device_file = None;
        for round in &rounds {
            let plans: Vec<&Plan> = round.iter().map(|index| &plans[*index]).collect();
            let previous = (plans.iter())
                .map(|plan| {
                    self.get_rack()?
                        .get_current(plan.dac.module, plan.dac.dac)
                        .map_err(Error::from)
                })
                .collect::<Result<Vec<f64>, Error>>()?;
            let measured = self.measure_round(node, &plans, search);
            // The currents are put back however the round ends, and a stop does not interrupt it.
            lock(&self.tuning).is_putting_back = true;
            let put_back = (plans.iter().zip(&previous)).try_for_each(|(plan, current)| {
                Ok::<_, Error>(self.get_rack()?.set_current(
                    plan.dac.module,
                    plan.dac.dac,
                    *current,
                )?)
            });
            lock(&self.tuning).is_putting_back = false;
            let (round_parts, round_file) = match (measured, put_back) {
                (Ok(measured), Ok(())) => measured,
                (Ok(_), Err(error)) => return Err(error),
                (Err(error), Ok(())) => return Err(error),
                (Err(first), Err(error)) => {
                    return Err(Error::new(
                        first.kind,
                        format!(
                            "{}; then putting the currents back: {}",
                            first.message, error.message
                        ),
                    ));
                }
            };
            parts.extend(round_parts);
            device_file.get_or_insert(round_file);
        }
        let mut dataset = get_coupler_dataset(node, parts);
        dataset
            .attributes
            .insert("couplers".into(), json!(couplers));
        let fits = (couplers.iter())
            .map(|coupler| (coupler.clone(), node.analyse_dataset(&dataset, coupler)))
            .collect();
        let device_file = device_file.expect("a node has a coupler, so a round");
        Ok((NodeRun { dataset, fits }, device_file))
    }

    /// Runs a coupler node that measures nothing: its dataset keeps each coupler's record and its qubits'
    /// kept fields in their attributes, over no points, and its analysis fits them.
    fn fit_couplers(
        &mut self,
        node: &'static Node,
        couplers: &[String],
    ) -> Result<(NodeRun, String), Error> {
        let mut parts = Vec::new();
        for coupler in couplers {
            let record = self.get_coupler_record(node, coupler)?;
            let roles = self.get_roles(coupler)?;
            let records = self.get_node_records(node, &roles)?;
            for ((qubit, qubit_record), role) in records.into_iter().zip(["control", "target"]) {
                for field in node.needs {
                    get_value(&qubit_record, field).ok_or_else(|| {
                        Error::invalid_input(format!(
                            "{qubit} has no {field}, which {} needs",
                            node.name
                        ))
                    })?;
                }
                parts.push(DatasetElement {
                    key: format!("{coupler}_{qubit}"),
                    attributes: [
                        ("qubit".to_string(), json!(qubit)),
                        ("coupler".to_string(), json!(coupler)),
                        ("role".to_string(), json!(role)),
                        (COUPLER_STATE.to_string(), Value::Object(record.clone())),
                    ]
                    .into(),
                    record: qubit_record,
                    points: vec![Vec::new()],
                    values: Vec::new(),
                });
            }
        }
        let mut dataset = get_coupler_dataset(node, parts);
        dataset
            .attributes
            .insert("couplers".into(), json!(couplers));
        let fits = (couplers.iter())
            .map(|coupler| (coupler.clone(), node.analyse_dataset(&dataset, coupler)))
            .collect();
        Ok((NodeRun { dataset, fits }, String::new()))
    }

    /// Measures a round of couplers, none of which share a qubit, and gives each of its qubits' part of the
    /// dataset and the device file of the first run. With a search, it measures each `stride`-th point of the
    /// grid along the search's axis, the least of the round's, and the last; then, pass by pass, each point
    /// between two neighbours the search flags for any of the round's couplers. Each pass starts at the end
    /// of its points nearer the last point measured, so that the currents ramp as little as they may.
    fn measure_round(
        &mut self,
        node: &'static Node,
        plans: &[&Plan],
        search: Option<Search>,
    ) -> Result<(Vec<DatasetElement>, String), Error> {
        let qubits: Vec<String> = plans.iter().flat_map(|plan| plan.roles.clone()).collect();
        let mut records = self.get_node_records(node, &qubits)?;
        // Each qubit reads its coupler's values under `coupler`, such as `coupler:cz_pulse_frequency`, and
        // its pair's under `control` and `target`.
        let pairs: Vec<Record> = records.iter().map(|(_, record)| record.clone()).collect();
        for (position, (_, record)) in records.iter_mut().enumerate() {
            record.insert(
                COUPLER.into(),
                Value::Object(plans[position / 2].record.clone()),
            );
            for (role, offset) in [("control", 0), ("target", 1)] {
                let other = pairs[position / 2 * 2 + offset].clone();
                record.insert(role.into(), Value::Object(other));
            }
        }
        let couplers: Vec<(String, Record)> = (plans.iter())
            .map(|plan| (plan.coupler.clone(), plan.record.clone()))
            .collect();
        let sweeps = get_sweeps(node, &records, &self.config)?;
        // A search of the outer sweep measures each of its points at every current.
        let strategy = plans[0].strategy;
        let search = search.filter(|search| {
            strategy != Strategy::Grid
                && match search.axis {
                    SearchAxis::Currents => true,
                    SearchAxis::Outer => node.outer_sweeps == 1,
                }
        });
        // Each element's points along the searched axis, and the grid's step along it.
        let axis = |element: usize| -> &[f64] {
            match search.map(|search| search.axis) {
                Some(SearchAxis::Outer) => &sweeps[element].1[0],
                _ => &plans[element / 2].currents,
            }
        };
        let count = axis(0).len();
        // A search follows a level from its first pass: one of too few points sees no trend, and finds
        // nothing where the grid finds crossings, so the stride is narrowed to give it enough.
        let stride = plans[0]
            .stride
            .min((count.saturating_sub(1) / (FIRST_PASS - 1)).max(1));
        let mut blocks: Vec<BTreeMap<usize, Vec<Complex64>>> = vec![BTreeMap::new(); records.len()];
        let mut device_file = None;
        // A search of the currents runs the same programs at each: they are compiled once.
        let prepared = match search.map(|search| search.axis) {
            Some(SearchAxis::Outer) => None,
            _ => Some(self.prepare(node, &records, &couplers, None)?),
        };
        // Measures the points at `indices` of the searched axis, in that order, into `blocks`.
        let measure_at = |session: &mut Self,
                          indices: &[usize],
                          blocks: &mut Vec<BTreeMap<usize, Vec<Complex64>>>,
                          device_file: &mut Option<String>|
         -> Result<(), Error> {
            let biases: Vec<(SpiDac, Vec<f64>)> = (plans.iter())
                .map(|plan| {
                    let currents = match search.map(|search| search.axis) {
                        Some(SearchAxis::Outer) => plan.currents.clone(),
                        _ => indices.iter().map(|index| plan.currents[*index]).collect(),
                    };
                    (plan.dac, currents)
                })
                .collect();
            let outer = match search.map(|search| search.axis) {
                Some(SearchAxis::Outer) => Some(indices),
                _ => None,
            };
            let measured = match &prepared {
                Some(prepared) => session.run_prepared(node, prepared, &biases)?,
                None => session.measure(node, &records, &couplers, &biases, outer)?,
            };
            device_file.get_or_insert(measured.device_file);
            // The runs go current by current: a point of the outer sweep keeps its values at each current,
            // in their order.
            let steps = match search.map(|search| search.axis) {
                Some(SearchAxis::Outer) => plans[0].currents.len(),
                _ => 1,
            };
            for (element, values) in measured.values.into_iter().enumerate() {
                let size = values.len() / (indices.len() * steps);
                for (position, index) in indices.iter().enumerate() {
                    let block = (0..steps)
                        .flat_map(|step| {
                            let start = (step * indices.len() + position) * size;
                            values[start..start + size].iter().copied()
                        })
                        .collect();
                    blocks[element].insert(*index, block);
                }
            }
            Ok(())
        };
        // The points between two measured neighbours that the search flags for any of the round's couplers:
        // every one, or, for `adaptive`, the one midway; none measured.
        let get_flagged = |blocks: &[BTreeMap<usize, Vec<Complex64>>],
                           search: Search,
                           strategy: Strategy,
                           limit: usize|
         -> Result<Vec<usize>, Error> {
            let dataset = get_coupler_dataset(
                node,
                get_round_parts(plans, &records, &sweeps, Some(search), blocks),
            );
            let measured: Vec<usize> = blocks[0].keys().copied().collect();
            let mut more = BTreeSet::new();
            for (position, plan) in plans.iter().enumerate() {
                let points = axis(2 * position);
                let step = (points[count - 1] - points[0]) / (count - 1).max(1) as f64;
                let find = |value: f64| {
                    (measured.iter().copied())
                        .find(|index| (points[*index] - value).abs() <= step.abs() / 4.0)
                };
                for [start, stop] in (search.refine)(&dataset, &plan.coupler, step)? {
                    if let (Some(start), Some(stop)) = (find(start), find(stop))
                        && stop <= limit
                    {
                        match strategy {
                            Strategy::Adaptive if stop > start + 1 => {
                                more.insert((start + stop) / 2);
                            }
                            _ => more.extend(start + 1..stop),
                        }
                    }
                }
            }
            more.retain(|index| !blocks[0].contains_key(index));
            Ok(more.into_iter().collect())
        };
        let coarse: Vec<usize> = (0..count)
            .filter(|index| index % stride == 0 || *index == count - 1)
            .collect();
        match search {
            None => measure_at(
                self,
                &(0..count).collect::<Vec<_>>(),
                &mut blocks,
                &mut device_file,
            )?,
            // `adaptive` sweeps the currents once, rising, as the currents ramp slowly on hardware and a
            // search that went back over them could cost more than it saves: by single steps of the grid
            // where a level moves by more than the analysis's jump would allow a crossing to hide, and by the
            // stride where none does. Where a level jumps against its trend over a stride, or is lost, the
            // sweep fills the stride in before it goes on.
            Some(search)
                if search.axis == SearchAxis::Currents && strategy == Strategy::Adaptive =>
            {
                let mut position = 0;
                let mut previous: Option<usize> = None;
                loop {
                    measure_at(self, &[position], &mut blocks, &mut device_file)?;
                    let mut step = stride;
                    if let Some(previous) = previous {
                        let width = position - previous;
                        let dataset = get_coupler_dataset(
                            node,
                            get_round_parts(plans, &records, &sweeps, Some(search), &blocks),
                        );
                        let measured: Vec<usize> = blocks[0].keys().copied().collect();
                        let at = |index: usize| measured.binary_search(&index).ok();
                        let (start, stop) = (at(previous), at(position));
                        let mut is_flagged = false;
                        for plan in plans.iter() {
                            for levels in (search.get_levels)(&dataset, &plan.coupler)? {
                                let get = |slot: Option<usize>| {
                                    slot.map_or(f64::NAN, |slot| levels.found[slot])
                                };
                                let (before, after) = (get(start), get(stop));
                                let change = after - before;
                                let trend = start
                                    .and_then(|slot| slot.checked_sub(1))
                                    .map(|slot| before - levels.found[slot]);
                                let limit = coupler_spectroscopy::PUSH * levels.threshold;
                                if change.is_nan() {
                                    (is_flagged, step) = (true, 1);
                                    continue;
                                }
                                if trend.is_some_and(|trend| trend * change < 0.0)
                                    && change.abs() > limit / width as f64
                                {
                                    is_flagged = true;
                                }
                                if change.abs() / width as f64 > limit {
                                    step = 1;
                                }
                            }
                        }
                        if is_flagged && width > 1 {
                            let inside: Vec<usize> = (previous + 1..position).rev().collect();
                            measure_at(self, &inside, &mut blocks, &mut device_file)?;
                        }
                        // The strides behind this one are settled against both sides, while the sweep
                        // is near them.
                        loop {
                            let mut more =
                                get_flagged(&blocks, search, Strategy::Coarse, previous)?;
                            if more.is_empty() {
                                break;
                            }
                            more.reverse();
                            measure_at(self, &more, &mut blocks, &mut device_file)?;
                        }
                    }
                    if position == count - 1 {
                        break;
                    }
                    previous = Some(position);
                    position = (position + step).min(count - 1);
                }
                // What the sweep left flagged, from the top down.
                loop {
                    let mut more = get_flagged(&blocks, search, Strategy::Coarse, count - 1)?;
                    if more.is_empty() {
                        break;
                    }
                    more.reverse();
                    measure_at(self, &more, &mut blocks, &mut device_file)?;
                }
            }
            // Otherwise in passes: the first pass, then the fit's prediction, or each pass's flagged points,
            // each pass from the end of its points nearer the last measured.
            Some(search) => {
                measure_at(self, &coarse, &mut blocks, &mut device_file)?;
                let mut last = count - 1;
                let mut strategy = strategy;
                loop {
                    let mut next = match strategy {
                        Strategy::Fit => {
                            strategy = Strategy::Coarse;
                            match get_predicted(
                                node, plans, &records, &sweeps, search, &blocks, &axis, stride,
                            ) {
                                // After the prediction, the search goes on as `coarse` does, so that a
                                // crossing the fit does not predict is found where the levels move.
                                Some(predicted) => predicted,
                                None => continue,
                            }
                        }
                        Strategy::Grid => break,
                        _ => get_flagged(&blocks, search, strategy, count - 1)?,
                    };
                    if next.is_empty() {
                        break;
                    }
                    if next[0].abs_diff(last) > next[next.len() - 1].abs_diff(last) {
                        next.reverse();
                    }
                    measure_at(self, &next, &mut blocks, &mut device_file)?;
                    last = next[next.len() - 1];
                }
            }
        }
        Ok((
            get_round_parts(plans, &records, &sweeps, search, &blocks),
            device_file.expect("a round measures at least one point"),
        ))
    }

    /// Compiles the node's runs for `records`, each before any runs, and runs them: at each step of the
    /// `biases`, each a coupler's DAC and its currents, all of them once. The caller puts the currents back.
    /// `couplers` are between the qubits of `records`, each between two in a row: the first its control and
    /// the second its target. `outer`, if given, are the points of the first sweep, an outer one, to run, in
    /// that order.
    /// Measures the qubits of a qubit node in groups, each in a program of its own, none of whose qubits are
    /// to be measured apart, and gathers what they measured in the order of `records`.
    fn measure_apart(
        &mut self,
        node: &Node,
        records: &[(String, Record)],
    ) -> Result<Measured, Error> {
        let apart = self.get_apart(node)?;
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for (index, (qubit, _)) in records.iter().enumerate() {
            let is_free = |group: &Vec<usize>| {
                !(group.iter()).any(|other| self.are_apart(qubit, &records[*other].0, apart))
            };
            match groups.iter_mut().find(|group| is_free(group)) {
                Some(group) => group.push(index),
                None => groups.push(vec![index]),
            }
        }
        let mut gathered: Vec<Option<(Sweeps, Vec<Complex64>)>> = vec![None; records.len()];
        let mut device_file = None;
        for group in &groups {
            let part: Vec<(String, Record)> =
                group.iter().map(|index| records[*index].clone()).collect();
            let measured = self.measure(node, &part, &[], &[], None)?;
            device_file.get_or_insert(measured.device_file);
            for ((index, sweeps), values) in group.iter().zip(measured.sweeps).zip(measured.values)
            {
                gathered[*index] = Some((sweeps, values));
            }
        }
        let (sweeps, values) = gathered
            .into_iter()
            .map(|part| part.expect("every qubit is in a group"))
            .unzip();
        Ok(Measured {
            sweeps,
            values,
            device_file: device_file.expect("a node has a qubit"),
        })
    }

    /// The node's `max_zz` and `min_detuning`, from its all section.
    fn get_apart(&self, node: &Node) -> Result<(f64, f64), Error> {
        let overrides = self.config.nodes.get_overrides(node.name, "all");
        let get = |name: &str, default: f64| -> Result<f64, Error> {
            if overrides.get(name).is_none() {
                return Ok(default);
            }
            let value = get_number(&overrides, "the all section", name)?;
            if !(value.is_finite() && value >= 0.0) {
                return Err(Error::invalid_input(format!(
                    "{name} is {value}: give a frequency of 0 Hz or more"
                )));
            }
            Ok(value)
        };
        Ok((
            get(MAX_ZZ, DEFAULT_MAX_ZZ)?,
            get(MIN_DETUNING, DEFAULT_MIN_DETUNING)?,
        ))
    }

    fn are_apart(&self, first: &str, second: &str, apart: (f64, f64)) -> bool {
        are_apart(&self.state, &self.config.couplers, first, second, apart)
    }

    fn measure(
        &mut self,
        node: &Node,
        records: &[(String, Record)],
        couplers: &[(String, Record)],
        biases: &[(SpiDac, Vec<f64>)],
        outer: Option<&[usize]>,
    ) -> Result<Measured, Error> {
        let prepared = self.prepare(node, records, couplers, outer)?;
        self.run_prepared(node, &prepared, biases)
    }

    /// Runs programs compiled by `prepare`, at each step of the `biases`.
    fn run_prepared(
        &mut self,
        node: &Node,
        prepared: &Prepared,
        biases: &[(SpiDac, Vec<f64>)],
    ) -> Result<Measured, Error> {
        let mut values = vec![Vec::new(); prepared.sweeps.len()];
        let steps = biases.first().map_or(1, |(_, currents)| currents.len());
        for step in 0..steps {
            self.measure_step(
                node,
                &prepared.compiled,
                biases,
                step,
                prepared.count,
                &mut values,
            )?;
        }
        Ok(Measured {
            sweeps: prepared.sweeps.clone(),
            values,
            device_file: prepared.device_file.clone(),
        })
    }

    /// Compiles the node's runs for `records`, each before any runs: of each point of its outer sweeps, or
    /// those of the first at `outer`.
    fn prepare(
        &mut self,
        node: &Node,
        records: &[(String, Record)],
        couplers: &[(String, Record)],
        outer: Option<&[usize]>,
    ) -> Result<Prepared, Error> {
        let sweeps = get_sweeps(node, records, &self.config)?;
        let repetitions = self.get_repetitions(node, records)?;
        let outer = match outer {
            Some(points) => points.iter().map(|point| vec![*point]).collect(),
            None => get_outer_points(node, &sweeps),
        };
        let inner: Vec<Sweeps> = get_run_sweeps(node, &sweeps, &outer[0]);
        // A node that keeps its shots has a bin for each; one that does not, a bin a point, which the
        // instrument averages the repetitions into.
        let kept = if node.keeps_shots { repetitions } else { 1 };
        let bins = inner.len() as u64 * get_point_count(&inner) as u64 * u64::from(kept);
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
        Ok(Prepared {
            count: get_point_count(&inner),
            sweeps,
            compiled,
            // The run's folder keeps the device file of the first run.
            device_file: device_files.into_iter().next().expect("a node has a run"),
        })
    }

    /// Sets each bias to its current at `step`, unless the tune was stopped, and runs each program once.
    fn measure_step(
        &mut self,
        node: &Node,
        compiled: &[Program],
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
                if node.keeps_shots {
                    for point in 0..count {
                        values.extend_from_slice(get_shots(&results, element * count + point)?);
                    }
                } else {
                    values.extend_from_slice(get_averages(&results, element, count)?);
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
                    let is_setting = node.settings.contains(&path.as_str())
                        || [REPETITIONS, MAX_ZZ, MIN_DETUNING].contains(&path.as_str());
                    let is_known = device_file::FIELDS.contains(&path.as_str());
                    if !is_setting && !is_known && get_value(&record, &path).is_none() {
                        return Err(Error::invalid_input(format!(
                            "the node configuration gives {path} for {qubit} in {}: it is neither a \
                             setting of the node's ({}), nor a value of the device file, nor one {qubit} has",
                            node.name,
                            [node.settings, &[REPETITIONS, MAX_ZZ, MIN_DETUNING]]
                                .concat()
                                .join(", ")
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
    /// Each cluster is waited for as long as the program plays, and the timeout beyond.
    fn run(&mut self, program: &Program) -> Result<BTreeMap<String, AcquisitionResult>, Error> {
        let compiled = &program.instructions;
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
            cluster.wait_done(instructions, program.duration + self.config.timeout)?;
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
        // A node that measures nothing has no device file.
        if !device_file.is_empty() {
            write_file(&node_folder.join(device_file::FILE_NAME), device_file)?;
        }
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
                let records = match node.element.is_coupler() {
                    false => &mut state.transmons,
                    true => &mut state.couplers,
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
    if config.spi.is_some() != config.spi_port.is_some() {
        return Err(Error::invalid_input(
            "the session gives one of an SPI configuration and an SPI rack's port: give both, or neither",
        ));
    }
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
    let port = config.spi_port.as_deref().unwrap_or_default();
    let mut rack = SpiRack::connect(port, config.timeout)?;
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
) -> Result<Program, Error> {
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
    // As `rfqontrol::compile_with`, keeping the timed schedule for how long the program plays.
    let tree = rfqontrol::qasm::parse(node.program)?;
    let mut schedule = rfqontrol::schedule::convert_to_schedule_with(&tree, &options)?;
    if schedule.operations.is_empty() {
        return Err(Error::invalid_input(
            "the program has nothing to run: no gate, reset, delay or measurement",
        ));
    }
    schedule.repetitions = repetitions;
    let timed = rfqontrol::schedule::compile_to_device(&schedule, &device)?;
    let instructions = rfqontrol::qblox::compile(&timed, &config.hardware)?;
    if instructions.clusters.is_empty() {
        return Err(Error::invalid_input(
            "the program has nothing to run: it plays no pulse and measures nothing",
        ));
    }
    Ok(Program {
        instructions,
        duration: get_play_time(&timed),
    })
}

/// How long a timed schedule plays: its repetitions, each to the end of its last operation.
fn get_play_time(timed: &TimedSchedule) -> Duration {
    let repetition = (timed.operations.iter())
        .map(|operation| operation.time + get_duration(&operation.operation))
        .fold(0.0, f64::max);
    Duration::from_secs_f64((repetition * f64::from(timed.repetitions)).max(0.0))
}

/// What a node measured of its elements, and the device file of its first run.
/// The `fit` strategy's points: those within `stride` of each prediction, of each of the round's
/// couplers, not measured; none if any coupler's does not fit.
#[allow(clippy::too_many_arguments)]
fn get_predicted<'a>(
    node: &Node,
    plans: &[&Plan],
    records: &[(String, Record)],
    sweeps: &[Sweeps],
    search: Search,
    blocks: &[BTreeMap<usize, Vec<Complex64>>],
    axis: &dyn Fn(usize) -> &'a [f64],
    stride: usize,
) -> Option<Vec<usize>> {
    let dataset = get_coupler_dataset(
        node,
        get_round_parts(plans, records, sweeps, Some(search), blocks),
    );
    let count = axis(0).len();
    let mut more = std::collections::BTreeSet::new();
    for (position, plan) in plans.iter().enumerate() {
        let points = axis(2 * position);
        let step = (points[count - 1] - points[0]) / (count - 1).max(1) as f64;
        for value in (search.predict)(&dataset, &plan.coupler).ok()? {
            let near = ((value - points[0]) / step).round() as isize;
            let reach = stride as isize;
            more.extend(
                (near - reach..=near + reach)
                    .filter(|index| (0..count as isize).contains(index))
                    .map(|index| index as usize),
            );
        }
    }
    more.retain(|index| !blocks[0].contains_key(index));
    Some(more.into_iter().collect())
}

/// A coupler of a node's run: its qubits, control and target, its currents, its DAC, its record, and its
/// search's stride.
struct Plan {
    coupler: String,
    roles: [String; 2],
    currents: Vec<f64>,
    dac: SpiDac,
    record: Record,
    stride: usize,
    strategy: Strategy,
}

/// The coupler's `search`, or the node's.
fn get_strategy(record: &Record, coupler: &str, default: Strategy) -> Result<Strategy, Error> {
    let Some(value) = get_value(record, STRATEGY) else {
        return Ok(default);
    };
    (Strategy::NAMES.iter())
        .find(|(name, _)| value.as_str() == Some(name))
        .map(|(_, strategy)| *strategy)
        .ok_or_else(|| {
            let names: Vec<&str> = Strategy::NAMES.iter().map(|(name, _)| *name).collect();
            Error::invalid_input(format!(
                "{coupler} search is {value}: give one of {}",
                names.join(", ")
            ))
        })
}

/// Each qubit's part of a coupler node's dataset, of the points measured: `blocks` holds each qubit's values
/// at each point of the searched axis, or of the currents if there is no search.
fn get_round_parts(
    plans: &[&Plan],
    records: &[(String, Record)],
    sweeps: &[Sweeps],
    search: Option<Search>,
    blocks: &[BTreeMap<usize, Vec<Complex64>>],
) -> Vec<DatasetElement> {
    (records.iter().zip(sweeps).zip(blocks).enumerate())
        .map(|(position, (((qubit, record), (_, points)), blocks))| {
            let plan = plans[position / 2];
            let role = ["control", "target"][position % 2];
            let measured: Vec<usize> = blocks.keys().copied().collect();
            let mut points = [vec![plan.currents.clone()], points.clone()].concat();
            let axis = match search.map(|search| search.axis) {
                Some(SearchAxis::Outer) => 1,
                _ => 0,
            };
            points[axis] = measured.iter().map(|index| points[axis][*index]).collect();
            // A point of the outer sweep keeps its values at each current: the dataset's are current by current.
            let steps = match axis {
                1 => plan.currents.len(),
                _ => 1,
            };
            let values = (0..steps)
                .flat_map(|step| {
                    blocks.values().flat_map(move |block| {
                        let size = block.len() / steps;
                        block[step * size..(step + 1) * size].iter().copied()
                    })
                })
                .collect();
            DatasetElement {
                key: format!("{}_{qubit}", plan.coupler),
                attributes: [
                    ("qubit".to_string(), json!(qubit)),
                    ("coupler".to_string(), json!(plan.coupler)),
                    ("role".to_string(), json!(role)),
                    (
                        COUPLER_STATE.to_string(),
                        Value::Object(plan.record.clone()),
                    ),
                ]
                .into(),
                record: record.clone(),
                points,
                values,
            }
        })
        .collect()
}

/// A coupler node's dataset: an axis of the currents, then each sweep's.
fn get_coupler_dataset(node: &Node, parts: Vec<DatasetElement>) -> Dataset {
    let names = [&[CURRENTS][..], node.sweeps].concat();
    get_dataset(node, &names, parts)
}

/// A node's runs, compiled: each element's sweeps, the programs, the points of a run, and the first device file.
struct Prepared {
    sweeps: Vec<Sweeps>,
    compiled: Vec<Program>,
    count: usize,
    device_file: String,
}

/// A program compiled, and how long it plays on the instruments.
struct Program {
    instructions: CompiledInstructions,
    duration: Duration,
}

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

/// What the instrument averaged over the repetitions of the program's `element`-th qubit, which a `measure`
/// with no bit keeps under the qubit's name: one value a point, in the order the program measures them.
fn get_averages(
    results: &BTreeMap<String, AcquisitionResult>,
    element: usize,
    count: usize,
) -> Result<&[Complex64], Error> {
    let label = format!("q{element}");
    let result = results.get(&label).ok_or_else(|| {
        Error::new(
            ErrorKind::Protocol,
            format!("nothing was measured of {label}"),
        )
    })?;
    match &result.values {
        AcquisitionValues::Iq(values) if values.len() == count => Ok(values),
        AcquisitionValues::Iq(values) => Err(Error::new(
            ErrorKind::Protocol,
            format!(
                "{label} has {} averaged values, not one for each of its {count} points",
                values.len()
            ),
        )),
        _ => Err(Error::new(
            ErrorKind::Protocol,
            format!("{label} was not measured as points in the IQ plane"),
        )),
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

/// Whether two qubits are measured apart: one of `couplers` joins them and their static ZZ there is not
/// known to be within `max_zz`, or two of their transitions are closer than `min_detuning`.
fn are_apart(
    state: &DeviceState,
    couplers: &[String],
    first: &str,
    second: &str,
    (max_zz, min_detuning): (f64, f64),
) -> bool {
    if first == second {
        return false;
    }
    let is_coupled = (couplers.iter()).any(|coupler| {
        let Some(record) = state.couplers.get(coupler) else {
            return false;
        };
        let roles: Vec<Option<&str>> = (ROLES.iter())
            .map(|role| get_value(record, role).and_then(Value::as_str))
            .collect();
        let joins = roles.contains(&Some(first)) && roles.contains(&Some(second));
        let zz = get_value(record, "zz_coupling").and_then(Value::as_f64);
        joins && zz.is_none_or(|zz| zz.abs() > max_zz)
    });
    let frequencies = |qubit: &str| -> Vec<f64> {
        let record = state.transmons.get(qubit);
        (TRANSITIONS.iter())
            .filter_map(|path| record.and_then(|record| get_value(record, path)))
            .filter_map(Value::as_f64)
            .collect()
    };
    let (own, other) = (frequencies(first), frequencies(second));
    is_coupled || (own.iter()).any(|a| (other.iter()).any(|b| (a - b).abs() < min_detuning))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qubits_a_coupler_joins_or_whose_transitions_are_close_are_measured_apart() {
        let state = DeviceState::from_json(
            r#"{"transmons": {
                "q1": {"clock_freqs": {"f01": 4.80e9, "f12": 4.58e9}},
                "q2": {"clock_freqs": {"f01": 5.10e9}},
                "q3": {"clock_freqs": {"f01": 4.59e9}},
                "q4": {}
            }, "couplers": {
                "q1_q2": {"control_qubit": "q1", "target_qubit": "q2"},
                "q2_q4": {"control_qubit": "q2", "target_qubit": "q4", "zz_coupling": -4e3}
            }}"#,
        )
        .unwrap();
        let couplers = ["q1_q2".to_string(), "q2_q4".to_string()];
        let apart = |first: &str, second: &str| {
            are_apart(
                &state,
                &couplers,
                first,
                second,
                (DEFAULT_MAX_ZZ, DEFAULT_MIN_DETUNING),
            )
        };

        // Joined by a coupler whose ZZ is not measured.
        assert!(apart("q1", "q2"));
        // Joined by one whose ZZ is below max_zz, and 300 MHz apart.
        assert!(!apart("q2", "q4"));
        // q3's f01 is 10 MHz from q1's f12.
        assert!(apart("q1", "q3"));
        assert!(!apart("q2", "q3"));
        // A qubit with no frequency yet is apart only from those a coupler joins it to.
        assert!(!apart("q1", "q4"));
        let wide = are_apart(&state, &couplers, "q2", "q4", (1e3, DEFAULT_MIN_DETUNING));
        assert!(wide);
    }

    #[test]
    fn a_program_plays_its_repetitions_each_to_its_last_operation_s_end() {
        let timed = TimedSchedule::from_json(
            r#"{"repetitions": 1000, "clocks": {"q0.01": 5e7}, "operations": [
                {"time": 0, "name": "IdlePulse", "duration": 2e-4},
                {"time": 2e-4, "name": "SquarePulse", "amplitude": 0.5, "duration": 4e-8,
                 "port": "q0:mw", "clock": "q0.01"},
                {"time": 1e-4, "name": "IdlePulse", "duration": 1e-6}
            ]}"#,
        )
        .unwrap();

        let duration = get_play_time(&timed);

        assert!(
            (duration.as_secs_f64() - 0.20004).abs() < 1e-9,
            "{duration:?}"
        );
    }
}
