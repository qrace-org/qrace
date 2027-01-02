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

//! A calibration session: what it connects to, the state it holds, and how it runs the nodes.
//!
//! - `tune`: which nodes run, for which qubits and couplers, and in what order.
//! - `node`: one node's run, from measuring to storing what it found.
//! - `coupler` and `search`: a coupler node's runs, in rounds, over its currents.
//! - `apart`, `measure`, `program`, `sweeps`: measuring a node's qubits, its programs and their sweeps.
//! - `limits`: holding what is played and set to the session's limits.
//! - `records`, `datasets`, `output`: what a node reads, what it measured, and what is written.
//! - `setup`, `rack`, `stop`: opening a session, the SPI rack of the couplers, and stopping a tune.

mod apart;
mod coupler;
mod datasets;
mod limits;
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
use std::sync::{Arc, Mutex};

use qrace_control::qblox::Cluster;
use qrace_control::spirack::SpiRack;

use crate::config::SessionConfig;
use crate::device_file::{self, Readout, get_device_file_with};
use crate::fit::Dataset;
use crate::nodes::Graph;
use crate::state::{DeviceState, Record};
use crate::{Error, Fits};

use self::limits::{Usage, check_hardware};
use self::rack::connect_rack;
use self::records::get_records;
use self::setup::{
    check_clusters, check_couplers, check_node_sections, check_qubits, check_roles,
    connect_clusters, get_start_state, set_depends_on, start_output,
};
pub use self::stop::Stopper;
use self::stop::Tuning;
pub use self::tune::Progress;

/// What a coupler node's dataset keeps its coupler's record as, in each of its qubits' attributes.
pub const COUPLER_STATE: &str = "coupler_state";
/// The current a coupler is parked at.
const PARKING_CURRENT: &str = "parking_current";
/// The fields of a coupler's record that name its qubits.
const ROLES: [&str; 2] = ["control_qubit", "target_qubit"];
/// What a coupler's qubits are called, in the order of [`ROLES`].
const SIDES: [&str; 2] = ["control", "target"];

/// A calibration session: the device state, and the clusters it opened. Calls block, and a session is used by
/// one thread at a time.
pub struct Session {
    config: SessionConfig,
    state: DeviceState,
    clusters: BTreeMap<String, Cluster>,
    /// The SPI rack of the couplers' currents, if the session has couplers.
    rack: Option<SpiRack>,
    graph: Graph,
    /// What the programs of the node that is running come to, where the session has limits.
    usage: Usage,
    // `Arc<Mutex>`: shared with each `Stopper`, which another thread holds; the lock lets one of them at a time
    // read or change it.
    tuning: Arc<Mutex<Tuning>>,
}

/// A node's run: what it measured, and what it found in that.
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

    /// As [`Self::open`], running the nodes of `graph`.
    pub fn open_with(config: SessionConfig, mut graph: Graph) -> Result<Self, Error> {
        check_qubits(&config)?;
        check_couplers(&config)?;
        check_clusters(&config)?;
        check_hardware(&config)?;
        set_depends_on(&mut graph, &config)?;
        check_node_sections(&config, &graph)?;
        let state = get_start_state(&config);
        check_roles(&config, &state)?;
        start_output(&config, &state)?;
        let clusters = connect_clusters(&config)?;
        let rack = connect_rack(&config, &state)?;
        Ok(Self {
            config,
            state,
            clusters,
            rack,
            graph,
            usage: Usage::default(),
            tuning: Arc::default(),
        })
    }

    /// What the session knows of the device so far.
    pub fn get_state(&self) -> &DeviceState {
        &self.state
    }

    /// The device file of the session's qubits and couplers as calibrated so far, its `measure` giving bits
    /// where the two-state readout is calibrated.
    pub fn get_device_file(&self) -> Result<String, Error> {
        let records = get_records(&self.config.qubits, &self.state);
        let empty = Record::new();
        let mut couplers = Vec::new();
        for name in &self.config.couplers {
            let [control, target] = self.get_roles(name)?;
            couplers.push(device_file::Coupler {
                name,
                record: self.state.couplers.get(name).unwrap_or(&empty),
                control: self.get_place(&control),
                target: self.get_place(&target),
            });
        }
        get_device_file_with(&records, &couplers, Readout::Bits)
    }

    /// A coupler's qubit's place among the session's qubits, which numbers it in the device file.
    fn get_place(&self, qubit: &str) -> usize {
        (self.config.qubits.iter())
            .position(|other| other == qubit)
            .expect("open checks that a coupler's qubits are the session's")
    }
}

/// A coupler's parking current, as `state` has it.
fn get_parking_current(state: &DeviceState, coupler: &str) -> Option<f64> {
    let record = state.couplers.get(coupler)?;
    record.get(PARKING_CURRENT)?.as_f64()
}
