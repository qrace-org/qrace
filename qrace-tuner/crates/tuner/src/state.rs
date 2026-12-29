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

//! The device state: each element's values, and its status per node. A run's `results.json` is it, in
//! tergite-tuner's shape.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::Error;
use crate::calibration_seed::write_calibration_seed;
use crate::config::{Format, parse, read};

/// An element's values, nested by the segments of their paths: `clock_freqs:readout` is
/// `{"clock_freqs": {"readout": ...}}`.
pub type Record = Map<String, Value>;

/// The suffix of the field that keeps a stored fit's error beside its value: `clock_freqs:readout_error`.
pub const ERROR_SUFFIX: &str = "_error";

/// What is known of the device: each element's values and, for each node it was run for, its status.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeviceState {
    /// Each qubit's values, by name.
    #[serde(default)]
    pub transmons: BTreeMap<String, Record>,
    /// Each coupler's values, by name.
    #[serde(default)]
    pub couplers: BTreeMap<String, Record>,
    /// Each element's status for each node it was run for.
    #[serde(default)]
    pub cs: BTreeMap<String, BTreeMap<String, Status>>,
}

/// Whether an element's last run of a node calibrated it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Calibrated,
    NotCalibrated,
}

impl DeviceState {
    /// A state read from a `results.json` a run wrote.
    pub fn from_json(text: &str) -> Result<Self, Error> {
        Self::parse(text, Format::Json)
    }

    /// A state read from text of `format`.
    pub fn parse(text: &str, format: Format) -> Result<Self, Error> {
        parse(text, format, "the results")
    }

    /// Reads a file of JSON, as `results.json`, or TOML, by its extension.
    pub fn read(path: &Path) -> Result<Self, Error> {
        read(path, "the results")
    }

    /// The state as a run writes it into `results.json`.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default() + "\n"
    }

    /// The state as the text of a calibration seed file, `calibration.seed.toml`, which qrace-backend starts from.
    /// The couplers are numbered from 0, in the order of their names.
    ///
    /// # Errors
    ///
    /// A qubit is not named as `q12` is, a coupler has no `control_qubit` or `target_qubit`, a value is not a number, or a
    /// `cz_mixer_frequency` is not above 0.
    pub fn to_calibration_seed(&self) -> Result<String, Error> {
        write_calibration_seed(self)
    }

    /// Lays `other` over this state: its values over these, field by field, and its statuses.
    pub fn load(&mut self, other: &DeviceState) {
        merge_records(&mut self.transmons, &other.transmons);
        merge_records(&mut self.couplers, &other.couplers);
        for (element, statuses) in &other.cs {
            let target = self.cs.entry(element.clone()).or_default();
            for (node, status) in statuses {
                target.insert(node.clone(), *status);
            }
        }
    }
}

/// The value at a colon-separated `path`, such as `measure:pulse_amp`.
// `'a`: the value returned is the record's own, borrowed, not a copy.
pub fn get_value<'a>(record: &'a Record, path: &str) -> Option<&'a Value> {
    let mut segments = path.split(':');
    let mut value = record.get(segments.next()?)?;
    for segment in segments {
        value = value.as_object()?.get(segment)?;
    }
    Some(value)
}

/// The number at `path`, or an error that names the element and the path.
pub fn get_number(record: &Record, element: &str, path: &str) -> Result<f64, Error> {
    match get_value(record, path) {
        Some(Value::Number(number)) => number
            .as_f64()
            .ok_or_else(|| Error::invalid_input(format!("{element} {path} is not a number"))),
        // JSON has no NaN or infinity: TOML's become null.
        Some(Value::Null) => Err(Error::invalid_input(format!(
            "{element} {path} is not a finite number"
        ))),
        Some(other) => Err(Error::invalid_input(format!(
            "{element} {path} is {other}, not a number"
        ))),
        None => Err(Error::invalid_input(format!(
            "{element} has no {path}: give it in the device or the node configuration"
        ))),
    }
}

/// Sets the value at a colon-separated `path`, making the tables on the way.
pub fn set_value(record: &mut Record, path: &str, value: Value) {
    let segments: Vec<&str> = path.split(':').collect();
    let (last, tables) = segments.split_last().expect("a path has a segment");
    let mut table = record;
    for segment in tables {
        let entry = table
            .entry(*segment)
            .or_insert_with(|| Value::Object(Map::new()));
        if !entry.is_object() {
            *entry = Value::Object(Map::new());
        }
        table = entry.as_object_mut().expect("made a table above");
    }
    table.insert((*last).to_string(), value);
}

/// Removes the value at `path`, a colon-separated path, if there is one.
pub fn remove_value(record: &mut Record, path: &str) {
    let segments: Vec<&str> = path.split(':').collect();
    let (last, tables) = segments.split_last().expect("a path has a segment");
    let mut table = record;
    for segment in tables {
        match table.get_mut(*segment) {
            Some(Value::Object(nested)) => table = nested,
            _ => return,
        }
    }
    table.remove(*last);
}

/// Lays `source` over `target`, table by table; a field of `source` may be a colon-separated path.
pub fn merge(target: &mut Record, source: &Record) {
    for (field, value) in source {
        match value {
            Value::Object(table) => {
                let mut nested = match get_value(target, field) {
                    Some(Value::Object(existing)) => existing.clone(),
                    _ => Map::new(),
                };
                merge(&mut nested, table);
                set_value(target, field, Value::Object(nested));
            }
            _ => set_value(target, field, value.clone()),
        }
    }
}

/// Lays each element's record of `source` over its record in `target`.
fn merge_records(target: &mut BTreeMap<String, Record>, source: &BTreeMap<String, Record>) {
    for (element, record) in source {
        merge(target.entry(element.clone()).or_default(), record);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// The record a JSON object is.
    fn get_record(value: Value) -> Record {
        value.as_object().unwrap().clone()
    }

    #[test]
    fn a_path_reads_and_writes_nested_tables() {
        let mut record = get_record(json!({"measure": {"pulse_amp": 0.1}}));

        set_value(&mut record, "clock_freqs:readout", json!(6.5e9));

        assert_eq!(get_value(&record, "measure:pulse_amp"), Some(&json!(0.1)));
        assert_eq!(record["clock_freqs"], json!({"readout": 6.5e9}));
        assert_eq!(get_value(&record, "measure:missing"), None);
        assert_eq!(get_value(&record, "measure:pulse_amp:deeper"), None);
    }

    #[test]
    fn merging_keeps_what_the_source_does_not_set() {
        let mut target = get_record(json!({"measure": {"pulse_amp": 0.1, "acq_delay": 2e-7}}));
        let source = get_record(json!({"measure": {"pulse_amp": 0.2}, "reset:duration": 6e-5}));

        merge(&mut target, &source);

        let expected =
            json!({"measure": {"pulse_amp": 0.2, "acq_delay": 2e-7}, "reset": {"duration": 6e-5}});
        assert_eq!(Value::Object(target), expected);
    }
}
