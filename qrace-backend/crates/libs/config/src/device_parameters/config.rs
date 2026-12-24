// This code is part of Tergite
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! The backend config, backend_config.toml, with its calibration seed

use std::collections::BTreeMap;
use std::path::Path;

use indexmap::IndexMap;
use serde::Serialize;
use serde_json::{Map, Value};

use super::calibration::{FrameKind, Scalar};
use super::chip::SimulatorConfig;
use super::read_toml;
use super::recipes::{Recipe, read_recipes};
use crate::datetime::utc_now_str;
use crate::lax::{Coerced, Fields, coerce_at, to_float, to_int, to_str};
use crate::pyjson::float_repr;
use crate::{ConfigError, ErrorDetail, Loc, ValidationError};

/// Where a positive phase shift moves a qubit's drive carrier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PhaseDirection {
    Ahead,
    Behind,
}

pub(crate) fn to_phase_direction(value: &Value) -> Coerced<PhaseDirection> {
    match value.as_str() {
        Some("ahead") => Ok(PhaseDirection::Ahead),
        Some("behind") => Ok(PhaseDirection::Behind),
        _ => Err((
            "literal_error",
            "Input should be 'ahead' or 'behind'".to_owned(),
        )),
    }
}

/// The basic config of the backend
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GeneralConfig {
    pub name: String,
    pub num_qubits: i64,
    pub num_couplers: i64,
    pub num_resonators: i64,
    pub dt: f64,
    pub dtm: f64,
    /// the most classical bits a circuit may have
    pub max_clbits: i64,
    pub description: String,
    pub is_active: bool,
    pub characterized: bool,
    pub open_pulse: bool,
    pub simulator: bool,
    pub version: String,
    pub online_date: String,
}

impl GeneralConfig {
    pub fn from_value(value: &Value) -> Result<Self, ValidationError> {
        validated("_BackendGeneralConfig", |errors| {
            let mut fields = Fields::at(value, Vec::new(), errors);
            let name = fields.required_str("name");
            let num_qubits = fields.required("num_qubits", to_int);
            let num_couplers = fields.required("num_couplers", to_int);
            let num_resonators = fields.required("num_resonators", to_int);
            let dt = fields.required("dt", to_float);
            let dtm = fields.required("dtm", to_float);
            let max_clbits = fields.optional("max_clbits", to_int).unwrap_or(1024);
            if max_clbits < 1 {
                fields.fail(
                    "max_clbits",
                    "greater_than_equal",
                    "Input should be greater than or equal to 1".to_owned(),
                );
            }
            Self {
                name: name.unwrap_or_default(),
                num_qubits: num_qubits.unwrap_or_default(),
                num_couplers: num_couplers.unwrap_or_default(),
                num_resonators: num_resonators.unwrap_or_default(),
                dt: dt.unwrap_or_default(),
                dtm: dtm.unwrap_or_default(),
                max_clbits,
                description: fields.str_or("description", ""),
                is_active: fields.bool_or("is_active", true),
                characterized: fields.bool_or("characterized", true),
                open_pulse: fields.bool_or("open_pulse", true),
                simulator: fields.bool_or("simulator", false),
                version: fields.str_or("version", "0.0.0"),
                online_date: fields
                    .optional("online_date", to_str)
                    .unwrap_or_else(utc_now_str),
            }
        })
    }
}

/// The device config of the backend
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DeviceConfig {
    pub qubit_ids: Vec<String>,
    pub discriminators: Vec<String>,
    /// each coupler's qubits, e.g. `u1 = ["q1", "q2"]`
    pub coupling_dict: IndexMap<String, (String, String)>,
    pub coordinates: Vec<(i64, i64)>,
    pub meas_map: Vec<Vec<i64>>,
    pub qubit_parameters: Vec<String>,
    pub resonator_parameters: Vec<String>,
    pub coupler_parameters: Vec<String>,
    pub discriminator_parameters: IndexMap<String, Vec<String>>,
    pub fixed_duration_couplers: Vec<String>,
    pub phase_directions: IndexMap<String, PhaseDirection>,
}

