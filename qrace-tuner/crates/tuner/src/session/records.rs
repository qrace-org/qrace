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
use crate::device_file;
use crate::nodes::Node;
use crate::state::{DeviceState, Record, get_number, get_value, merge};

use super::apart::{MAX_ZZ, MIN_DETUNING};
use super::{ROLES, Session};

const REPETITIONS: &str = "repetitions";

impl Session {
    /// A coupler's control and target qubit, from its record.
    pub(super) fn get_roles(&self, coupler: &str) -> Result<[String; 2], Error> {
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
    pub(super) fn get_coupler_record(&self, node: &Node, coupler: &str) -> Result<Record, Error> {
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
    pub(super) fn get_node_records(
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

    pub(super) fn get_repetitions(
        &self,
        node: &Node,
        records: &[(String, Record)],
    ) -> Result<u32, Error> {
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
}

/// Each qubit's record in `state`, of those it has.
pub(super) fn get_records(qubits: &[String], state: &DeviceState) -> Vec<(String, Record)> {
    (qubits.iter())
        .filter_map(|qubit| Some((qubit.clone(), state.transmons.get(qubit)?.clone())))
        .collect()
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
