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

//! The device configuration: qblox-scheduler's `QuantumDevice`, as it writes it to a file.

mod array;
mod number;
mod rules;
mod transmon;

use std::borrow::Cow;
use std::collections::BTreeMap;

use crate::error::{Error, ErrorKind, Result};
use num_complex::Complex64;
use serde::{Deserialize, Serialize};

use crate::schedule::complex;

pub use rules::{
    AcquisitionNaming, DeviceFrame, GateSet, MeasurementStart, ProgramRules, WaveformSampling,
};
pub use transmon::{
    BasicTransmonElement, ClocksFrequencies, DispersiveMeasurement, IdlingReset, PhaseDirection,
    Ports, RxyDrag, RzPhase,
};

/// What marks a file of quantify-scheduler, which names its Python classes this way.
const LEGACY_MARK: &str = "\"deserialization_type\"";

/// The qubits of a device and what it takes to do a gate on each.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuantumDevice {
    #[serde(default)]
    pub name: String,
    /// The qubits, by name.
    pub elements: BTreeMap<String, DeviceElement>,
    /// The couplings between two qubits, by `<parent>_<child>`. Read; no gate uses them yet.
    #[serde(default)]
    pub edges: BTreeMap<String, Edge>,
    /// Read so that a file that has it is not refused: a schedule has its own repetitions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cfg_sched_repetitions: Option<u32>,
    /// Read so that a file that has it is not refused: a schedule is never changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep_original_schedule: Option<bool>,
    /// The hardware configuration, when the file carries it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hardware_config: Option<serde_json::Value>,
    #[serde(default)]
    pub scheduling_strategy: SchedulingStrategy,
    /// How a program is converted for this device. An extension of qrace-control.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program_rules: Option<ProgramRules>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "element_type")]
pub enum DeviceElement {
    BasicTransmonElement(BasicTransmonElement),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "edge_type")]
pub enum Edge {
    CompositeSquareEdge(CompositeSquareEdge),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompositeSquareEdge {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub parent_element_name: String,
    pub child_element_name: String,
    #[serde(default)]
    pub cz: ControlledZ,
}

/// A controlled-Z done with a square flux pulse on the parent.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ControlledZ {
    #[serde(default, skip_serializing)]
    name: Option<String>,
    #[serde(default, with = "number")]
    pub square_amp: Option<f64>,
    #[serde(default, with = "number")]
    pub square_duration: Option<f64>,
    /// Degrees.
    #[serde(default, with = "number")]
    pub parent_phase_correction: Option<f64>,
    /// Degrees.
    #[serde(default, with = "number")]
    pub child_phase_correction: Option<f64>,
    /// A flux pulse of any shape, played instead of the square one. An extension of
    /// qrace-control.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flux_pulse: Option<FluxPulse>,
}

/// The flux pulse of a controlled-Z that is done in turn: a wait, the pulse, a wait, then
/// the shifts of the qubits' phases, and then `rz.duration` of the qubit that has the
/// longer one.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FluxPulse {
    /// A sample for each nanosecond; with none, nothing is played and there are no waits.
    #[serde(with = "complex::list", skip_serializing_if = "Vec::is_empty")]
    pub samples: Vec<Complex64>,
    /// Seconds waited before the pulse and again after it.
    pub wait_time: f64,
    /// `<parent>:fl` when not set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<String>,
    /// `cl0.baseband` when not set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clock: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SchedulingStrategy {
    /// Each operation as soon as what it is placed against allows.
    #[default]
    Asap,
    /// Each operation as late as what is placed after it allows, read one of two ways for
    /// each schedule, nested ones included.
    ///
    /// In order, as a [converted](crate::schedule::convert_to_schedule) program places its operations:
    /// some operation is placed against one before it. A placement then says what an operation
    /// follows, by at least its `rel_time`. The schedule is timed as soon as possible, and each
    /// operation then moved as late as those placed after it allow; one that nothing is placed
    /// after ends with the schedule, which is as long as it is as soon as possible. So a gate
    /// ends where the next on any of its qubits or bits starts, and each qubit's last ends
    /// with the circuit, as in qiskit's ALAP.
    ///
    /// - A placement that names its own point, `ref_pt_new`, is kept as it is as soon as
    ///   possible: the two operations move as one. The converter names it within a `cal` or
    ///   the body of a `defcal`, so that its pulses keep their times against each other, and in
    ///   a measurement of a register, which starts together.
    /// - A placement against the start of the first operation, which starts the schedule, is a
    ///   placement against the start of the schedule: it holds the first operation back in
    ///   nothing.
    ///
    /// Otherwise as qblox-scheduler places them: each operation against the one after it, and
    /// the last against the end of the schedule; `ref_pt` is `start` and `ref_pt_new` `end`
    /// if left out. An operation is placed in one place there: `timing_constraints` is
    /// `Unsupported`, and so is a schedule that places one operation against one before it and
    /// another against one after it.
    ///
    /// What a gate is made of is placed as it always is.
    Alap,
}