impl DeviceConfig {
    pub fn from_value(value: &Value) -> Result<Self, ValidationError> {
        const TITLE: &str = "_BackendDeviceConfig";
        let value = read_reverse_phase_qubits(value);
        let config = validated(TITLE, |errors| {
            let mut fields = Fields::at(&value, Vec::new(), errors);
            let qubit_ids = read_qubit_ids(&mut fields, &value);
            let discriminators = strings(&mut fields, "discriminators")
                .unwrap_or_else(|| vec!["lda".to_owned(), "thresholded_acquisition".to_owned()]);
            let coupling_dict = fields
                .optional_map("coupling_dict", |value, loc, errors, _| {
                    pair(value, loc, errors, to_str)
                })
                .unwrap_or_default();
            let coordinates = fields
                .optional_list("coordinates", |value, loc, errors| {
                    pair(value, loc, errors, to_int)
                })
                .unwrap_or_default();
            let meas_map = fields
                .optional_list("meas_map", |value, loc, errors| {
                    list(value, loc, errors, to_int)
                })
                .unwrap_or_default();
            let qubit_parameters = strings(&mut fields, "qubit_parameters").unwrap_or_default();
            let resonator_parameters =
                strings(&mut fields, "resonator_parameters").unwrap_or_default();
            let coupler_parameters = strings(&mut fields, "coupler_parameters").unwrap_or_default();
            let discriminator_parameters = fields
                .optional_map("discriminator_parameters", |value, loc, errors, _| {
                    list(value, loc, errors, to_str)
                })
                .unwrap_or_default();
            let fixed_duration_couplers =
                strings(&mut fields, "fixed_duration_couplers").unwrap_or_default();
            let phase_directions = fields
                .optional_map("phase_directions", |value, loc, errors, _| {
                    coerce_at(value, loc, errors, to_phase_direction)
                })
                .unwrap_or_default();
            Self {
                qubit_ids,
                discriminators,
                coupling_dict,
                coordinates,
                meas_map,
                qubit_parameters,
                resonator_parameters,
                coupler_parameters,
                discriminator_parameters,
                fixed_duration_couplers,
                phase_directions,
            }
        })?;
        let refused = |message: String| ValidationError::value(TITLE, message);
        config.check_phase_directions().map_err(refused)?;
        config.check_ids_are_numbered().map_err(refused)?;
        Ok(config)
    }

    /// Requires the phase directions to name qubits of the device
    fn check_phase_directions(&self) -> Result<(), String> {
        let mut unknown: Vec<&String> = self
            .phase_directions
            .keys()
            .filter(|qubit| !self.qubit_ids.contains(qubit))
            .collect();
        unknown.sort();
        if unknown.is_empty() {
            return Ok(());
        }
        Err(format!(
            "phase_directions names qubits {} the device lacks",
            list_repr(&unknown)
        ))
    }

    /// Requires the qubits' and couplers' numbers, which the coupling maps are of
    fn check_ids_are_numbered(&self) -> Result<(), String> {
        for (coupler, (first, second)) in &self.coupling_dict {
            for id in [coupler, first, second] {
                get_number(id)?;
            }
        }
        Ok(())
    }

    /// The numbers in the qubits' ids, in order, e.g. [12, 13] of q13 and q12: the qubit of
    /// index i in a job's circuit is the i-th
    pub fn qubit_numbers(&self) -> Vec<i64> {
        let mut numbers: Vec<i64> = self
            .qubit_ids
            .iter()
            .filter_map(|id| get_number(id).ok())
            .collect();
        numbers.sort_unstable();
        numbers
    }

    /// The bi-directional couplings, each qubit by its index in qubit_ids; with no couplers,
    /// each qubit coupled with itself
    pub fn coupling_map(&self) -> Result<Vec<(usize, usize)>, ConfigError> {
        if self.coupling_dict.is_empty() {
            return Ok((0..self.qubit_ids.len())
                .map(|index| (index, index))
                .collect());
        }
        let index = |id: &String| {
            self.qubit_ids
                .iter()
                .position(|other| other == id)
                .ok_or_else(|| ConfigError::Refused(format!("'{id}'")))
        };
        let mut couplings = Vec::new();
        for (first, second) in self.coupling_dict.values() {
            couplings.push((index(first)?, index(second)?));
        }
        for position in 0..couplings.len() {
            let (first, second) = couplings[position];
            couplings.push((second, first));
        }
        Ok(couplings)
    }

