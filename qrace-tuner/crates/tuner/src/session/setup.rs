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

//! What a session checks before it connects, and the state it starts from.

use std::collections::BTreeMap;

use qrace_control::qblox::{Cluster, InstrumentDescription};
use qrace_control::spirack::SpiConfig;
use serde_json::Value;

use crate::Error;
use crate::config::SessionConfig;
use crate::nodes::common::get_points;
use crate::nodes::{Element, Graph, Node};
use crate::state::{DeviceState, Record, get_value, merge, set_value};

use super::coupler::{STRIDE, get_strategy};
use super::output::create_output;
use super::{PARKING_CURRENT, ROLES};

/// Where the readout frequency starts before it is calibrated: the resonator's in the device configuration.
const RESONATOR_FREQUENCY: &str = "VNA_frequency";
const READOUT_FREQUENCY: &str = "clock_freqs:readout";
/// Where each transition's drive frequency starts before it is calibrated: the qubit's in the device
/// configuration.
const DRIVE_FREQUENCIES: [(&str, &str); 2] = [
    ("VNA_f01_frequency", "clock_freqs:f01"),
    ("VNA_f12_frequency", "clock_freqs:f12"),
];

/// That the session has qubits, each named once, plainly, and in the device configuration.
pub(super) fn check_qubits(config: &SessionConfig) -> Result<(), Error> {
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

/// That the couplers can be biased: each in the device configuration, on a DAC of its own.
pub(super) fn check_couplers(config: &SessionConfig) -> Result<(), Error> {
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
        let earlier = &config.couplers[..index];
        if earlier.contains(coupler) {
            return Err(Error::invalid_input(format!("{coupler} is named twice")));
        }
        if !config.device.couplers.contains_key(coupler) {
            return Err(Error::invalid_input(format!(
                "{coupler} is not a coupler of the device configuration"
            )));
        }
        check_own_dac(spi, coupler, earlier)?;
    }
    Ok(())
}