impl QuantumDevice {
    /// A value that is not set is `null`, or `NaN` as qblox-scheduler writes it.
    pub fn from_json(text: &str) -> Result<Self> {
        check_is_not_legacy(text)?;
        let json = get_without_nan(text);
        let device = serde_json::from_str(&json).map_err(|error| get_json_error(&error))?;
        check_device(device)
    }

    /// A YAML tag, which qblox-scheduler writes to name a Python class, is the type of an
    /// element or of an edge that has none; other tags are ignored.
    pub fn from_yaml(text: &str) -> Result<Self> {
        let value: yaml_serde::Value =
            yaml_serde::from_str(text).map_err(|error| get_syntax_error("YAML", &error))?;
        let mut value = get_without_tag(value);
        if !value.is_mapping() {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "the device configuration is not a device: it is YAML, but not a mapping with \
                 'elements'",
            ));
        }
        set_types_from_tags(&mut value, "elements", "element_type");
        set_types_from_tags(&mut value, "edges", "edge_type");
        let device = yaml_serde::from_value(get_without_tags(value))
            .map_err(|error| get_parse_error(&error))?;
        check_device(device)
    }

    /// Reads a device configuration from the text of a JSON or a YAML file.
    pub fn from_json_or_yaml(text: &str) -> Result<Self> {
        if text.trim_start().starts_with('{') {
            Self::from_json(text)
        } else {
            Self::from_yaml(text)
        }
    }
}

fn check_device(device: QuantumDevice) -> Result<QuantumDevice> {
    check_element_names(&device)?;
    for (key, edge) in &device.edges {
        let Edge::CompositeSquareEdge(edge) = edge;
        check_edge(&device, key, edge)?;
    }
    if let Some(rules) = &device.program_rules {
        rules.check()?;
    }
    Ok(device)
}

/// Checks that an element that repeats its name is under it.
fn check_element_names(device: &QuantumDevice) -> Result<()> {
    for (key, element) in &device.elements {
        let DeviceElement::BasicTransmonElement(element) = element;
        if let Some(name) = &element.name
            && name != key
        {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!("the device configuration has the element '{name}' under '{key}'"),
            ));
        }
    }
    Ok(())
}

/// Checks the edge under `key`: its name, the elements it joins and its flux pulse.
fn check_edge(device: &QuantumDevice, key: &str, edge: &CompositeSquareEdge) -> Result<()> {
    if let Some(name) = &edge.name
        && name != key
    {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("the device configuration has the edge '{name}' under '{key}'"),
        ));
    }
    let (parent, child) = (&edge.parent_element_name, &edge.child_element_name);
    for element in [parent, child] {
        if !device.elements.contains_key(element) {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "the edge '{key}' of the device configuration joins '{parent}' and \
                     '{child}', and '{element}' is not an element of it"
                ),
            ));
        }
    }
    if parent == child {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("the edge '{key}' of the device configuration joins '{parent}' to itself"),
        ));
    }
    if let Some(flux) = &edge.cz.flux_pulse {
        check_flux_pulse(key, &edge.cz, flux)?;
    }
    Ok(())
}