    /// The bi-directional couplings, each with its coupler, by the numbers in their ids
    pub fn qubit_ids_coupler_map(&self) -> Vec<((i64, i64), i64)> {
        let number = |id: &str| get_number(id).unwrap_or_default();
        let mut couplings = Vec::new();
        for (coupler, (first, second)) in &self.coupling_dict {
            couplings.push(((number(first), number(second)), number(coupler)));
        }
        for position in 0..couplings.len() {
            let ((first, second), coupler) = couplings[position];
            couplings.push(((second, first), coupler));
        }
        couplings
    }
}

/// The number in a qubit's or coupler's id, e.g. 2 of q2
pub(crate) fn get_number(id: &str) -> Result<i64, String> {
    let digits = id.trim_matches('q').trim_matches('u');
    match crate::lax::parse_int(digits) {
        Some(number) if !digits.contains('.') => Ok(number),
        _ => Err(format!(
            "invalid literal for int() with base 10: '{digits}'"
        )),
    }
}

/// Takes the qubits of the deprecated reverse_phase_qubits to be ahead, where
/// phase_directions does not say
fn read_reverse_phase_qubits(value: &Value) -> Value {
    let mut value = value.clone();
    let Some(table) = value.as_object_mut() else {
        return value;
    };
    let Some(reversed) = table.shift_remove("reverse_phase_qubits") else {
        return value;
    };
    let mut known = Vec::new();
    if let Some(Value::Array(ids)) = table.get("qubit_ids") {
        known.clone_from(ids);
    }
    let mut ahead = Vec::new();
    if let Value::Array(listed) = reversed {
        for qubit in &listed {
            if let Some(name) = qubit.as_str()
                && known.contains(qubit)
            {
                ahead.push(name.to_owned());
            }
        }
    }
    let reversed = ahead;
    if !reversed.is_empty() {
        eprintln!(
            "reverse_phase_qubits is deprecated: use phase_directions, with each of {} \"ahead\"",
            list_repr(&reversed.iter().collect::<Vec<_>>())
        );
    }
    let mut directions: Map<String, Value> = reversed
        .into_iter()
        .map(|qubit| (qubit, "ahead".into()))
        .collect();
    match table.get("phase_directions") {
        Some(Value::Object(given)) => {
            directions.extend(given.clone());
        }
        Some(_) => return value,
        None => {}
    }
    table.insert("phase_directions".to_owned(), directions.into());
    value
}

/// The device's qubits, which it must list, in the order of their numbers
fn read_qubit_ids(fields: &mut Fields, section: &Value) -> Vec<String> {
    if let Some(table) = section.as_object()
        && !table.contains_key("qubit_ids")
    {
        fields.required::<()>("qubit_ids", |_| Ok(()));
    }
    let Some(ids) = strings(fields, "qubit_ids") else {
        return Vec::new();
    };
    check_qubit_order(fields, &ids);
    ids
}

fn check_qubit_order(fields: &mut Fields, ids: &[String]) {
    match ids
        .iter()
        .map(|id| get_number(id))
        .collect::<Result<Vec<_>, _>>()
    {
        Err(message) => fields.value_error("qubit_ids", message),
        Ok(numbers) if !numbers.is_sorted() => fields.value_error(
            "qubit_ids",
            format!(
                "qubit_ids {} are not in the order of their numbers",
                list_repr(&ids.iter().collect::<Vec<_>>())
            ),
        ),
        Ok(_) => {}
    }
}

/// The strings as Python's repr of a list of them
pub(crate) fn list_repr(items: &[&String]) -> String {
    let items: Vec<String> = items.iter().map(|item| format!("'{item}'")).collect();
    format!("[{}]", items.join(", "))
}

fn strings(fields: &mut Fields, name: &str) -> Option<Vec<String>> {
    fields.optional_list(name, |value, loc, errors| {
        coerce_at(value, loc, errors, to_str)
    })
}

