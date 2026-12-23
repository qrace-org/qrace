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

//! What a session checks before it connects, and the state it starts from.

use rfqontrol::qblox::InstrumentDescription;
use serde_json::Value;

use crate::Error;
use crate::config::SessionConfig;
use crate::state::{DeviceState, get_value, set_value};

use super::ROLES;

/// Where the readout frequency starts before it is calibrated: the resonator's in the device configuration.
const RESONATOR_FREQUENCY: &str = "VNA_frequency";
const READOUT_FREQUENCY: &str = "clock_freqs:readout";
/// Where each transition's drive frequency starts before it is calibrated: the qubit's in the device
/// configuration.
const DRIVE_FREQUENCIES: [(&str, &str); 2] = [
    ("VNA_f01_frequency", "clock_freqs:f01"),
    ("VNA_f12_frequency", "clock_freqs:f12"),
];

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

/// That each coupler's control_qubit and target_qubit, of the device configuration with `start` over it, are
/// two different qubits of the session.
pub(super) fn check_roles(config: &SessionConfig, state: &DeviceState) -> Result<(), Error> {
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

/// Each coupler is the device configuration's, named once, of two different qubits of the session, and has a
/// DAC of its own in the SPI configuration.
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

/// The device configuration's qubits, each reading out at its resonator's frequency, with the earlier
/// results over them.
pub(super) fn get_start_state(config: &SessionConfig) -> DeviceState {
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
