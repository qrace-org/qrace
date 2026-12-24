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

//! Which qubits are measured apart, and measuring the groups that may run together.

use num_complex::Complex64;
use serde_json::Value;

use crate::Error;
use crate::nodes::Node;
use crate::state::{DeviceState, Record, get_number, get_value};

use super::measure::Measured;
use super::sweeps::Sweeps;
use super::{ROLES, Session};

/// The settings of every node, in its all section, that say which qubits are measured apart: those a coupler
/// joins whose static ZZ is not known to be below `max_zz`, in hertz, and those with transition frequencies
/// closer than `min_detuning`.
pub(super) const MAX_ZZ: &str = "max_zz";
pub(super) const MIN_DETUNING: &str = "min_detuning";
/// Their defaults. A Ramsey of a qubit whose neighbour is in a superposition fits its frequency off by up to
/// half the ZZ; 10 kHz is below what a Ramsey of a few microseconds resolves. A drive of a few tens of
/// nanoseconds spans some tens of megahertz.
const DEFAULT_MAX_ZZ: f64 = 10e3;
const DEFAULT_MIN_DETUNING: f64 = 30e6;
/// The transitions whose frequencies a qubit's record may have.
const TRANSITIONS: [&str; 2] = ["clock_freqs:f01", "clock_freqs:f12"];

impl Session {
    pub(super) fn measure_apart(
        &mut self,
        node: &Node,
        records: &[(String, Record)],
    ) -> Result<Measured, Error> {
        let apart = self.get_apart(node)?;
        let groups = self.get_groups(records, apart);
        // What was measured of each qubit, at its place in `records`: `None` until its group has run.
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
        let mut sweeps = Vec::new();
        let mut values = Vec::new();
        for part in gathered {
            let (qubit_sweeps, qubit_values) = part.expect("every qubit is in a group");
            sweeps.push(qubit_sweeps);
            values.push(qubit_values);
        }
        Ok(Measured {
            sweeps,
            values,
            device_file: device_file.expect("a node has a qubit"),
        })
    }

    /// The qubits, as places in `records`, in groups none of whose qubits are to be measured apart: each joins
    /// the first group it can.
    fn get_groups(&self, records: &[(String, Record)], apart: (f64, f64)) -> Vec<Vec<usize>> {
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
        groups
    }

    /// The node's `max_zz` and `min_detuning`, from its all section.
    pub(super) fn get_apart(&self, node: &Node) -> Result<(f64, f64), Error> {
        let overrides = self.config.nodes.get_overrides(node.name, "all");
        Ok((
            get_frequency_or(&overrides, MAX_ZZ, DEFAULT_MAX_ZZ)?,
            get_frequency_or(&overrides, MIN_DETUNING, DEFAULT_MIN_DETUNING)?,
        ))
    }

    pub(super) fn are_apart(&self, first: &str, second: &str, apart: (f64, f64)) -> bool {
        are_apart(&self.state, &self.config.couplers, first, second, apart)
    }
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
    let is_coupled =
        (couplers.iter()).any(|coupler| is_coupled_by(state, coupler, [first, second], max_zz));
    let own = get_transition_frequencies(state, first);
    let other = get_transition_frequencies(state, second);
    let is_close = (own.iter()).any(|a| (other.iter()).any(|b| (a - b).abs() < min_detuning));
    is_coupled || is_close
}

/// Whether `coupler` joins the two qubits, and their static ZZ there is not known to be within `max_zz`.
fn is_coupled_by(state: &DeviceState, coupler: &str, qubits: [&str; 2], max_zz: f64) -> bool {
    let Some(record) = state.couplers.get(coupler) else {
        return false;
    };
    let roles: Vec<Option<&str>> = (ROLES.iter())
        .map(|role| get_value(record, role).and_then(Value::as_str))
        .collect();
    let joins = qubits.iter().all(|qubit| roles.contains(&Some(*qubit)));
    let zz = get_value(record, "zz_coupling").and_then(Value::as_f64);
    joins && zz.is_none_or(|zz| zz.abs() > max_zz)
}

/// The frequencies of the qubit's transitions that are known.
fn get_transition_frequencies(state: &DeviceState, qubit: &str) -> Vec<f64> {
    let mut frequencies = Vec::new();
    let Some(record) = state.transmons.get(qubit) else {
        return frequencies;
    };
    for path in TRANSITIONS {
        if let Some(frequency) = get_value(record, path).and_then(Value::as_f64) {
            frequencies.push(frequency);
        }
    }
    frequencies
}

/// The all section's frequency `name`, 0 or more, or `default`.
fn get_frequency_or(overrides: &Record, name: &str, default: f64) -> Result<f64, Error> {
    if overrides.get(name).is_none() {
        return Ok(default);
    }
    let value = get_number(overrides, "the all section", name)?;
    if !(value.is_finite() && value >= 0.0) {
        return Err(Error::invalid_input(format!(
            "{name} is {value}: give a frequency of 0 Hz or more"
        )));
    }
    Ok(value)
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
}