/// A list, each item coerced by `coerce`
// generic over `T`: strings or integers
fn list<T>(
    value: &Value,
    loc: Vec<Loc>,
    errors: &mut Vec<ErrorDetail>,
    coerce: impl Fn(&Value) -> Coerced<T>,
) -> Option<Vec<T>> {
    let Some(items) = value.as_array() else {
        return coerce_at(value, loc, errors, |_| {
            Err(("list_type", "Input should be a valid list".to_owned()))
        });
    };
    items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let mut loc = loc.clone();
            loc.push(index.into());
            coerce_at(item, loc, errors, &coerce)
        })
        .collect()
}

/// A list of two items
fn pair<T>(
    value: &Value,
    loc: Vec<Loc>,
    errors: &mut Vec<ErrorDetail>,
    coerce: impl Fn(&Value) -> Coerced<T>,
) -> Option<(T, T)> {
    let items = value.as_array().map(Vec::len);
    if items != Some(2) {
        return coerce_at(value, loc, errors, |_| {
            Err((
                "tuple_type",
                "Input should be a valid tuple of 2 items".to_owned(),
            ))
        });
    }
    let mut items = list(value, loc, errors, coerce)?.into_iter();
    Some((items.next()?, items.next()?))
}

/// The calibration of a calibration seed file
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct CalibrationConfig {
    /// each field's unit, of `qubit`, `readout_resonator`, `discriminators` and `coupler`
    pub units: IndexMap<String, IndexMap<String, String>>,
    pub qubit: Vec<IndexMap<String, Scalar>>,
    pub readout_resonator: Vec<IndexMap<String, Scalar>>,
    pub discriminators: IndexMap<String, IndexMap<String, IndexMap<String, Scalar>>>,
    pub coupler: Vec<IndexMap<String, Scalar>>,
}

impl CalibrationConfig {
    pub fn from_value(value: &Value) -> Result<Self, ValidationError> {
        validated("_BackendCalibrationConfig", |errors| {
            let mut fields = Fields::at(value, Vec::new(), errors);
            let units = fields.optional_map("units", read_units).unwrap_or_default();
            let mut records = |name: &str| {
                fields
                    .optional_list(name, |value, loc, errors| table(value, loc, errors, scalar))
                    .unwrap_or_default()
            };
            let qubit = records("qubit");
            let readout_resonator = records("readout_resonator");
            let coupler = records("coupler");
            let discriminators = fields
                .optional_map("discriminators", |value, loc, errors, _| {
                    table(value, loc, errors, |value, loc, errors| {
                        table(value, loc, errors, scalar)
                    })
                })
                .unwrap_or_default();
            Self {
                units,
                qubit,
                readout_resonator,
                discriminators,
                coupler,
            }
        })
    }
}

/// The units of the fields of one kind of record
fn read_units(
    value: &Value,
    loc: Vec<Loc>,
    errors: &mut Vec<ErrorDetail>,
    kind: &str,
) -> Option<IndexMap<String, String>> {
    let known = ["qubit", "readout_resonator", "discriminators", "coupler"];
    if !known.contains(&kind) {
        return coerce_at(value, loc, errors, |_| {
            Err((
                "literal_error",
                "Input should be 'qubit', 'readout_resonator', 'discriminators' or 'coupler'"
                    .to_owned(),
            ))
        });
    }
    table(value, loc, errors, |value, loc, errors| {
        coerce_at(value, loc, errors, to_str)
    })
}

fn scalar(value: &Value, loc: Vec<Loc>, errors: &mut Vec<ErrorDetail>) -> Option<Scalar> {
    match value {
        Value::String(text) => Some(Scalar::Str(text.clone())),
        value => coerce_at(value, loc, errors, to_float).map(Scalar::Float),
    }
}