/// Each cluster of the hardware configuration must have an address, and the timeout must be above 0.
pub(super) fn check_clusters(config: &SessionConfig) -> Result<(), Error> {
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

/// Lays the configuration's `depends_on` over the graph's.
pub(super) fn set_depends_on(graph: &mut Graph, config: &SessionConfig) -> Result<(), Error> {
    for (node, depends_on) in &config.depends_on {
        let depends_on: Vec<&str> = depends_on.iter().map(String::as_str).collect();
        graph.set_depends_on(node, &depends_on)?;
    }
    Ok(())
}

/// That each section of the node configuration is a node's. A coupler node's search settings, and its
/// currents around each parking current known, are checked too, before anything runs.
pub(super) fn check_node_sections(config: &SessionConfig, graph: &Graph) -> Result<(), Error> {
    for name in config.nodes.nodes.keys() {
        let Ok(node) = graph.get_node(name) else {
            return Err(Error::invalid_input(format!(
                "the node configuration has a section {name}, which is not a node"
            )));
        };
        if matches!(node.element, Element::Coupler { .. }) {
            for coupler in &config.couplers {
                check_coupler_section(config, node, coupler)?;
            }
        }
    }
    Ok(())
}

/// The device state a session starts from: the device configuration, with the earlier results over it.
pub(super) fn get_start_state(config: &SessionConfig) -> DeviceState {
    let mut state = DeviceState::default();
    for qubit in &config.qubits {
        let record = get_start_record(config, qubit);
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

/// That each coupler's control and target are two different qubits of the session.
pub(super) fn check_roles(config: &SessionConfig, state: &DeviceState) -> Result<(), Error> {
    for coupler in &config.couplers {
        let record = state.couplers.get(coupler);
        let mut qubits = Vec::new();
        for role in ROLES {
            qubits.push(get_role_qubit(config, record, coupler, role)?);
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

/// Writes the results the session starts from into its output folder, if it has one.
pub(super) fn start_output(config: &SessionConfig, state: &DeviceState) -> Result<(), Error> {
    let Some(folder) = &config.output else {
        return Ok(());
    };
    if folder.as_os_str().is_empty() {
        return Err(Error::invalid_input(
            "the output is an empty path: give a folder, or none",
        ));
    }
    create_output(folder, state)
}

/// Connects to each cluster of the configuration, by name.
pub(super) fn connect_clusters(config: &SessionConfig) -> Result<BTreeMap<String, Cluster>, Error> {
    let mut clusters = BTreeMap::new();
    for (name, address) in &config.clusters {
        let cluster = Cluster::connect(address, config.timeout)?;
        clusters.insert(name.clone(), cluster);
    }
    Ok(clusters)
}

/// That the SPI configuration has a DAC for `coupler`, and none of the `earlier` couplers is on it.
fn check_own_dac(spi: &SpiConfig, coupler: &str, earlier: &[String]) -> Result<(), Error> {
    let Some(dac) = spi.dacs.get(coupler) else {
        return Err(Error::invalid_input(format!(
            "the SPI configuration has no {coupler}"
        )));
    };
    for other in earlier {
        let is_shared = (spi.dacs.get(other))
            .is_some_and(|other| (other.module, other.dac) == (dac.module, dac.dac));
        if is_shared {
            return Err(Error::invalid_input(format!(
                "{coupler} and {other} are on one DAC: give each its own"
            )));
        }
    }
    Ok(())
}

/// That the node's search settings for a coupler, and the currents around its parking current, can be used.
fn check_coupler_section(config: &SessionConfig, node: &Node, coupler: &str) -> Result<(), Error> {
    let Element::Coupler {
        search,
        get_currents,
    } = node.element
    else {
        return Ok(());
    };
    let name = node.name;
    let overrides = config.nodes.get_overrides(name, coupler);
    if let Some(search) = search {
        get_points(&overrides, coupler, STRIDE, 1.0, search.stride as f64)?;
        get_strategy(&overrides, coupler, search.strategy)?;
    }
    let mut parked: Record = config
        .device
        .couplers
        .get(coupler)
        .cloned()
        .unwrap_or_default();
    if node.is_parked() && parked.contains_key(PARKING_CURRENT) {
        merge(&mut parked, &overrides);
        get_currents(coupler, &parked).map_err(|mut error| {
            error.message = format!("{name}: {}", error.message);
            error
        })?;
    }
    Ok(())
}

/// A qubit's record from the device configuration, with its readout and drive frequencies where they start.
fn get_start_record(config: &SessionConfig, qubit: &str) -> Record {
    let mut record = config.device.qubits.get(qubit).cloned().unwrap_or_default();
    if let Some(resonator) = config.device.resonators.get(qubit)
        && let Some(frequency) = resonator.get(RESONATOR_FREQUENCY)
    {
        set_value(&mut record, READOUT_FREQUENCY, frequency.clone());
    }
    for (from, field) in DRIVE_FREQUENCIES {
        if let Some(frequency) = record.get(from).cloned() {
            set_value(&mut record, field, frequency);
        }
    }
    record
}

/// The qubit the coupler's `record` names as its `role`, one of the session's.
// `'a`: the name returned is the record's own text, not a copy.
fn get_role_qubit<'a>(
    config: &SessionConfig,
    record: Option<&'a Record>,
    coupler: &str,
    role: &str,
) -> Result<&'a str, Error> {
    let value = match record {
        Some(record) => get_value(record, role),
        None => None,
    };
    let Some(Value::String(qubit)) = value else {
        let given = match value {
            Some(value) => value.to_string(),
            None => "not given".to_string(),
        };
        return Err(Error::invalid_input(format!(
            "{coupler}'s {role} is {given}: give the name of a qubit of the session"
        )));
    };
    if !config.qubits.iter().any(|name| name == qubit) {
        return Err(Error::invalid_input(format!(
            "{coupler}'s {role} is {qubit}, which is not a qubit of the session ({}): add it",
            config.qubits.join(", ")
        )));
    }
    Ok(qubit)
}