/// Refuses a `flux_pulse` beside a square pulse, or one with a wait that is not 0 s or
/// more.
fn check_flux_pulse(key: &str, cz: &ControlledZ, flux: &FluxPulse) -> Result<()> {
    if cz.square_amp.is_some() || cz.square_duration.is_some() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("the edge '{key}' has both a 'flux_pulse' and a square pulse"),
        ));
    }
    if !(flux.wait_time.is_finite() && flux.wait_time >= 0.0) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("'cz.flux_pulse.wait_time' of the edge '{key}' is not 0 s or more"),
        ));
    }
    Ok(())
}

fn check_is_not_legacy(text: &str) -> Result<()> {
    if text.contains(LEGACY_MARK) {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "the device configuration is a quantify-scheduler file; convert it with \
             'qblox-scheduler migrate-configs'",
        ));
    }
    Ok(())
}

/// Python writes a number that is not one as a bare `NaN`, which JSON does not have.
///
/// A `Cow` is the text borrowed as it is, or a changed copy of it.
fn get_without_nan(text: &str) -> Cow<'_, str> {
    const NAN: &str = "NaN";
    if !text.contains(NAN) {
        return Cow::Borrowed(text);
    }
    let mut result = String::with_capacity(text.len() + 8);
    let mut is_in_string = false;
    let mut is_escaped = false;
    let mut rest = text;
    while let Some(character) = rest.chars().next() {
        if !is_in_string && rest.starts_with(NAN) {
            result.push_str("null");
            rest = &rest[NAN.len()..];
            continue;
        }
        if is_in_string {
            is_in_string = is_escaped || character != '"';
            is_escaped = !is_escaped && character == '\\';
        } else {
            is_in_string = character == '"';
        }
        result.push(character);
        rest = &rest[character.len_utf8()..];
    }
    Cow::Owned(result)
}

/// Gives each member of a group the type its tag names, as the JSON file has it.
fn set_types_from_tags(device: &mut yaml_serde::Value, group: &str, type_key: &str) {
    use yaml_serde::Value;
    let Some(Value::Mapping(members)) = device.get_mut(group) else {
        return;
    };
    for (_, member) in members.iter_mut() {
        let Value::Tagged(tagged) = member else {
            continue;
        };
        let name = tagged.tag.to_string().trim_start_matches('!').to_owned();
        if let Value::Mapping(fields) = &mut tagged.value
            && !fields.contains_key(type_key)
        {
            fields.insert(Value::String(type_key.to_owned()), Value::String(name));
        }
    }
}

fn get_without_tag(value: yaml_serde::Value) -> yaml_serde::Value {
    match value {
        yaml_serde::Value::Tagged(tagged) => tagged.value,
        other => other,
    }
}

fn get_without_tags(value: yaml_serde::Value) -> yaml_serde::Value {
    use yaml_serde::Value;
    match value {
        Value::Tagged(tagged) => get_without_tags(tagged.value),
        Value::Sequence(items) => {
            Value::Sequence(items.into_iter().map(get_without_tags).collect())
        }
        Value::Mapping(mapping) => Value::Mapping(
            mapping
                .into_iter()
                .map(|(key, item)| (key, get_without_tags(item)))
                .collect(),
        ),
        other => other,
    }
}

/// The error of a JSON text that is not a device configuration.
fn get_json_error(error: &serde_json::Error) -> Error {
    if error.is_syntax() || error.is_eof() {
        get_syntax_error("JSON", error)
    } else {
        get_parse_error(error)
    }
}

/// `dyn Display`: the error of any reader that can be printed.
fn get_syntax_error(format: &str, error: &dyn std::fmt::Display) -> Error {
    Error::new(
        ErrorKind::InvalidInput,
        format!("the device configuration is not {format}: {error}"),
    )
}

fn get_parse_error(error: &dyn std::fmt::Display) -> Error {
    Error::new(
        ErrorKind::InvalidInput,
        format!("the device configuration cannot be read: {error}"),
    )
}