/// A table, each entry read by `read`
fn table<T>(
    value: &Value,
    loc: Vec<Loc>,
    errors: &mut Vec<ErrorDetail>,
    read: impl Fn(&Value, Vec<Loc>, &mut Vec<ErrorDetail>) -> Option<T>,
) -> Option<IndexMap<String, T>> {
    let Some(entries) = value.as_object() else {
        return coerce_at(value, loc, errors, |_| {
            Err(("dict_type", "Input should be a valid dictionary".to_owned()))
        });
    };
    let mut table = IndexMap::new();
    for (key, value) in entries {
        let mut loc = loc.clone();
        loc.push(key.as_str().into());
        // an entry that is invalid is left out, and noted by `read`
        if let Some(value) = read(value, loc, errors) {
            table.insert(key.clone(), value);
        }
    }
    Some(table)
}

/// What a device's pulse-level jobs may play; a kind of frame a limit by kind leaves out may
/// not be played
#[derive(Debug, Clone, PartialEq, Serialize, serde::Deserialize)]
pub struct PulseLimits {
    pub max_amplitude: IndexMap<FrameKind, f64>,
    pub max_frequency_offset: f64,
    pub max_energy_per_shot: IndexMap<FrameKind, f64>,
    pub max_energy_per_job: IndexMap<FrameKind, f64>,
    pub max_pulse_duration: f64,
    pub max_samples_per_waveform: i64,
    pub max_capture_duration: f64,
}

impl PulseLimits {
    fn read(fields: &mut Fields) -> Self {
        let limits = Self {
            max_amplitude: limits_by_kind(fields, "max_amplitude"),
            max_frequency_offset: required_not_negative(fields, "max_frequency_offset"),
            max_energy_per_shot: limits_by_kind(fields, "max_energy_per_shot"),
            max_energy_per_job: limits_by_kind(fields, "max_energy_per_job"),
            max_pulse_duration: required_not_negative(fields, "max_pulse_duration"),
            max_samples_per_waveform: fields
                .required("max_samples_per_waveform", to_int)
                .unwrap_or_default(),
            max_capture_duration: required_not_negative(fields, "max_capture_duration"),
        };
        if limits.max_samples_per_waveform < 0 {
            fields.fail(
                "max_samples_per_waveform",
                "greater_than_equal",
                not_negative(),
            );
        }
        fields.forbid_extra(&[
            "max_amplitude",
            "max_frequency_offset",
            "max_energy_per_shot",
            "max_energy_per_job",
            "max_pulse_duration",
            "max_samples_per_waveform",
            "max_capture_duration",
        ]);
        limits
    }
}

/// A limit that must be given, and may not be negative
fn required_not_negative(fields: &mut Fields, name: &str) -> f64 {
    let value = fields.required(name, to_float).unwrap_or_default();
    if value.is_nan() || value < 0.0 {
        fields.fail(name, "greater_than_equal", not_negative());
    }
    value
}

/// A limit of each kind of frame that the table names
fn limits_by_kind(fields: &mut Fields, name: &str) -> IndexMap<FrameKind, f64> {
    fields.required::<()>(name, |_| Ok(()));
    let limits = fields.optional_map(name, |value, loc, errors, key| {
        let Some(kind) = FrameKind::from_name(key) else {
            return coerce_at(value, loc, errors, |_| {
                Err((
                    "literal_error",
                    "Input should be 'drive', 'readout' or 'coupler'".to_owned(),
                ))
            });
        };
        let limit = coerce_at(value, loc, errors, |value| {
            let limit = to_float(value)?;
            if limit >= 0.0 {
                Ok(limit)
            } else {
                Err(("greater_than_equal", not_negative()))
            }
        })?;
        Some((kind, limit))
    });
    limits.unwrap_or_default().into_values().collect()
}

pub(crate) fn not_negative() -> String {
    "Input should be greater than or equal to 0".to_owned()
}

/// Runs a model's validation, and gets the model if it found nothing invalid
// generic over the model `T` that `read` makes, whose errors go to the list it is given
pub(crate) fn validated<T>(
    title: &str,
    read: impl FnOnce(&mut Vec<ErrorDetail>) -> T,
) -> Result<T, ValidationError> {
    let mut errors = Vec::new();
    let model = read(&mut errors);
    if errors.is_empty() {
        Ok(model)
    } else {
        Err(ValidationError {
            title: title.to_owned(),
            errors,
        })
    }
}

