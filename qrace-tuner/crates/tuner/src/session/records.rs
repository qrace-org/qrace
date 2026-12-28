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

//! What a node reads of each qubit and coupler: its record with the node's configuration over it.

use serde_json::Value;

use crate::Error;
use crate::config::ALL;
use crate::device_file;
use crate::nodes::Node;
use crate::state::{DeviceState, Record, get_number, get_value, merge};

use super::apart::{MAX_ZZ, MIN_DETUNING};
use super::{ROLES, Session};

/// The setting of how many times a node's program runs.
const REPETITIONS: &str = "repetitions";
/// The settings every qubit node has, besides its own.
const SHARED_SETTINGS: [&str; 3] = [REPETITIONS, MAX_ZZ, MIN_DETUNING];

impl Session {
    /// A coupler's control and target qubit, from its record.
    pub(super) fn get_roles(&self, coupler: &str) -> Result<[String; 2], Error> {
        let record = self.state.couplers.get(coupler);
        let [control, target] = ROLES;
        Ok([
            get_role(record, coupler, control)?,
            get_role(record, coupler, target)?,
        ])
    }

    /// The coupler's record with the node's configuration over it.
    pub(super) fn get_coupler_record(&self, node: &Node, coupler: &str) -> Result<Record, Error> {
        let mut record = self
            .state
            .couplers
            .get(coupler)
            .cloned()
            .unwrap_or_default();
        self.check_coupler_overrides(node, coupler, &record)?;
        merge(
            &mut record,
            &self.config.nodes.get_overrides(node.name, coupler),
        );
        Ok(record)
    }

    /// Each qubit's record for the node, each with its name.
    pub(super) fn get_node_records(
        &self,
        node: &Node,
        qubits: &[String],
    ) -> Result<Vec<(String, Record)>, Error> {
        let mut records = Vec::new();
        for qubit in qubits {
            records.push((qubit.clone(), self.get_node_record(node, qubit)?));
        }
        Ok(records)
    }

    /// How many times the node's program runs for the qubits of `records`.
    pub(super) fn get_repetitions(
        &self,
        node: &Node,
        records: &[(String, Record)],
    ) -> Result<u32, Error> {
        self.check_shared_repetitions(node, records)?;
        let overrides = self.config.nodes.get_overrides(node.name, ALL);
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

    /// That each value the coupler's own section gives for the node is a setting of the node's, or one the
    /// coupler's `record` has.
    fn check_coupler_overrides(
        &self,
        node: &Node,
        coupler: &str,
        record: &Record,
    ) -> Result<(), Error> {
        let Some(own) = self.get_own_section(node, coupler) else {
            return Ok(());
        };
        for path in get_paths(own) {
            if !node.settings.contains(&path.as_str()) && get_value(record, &path).is_none() {
                return Err(Error::invalid_input(format!(
                    "the node configuration gives {path} for {coupler} in {}: it is neither a setting of \
                     the node's ({}) nor a value {coupler} has",
                    node.name,
                    node.settings.join(", ")
                )));
            }
        }
        Ok(())
    }

    /// One qubit's record with the node's configuration over it, which has every value the node needs.
    fn get_node_record(&self, node: &Node, qubit: &str) -> Result<Record, Error> {
        let mut record = self.state.transmons.get(qubit).cloned().unwrap_or_default();
        let overrides = self.config.nodes.get_overrides(node.name, qubit);
        check_qubit_overrides(node, qubit, &record, &overrides)?;
        merge(&mut record, &overrides);
        for path in node.needs {
            get_number(&record, qubit, path)?;
        }
        Ok(record)
    }

    /// That no qubit's own section gives `repetitions`, which the qubits share.
    fn check_shared_repetitions(
        &self,
        node: &Node,
        records: &[(String, Record)],
    ) -> Result<(), Error> {
        for (qubit, _) in records {
            let own = self.get_own_section(node, qubit);
            if own.is_some_and(|record| record.contains_key(REPETITIONS)) {
                return Err(Error::invalid_input(format!(
                    "the node configuration gives {REPETITIONS} for {qubit} in {}: the qubits are \
                     measured together, so give it in the all section",
                    node.name
                )));
            }
        }
        Ok(())
    }

    /// The node configuration's section of the node for one element, without the `all` section under it.
    fn get_own_section(&self, node: &Node, element: &str) -> Option<&Record> {
        let sections = self.config.nodes.nodes.get(node.name)?;
        sections.get(element)
    }
}

/// Each qubit's record in `state`, of those it has.
pub(super) fn get_records(qubits: &[String], state: &DeviceState) -> Vec<(String, Record)> {
    let mut records = Vec::new();
    for qubit in qubits {
        if let Some(record) = state.transmons.get(qubit) {
            records.push((qubit.clone(), record.clone()));
        }
    }
    records
}

/// The qubit a coupler's `record` names as its `role`.
fn get_role(record: Option<&Record>, coupler: &str, role: &str) -> Result<String, Error> {
    if let Some(record) = record
        && let Some(Value::String(qubit)) = get_value(record, role)
    {
        return Ok(qubit.clone());
    }
    Err(Error::invalid_input(format!("{coupler} has no {role}")))
}

/// The colon-separated path of each value that is not a table.
fn get_paths(record: &Record) -> Vec<String> {
    let mut paths = Vec::new();
    for (name, value) in record {
        match value {
            Value::Object(table) => {
                for path in get_paths(table) {
                    paths.push(format!("{name}:{path}"));
                }
            }
            _ => paths.push(name.clone()),
        }
    }
    paths
}

/// That each value the configuration lays over a qubit for the node is a setting of the node's, a value the
/// device file reads or one the qubit's `record` has, so that a misspelt name is not ignored.
fn check_qubit_overrides(
    node: &Node,
    qubit: &str,
    record: &Record,
    overrides: &Record,
) -> Result<(), Error> {
    for path in get_paths(overrides) {
        let is_setting =
            node.settings.contains(&path.as_str()) || SHARED_SETTINGS.contains(&path.as_str());
        let is_known = device_file::FIELDS.contains(&path.as_str());
        if !is_setting && !is_known && get_value(record, &path).is_none() {
            return Err(Error::invalid_input(format!(
                "the node configuration gives {path} for {qubit} in {}: it is neither a \
                 setting of the node's ({}), nor a value of the device file, nor one {qubit} has",
                node.name,
                [node.settings, &SHARED_SETTINGS].concat().join(", ")
            )));
        }
    }
    Ok(())
}
