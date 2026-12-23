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

mod apart;
mod coupler;
mod datasets;
mod measure;
mod node;
mod output;
mod program;
mod rack;
mod records;
mod search;
mod setup;
mod stop;
mod sweeps;
mod tune;

use std::collections::BTreeMap;
use std::fs;
use std::sync::{Arc, Mutex};

use rfqontrol::qblox::Cluster;
use rfqontrol::spirack::SpiRack;

use crate::config::SessionConfig;
use crate::device_file::{self, Readout, get_device_file_with};
use crate::fit::Dataset;
use crate::nodes::common::get_points;
use crate::nodes::{Element, Graph};
use crate::state::{DeviceState, Record, merge};
use crate::{Error, ErrorKind, Fits};

use self::coupler::{STRIDE, get_strategy};
use self::output::{RESULTS_FILE, write_file};
use self::rack::connect_rack;
use self::records::get_records;
use self::setup::{check_clusters, check_couplers, check_qubits, check_roles, get_start_state};
pub use self::stop::Stopper;
use self::stop::Tuning;
pub use self::tune::Progress;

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
}