/// A float as Python writes it in a message
pub(crate) fn number(value: f64) -> String {
    float_repr(value)
}

/// The configuration of a backend, as read from its file and its calibration seed
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BackendConfig {
    pub name: String,
    pub general_config: GeneralConfig,
    pub device_config: DeviceConfig,
    /// free tables, which the device's info carries as they are
    pub gates: IndexMap<String, Map<String, Value>>,
    pub calibration_config: Option<CalibrationConfig>,
    /// none takes no pulse-level jobs
    pub pulse_limits: Option<PulseLimits>,
    /// a simulated device's chip; none of a chip on clusters
    pub simulator: Option<SimulatorConfig>,
    /// the recalibration recipes, by name
    // left out where there are none, so that a config without them serialises as before
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub recipes: BTreeMap<String, Recipe>,
}

impl BackendConfig {
    /// Reads the backend config TOML file and the calibration seed, whose calibration is left
    /// out if the file or its section is missing
    pub fn from_toml(file: &Path, seed_file: &Path) -> Result<Self, ConfigError> {
        let config = read_toml(file)?.ok_or_else(|| {
            ConfigError::io(file, std::io::Error::from(std::io::ErrorKind::NotFound))
        })?;
        let calibration_config = read_calibration_seed(seed_file)?;
        let empty = Value::Object(Map::new());
        let section = |name: &str| config.get(name).unwrap_or(&empty);
        let general_config = GeneralConfig::from_value(section("general_config"))?;
        let device_config = DeviceConfig::from_value(section("device_config"))?;
        let gates = read_gates(section("gates"))?;
        Ok(Self::new(
            general_config,
            device_config,
            gates,
            calibration_config,
            config.get("pulse_limits"),
            config.get("simulator"),
            config.get("recalibration"),
        )?)
    }

    /// Puts the parts of a config together, and checks what spans them
    pub fn new(
        general_config: GeneralConfig,
        device_config: DeviceConfig,
        gates: IndexMap<String, Map<String, Value>>,
        calibration_config: Option<CalibrationConfig>,
        pulse_limits: Option<&Value>,
        simulator: Option<&Value>,
        recalibration: Option<&Value>,
    ) -> Result<Self, ValidationError> {
        const TITLE: &str = "BackendConfig";
        let (pulse_limits, simulator, recipes) = validated(TITLE, |errors| {
            // all are read before any is refused, so that all their errors are listed
            let pulse_limits = pulse_limits.map(|value| {
                let loc = vec!["pulse_limits".into()];
                PulseLimits::read(&mut Fields::at(value, loc, errors))
            });
            let simulator = match simulator {
                Some(value) => SimulatorConfig::read(value, vec!["simulator".into()], errors),
                None => None,
            };
            let recipes = match recalibration {
                Some(section) => read_recipes(section, errors),
                None => BTreeMap::new(),
            };
            (pulse_limits, simulator, recipes)
        })?;
        if general_config.simulator && calibration_config.is_none() {
            return Err(ValidationError::value(
                TITLE,
                "Calibration config is required for simulators.",
            ));
        }
        Ok(Self {
            name: general_config.name.clone(),
            general_config,
            device_config,
            gates,
            calibration_config,
            pulse_limits,
            simulator,
            recipes,
        })
    }
}

/// The calibration of the seed file; none if the file or its section is missing
fn read_calibration_seed(file: &Path) -> Result<Option<CalibrationConfig>, ConfigError> {
    let Some(seed) = read_toml(file)? else {
        return Ok(None);
    };
    let Some(section) = seed.get("calibration_config") else {
        return Ok(None);
    };
    Ok(Some(CalibrationConfig::from_value(section)?))
}

fn read_gates(value: &Value) -> Result<IndexMap<String, Map<String, Value>>, ValidationError> {
    validated("BackendConfig", |errors| {
        table(value, vec!["gates".into()], errors, |value, loc, errors| {
            table(value, loc, errors, |value, _, _| Some(value.clone()))
                .map(|gate| gate.into_iter().collect::<Map<String, Value>>())
        })
        .unwrap_or_default()
    })
}
