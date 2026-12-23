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

//! The calibration data of a device, and the seed file it is written to

use std::path::Path;

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::config::{BackendConfig, CalibrationConfig};
use crate::datetime::utc_now_str;
use crate::lax::{Coerced, parse_int, to_float, to_int, to_str};
use crate::{ConfigError, ErrorDetail, Loc, ValidationError, pytoml};

/// A value of a calibration seed, or of a calibration value of no one type
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Scalar {
    Int(i64),
    Float(f64),
    Str(String),
}

impl Scalar {
    fn to_value(&self) -> Value {
        match self {
            Scalar::Int(number) => (*number).into(),
            Scalar::Float(number) => {
                // JSON has no number that is not finite
                match serde_json::Number::from_f64(*number) {
                    Some(number) => Value::Number(number),
                    None => Value::Null,
                }
            }
            Scalar::Str(text) => text.clone().into(),
        }
    }
}

/// What a frame plays on: a qubit's drive or readout line, or a coupler's flux line
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FrameKind {
    Drive,
    Readout,
    Coupler,
}

impl FrameKind {
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match name {
            "drive" => Some(Self::Drive),
            "readout" => Some(Self::Readout),
            "coupler" => Some(Self::Coupler),
            _ => None,
        }
    }
}

/// A calibrated value
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalibrationValue<T> {
    pub value: T,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub date: Option<String>,
}

/// A qubit's calibration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QubitCalibration {
    pub t1_decoherence: Option<CalibrationValue<f64>>,
    pub t2_decoherence: Option<CalibrationValue<f64>>,
    pub frequency: Option<CalibrationValue<f64>>,
    pub anharmonicity: Option<CalibrationValue<f64>>,
    pub readout_assignment_error: Option<CalibrationValue<f64>>,
    pub pi_pulse_amplitude: Option<CalibrationValue<f64>>,
    pub pi_pulse_duration: Option<CalibrationValue<f64>>,
    pub pi_pulse_motzoi: Option<CalibrationValue<f64>>,
    pub pulse_type: Option<CalibrationValue<String>>,
    pub pulse_sigma: Option<CalibrationValue<f64>>,
    pub id: Option<i64>,
    pub index: Option<CalibrationValue<i64>>,
    pub x_position: Option<CalibrationValue<i64>>,
    pub y_position: Option<CalibrationValue<i64>>,
    pub xy_drive_line: Option<CalibrationValue<i64>>,
    pub z_drive_line: Option<CalibrationValue<i64>>,
    /// "q{id}", of the id
    #[serde(default)]
    pub name: Option<String>,
}

/// A readout resonator's calibration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResonatorCalibration {
    pub acq_delay: Option<CalibrationValue<f64>>,
    pub acq_integration_time: Option<CalibrationValue<f64>>,
    pub frequency: Option<CalibrationValue<f64>>,
    pub pulse_amplitude: Option<CalibrationValue<f64>>,
    pub pulse_delay: Option<CalibrationValue<f64>>,
    pub pulse_duration: Option<CalibrationValue<f64>>,
    pub pulse_type: Option<CalibrationValue<String>>,
    pub id: Option<i64>,
    pub index: Option<CalibrationValue<i64>>,
    pub x_position: Option<CalibrationValue<i64>>,
    pub y_position: Option<CalibrationValue<i64>>,
    pub readout_line: Option<CalibrationValue<i64>>,
    #[serde(default)]
    pub name: Option<String>,
}

/// A coupler's calibration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CouplerCalibration {
    pub frequency: Option<CalibrationValue<f64>>,
    pub frequency_detuning: Option<CalibrationValue<f64>>,
    pub anharmonicity: Option<CalibrationValue<f64>>,
    pub coupling_strength_02: Option<CalibrationValue<f64>>,
    pub coupling_strength_12: Option<CalibrationValue<f64>>,
    pub cz_pulse_amplitude: Option<CalibrationValue<f64>>,
    pub cz_pulse_dc_bias: Option<CalibrationValue<f64>>,
    pub cz_pulse_phase_offset: Option<CalibrationValue<f64>>,
    pub cz_pulse_duration_before: Option<CalibrationValue<f64>>,
    pub cz_pulse_duration_rise: Option<CalibrationValue<f64>>,
    pub cz_pulse_duration_constant: Option<CalibrationValue<f64>>,
    pub control_rz_lambda: Option<CalibrationValue<Scalar>>,
    pub target_rz_lambda: Option<CalibrationValue<Scalar>>,
    pub pulse_type: Option<CalibrationValue<String>>,
    pub id: Option<i64>,
    /// its qubits' names joined by an underscore
    pub full_name: Option<String>,
    pub control_qubit: Option<String>,
    pub target_qubit: Option<String>,
    /// "u{id}", of the id
    #[serde(default)]
    pub short_name: Option<String>,
}

/// A frame a pulse-level job may play on, at its calibrated frequency
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PulseFrame {
    pub name: String,
    pub kind: FrameKind,
    /// the physical qubits it acts on, as a job numbers them
    pub qubits: Vec<i64>,
    /// in hertz
    pub frequency: f64,
}

/// A gate's calibrated pulses as an OpenPulse defcal
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GateDefcal {
    pub gate: String,
    pub qubits: Vec<i64>,
    pub program: String,
}

/// The calibration data of a device
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceCalibration {
    pub name: String,
    pub version: String,
    pub qubits: Vec<QubitCalibration>,
    pub resonators: Option<Vec<ResonatorCalibration>>,
    pub couplers: Option<Vec<CouplerCalibration>>,
    pub discriminators: Option<Map<String, Value>>,
    /// those of a device that takes pulse-level jobs
    pub frames: Option<Vec<PulseFrame>>,
    pub defcals: Option<Vec<GateDefcal>>,
    pub last_calibrated: String,
}

impl DeviceCalibration {
    /// The calibration of the backend config's seed, calibrated now
    pub fn from_config(config: &BackendConfig) -> Result<Self, ConfigError> {
        let seed = config.calibration_config.as_ref().ok_or_else(|| {
            ConfigError::Refused("calibration_config is None on backend config".to_owned())
        })?;
        let qubits = records(seed, "qubit", &seed.qubit, "QubitCalibration", read_qubit)?;
        let resonators = records(
            seed,
            "readout_resonator",
            &seed.readout_resonator,
            "ResonatorCalibration",
            read_resonator,
        )?;
        let coupling = &config.device_config.coupling_dict;
        let couplers = records(
            seed,
            "coupler",
            &seed.coupler,
            "CouplerCalibration",
            |record| read_coupler(record, coupling),
        )?;
        let discriminators = discriminators_of(seed);
        Ok(Self {
            name: config.general_config.name.clone(),
            version: config.general_config.version.clone(),
            qubits,
            resonators: Some(resonators),
            couplers: Some(couplers),
            discriminators: Some(discriminators),
            frames: None,
            defcals: None,
            last_calibrated: utc_now_str(),
        })
    }

    /// The calibration config of a seed file, with each value's unit
    pub fn to_calibration_config(&self) -> Result<CalibrationConfig, ConfigError> {
        let qubits = to_tables(&self.qubits)?;
        let resonators = to_tables(self.resonators.as_deref().unwrap_or_default())?;
        let couplers = to_tables(self.couplers.as_deref().unwrap_or_default())?;
        let mut unit_tables = Map::new();
        unit_tables.insert("qubit".to_owned(), units_of(&qubits));
        unit_tables.insert("coupler".to_owned(), units_of(&couplers));
        unit_tables.insert("readout_resonator".to_owned(), units_of(&resonators));
        unit_tables.insert("discriminators".to_owned(), Value::Object(Map::new()));
        let mut config = Map::new();
        config.insert("units".to_owned(), unit_tables.into());
        config.insert("qubit".to_owned(), values_of(&qubits));
        config.insert("coupler".to_owned(), values_of(&couplers));
        config.insert("readout_resonator".to_owned(), values_of(&resonators));
        if let Some(discriminators) = &self.discriminators {
            config.insert("discriminators".to_owned(), discriminators.clone().into());
        }
        Ok(CalibrationConfig::from_value(&config.into())?)
    }

    /// Reads a calibration from its JSON, naming its parts of their ids
    pub fn from_json(text: &str) -> serde_json::Result<Self> {
        let mut calibration: Self = serde_json::from_str(text)?;
        for qubit in &mut calibration.qubits {
            qubit.name = qubit.id.map(|id| format!("q{id}"));
        }
        for resonator in calibration.resonators.iter_mut().flatten() {
            resonator.name = resonator.id.map(|id| format!("q{id}"));
        }
        for coupler in calibration.couplers.iter_mut().flatten() {
            coupler.short_name = coupler.id.map(|id| format!("u{id}"));
        }
        Ok(calibration)
    }
}

/// Writes the calibration to the seed file, which the backend config is read with
pub fn save_calibration_seed(
    calibration: &DeviceCalibration,
    file: &Path,
) -> Result<(), ConfigError> {
    let config = calibration.to_calibration_config()?;
    let mut seed = Map::new();
    seed.insert(
        "calibration_config".to_owned(),
        serde_json::to_value(config).map_err(|error| ConfigError::parse(file, error))?,
    );
    std::fs::write(file, pytoml::dumps(&seed)).map_err(|error| ConfigError::io(file, error))
}

/// Each record as a table of its fields
// generic over `T`: a qubit's, resonator's or coupler's calibration
fn to_tables<T: Serialize>(items: &[T]) -> Result<Vec<Map<String, Value>>, ConfigError> {
    let mut tables = Vec::with_capacity(items.len());
    for item in items {
        let table = serde_json::to_value(item)
            .and_then(serde_json::from_value)
            .map_err(|error| ConfigError::Refused(error.to_string()))?;
        tables.push(table);
    }
    Ok(tables)
}

/// Each field's unit, as the first of the records gives it
fn units_of(tables: &[Map<String, Value>]) -> Value {
    let mut units = Map::new();
    let skipped = ["id", "name", "short_name", "control_qubit", "target_qubit"];
    if let Some(first) = tables.first() {
        for (key, value) in first {
            if !value.is_null() && !skipped.contains(&key.as_str()) {
                let unit = value.get("unit").unwrap_or(value);
                units.insert(key.clone(), unit.clone());
            }
        }
    }
    Value::Object(units)
}

/// The records with each field's value without its unit
fn values_of(tables: &[Map<String, Value>]) -> Value {
    let mut records = Vec::with_capacity(tables.len());
    for table in tables {
        let mut record = Map::new();
        for (key, value) in table {
            if !value.is_null() {
                record.insert(key.clone(), value.get("value").unwrap_or(value).clone());
            }
        }
        records.push(Value::Object(record));
    }
    records.into()
}

/// The seed's discriminators: by their kind, then by qubit
fn discriminators_of(seed: &CalibrationConfig) -> Map<String, Value> {
    let mut discriminators = Map::new();
    for (name, qubits) in &seed.discriminators {
        let mut by_qubit = Map::new();
        for (qubit, values) in qubits {
            let mut table = Map::new();
            for (key, value) in values {
                table.insert(key.clone(), value.to_value());
            }
            by_qubit.insert(qubit.clone(), Value::Object(table));
        }
        discriminators.insert(name.clone(), Value::Object(by_qubit));
    }
    discriminators
}

type Seed = IndexMap<String, Scalar>;

/// One record of the seed, its values with their units, and what is invalid in it
// `'a`: it borrows the seed's record and the list its errors go to, for one reading of it
struct Record<'a> {
    values: &'a Seed,
    units: Option<&'a IndexMap<String, String>>,
    loc: Vec<Loc>,
    errors: &'a mut Vec<ErrorDetail>,
}

impl Record<'_> {
    fn unit(&self, name: &str) -> String {
        let unit = match self.units {
            Some(units) => units.get(name),
            None => None,
        };
        unit.cloned().unwrap_or_default()
    }

    fn fail(&mut self, name: &str, kind: &'static str, msg: String) {
        let input = self.values.get(name).map(Scalar::to_value);
        let mut loc = self.loc.clone();
        loc.push(name.into());
        self.errors.push(ErrorDetail {
            kind,
            loc,
            msg,
            input,
        });
    }

    /// The value coerced by `coerce`, noting what it refuses; none if missing or refused
    // `T` is whatever it is coerced to, and `FnOnce` a coercion that is called once
    fn coerced<T>(&mut self, name: &str, coerce: impl FnOnce(&Value) -> Coerced<T>) -> Option<T> {
        match coerce(&self.values.get(name)?.to_value()) {
            Ok(value) => Some(value),
            Err((kind, msg)) => {
                self.fail(name, kind, msg);
                None
            }
        }
    }

    fn value<T>(
        &mut self,
        name: &str,
        coerce: impl FnOnce(&Value) -> Coerced<T>,
    ) -> Option<CalibrationValue<T>> {
        let value = self.coerced(name, coerce)?;
        Some(CalibrationValue {
            value,
            unit: self.unit(name),
            date: None,
        })
    }

    fn float(&mut self, name: &str) -> Option<CalibrationValue<f64>> {
        self.value(name, to_float)
    }

    fn int(&mut self, name: &str) -> Option<CalibrationValue<i64>> {
        self.value(name, to_int)
    }

    fn text(&mut self, name: &str) -> Option<CalibrationValue<String>> {
        self.value(name, to_str)
    }

    fn scalar(&mut self, name: &str) -> Option<CalibrationValue<Scalar>> {
        let value = self.values.get(name)?.clone();
        Some(CalibrationValue {
            value,
            unit: self.unit(name),
            date: None,
        })
    }

    /// The id, a number or a name like "q1"; a number's fraction is cut where `truncated`,
    /// and else refused
    fn id(&mut self, prefix: char, truncated: bool) -> Option<i64> {
        let id = match self.values.get("id") {
            Some(Scalar::Str(name)) => parse_int(name.trim_start_matches(prefix))
                .ok_or_else(|| format!("invalid literal for int() with base 10: '{name}'")),
            Some(Scalar::Int(number)) => Ok(*number),
            Some(Scalar::Float(number)) if truncated || number.fract() == 0.0 => Ok(*number as i64),
            Some(Scalar::Float(_)) => {
                self.fail(
                    "id",
                    "int_from_float",
                    "Input should be a valid integer, got a number with a fractional part"
                        .to_owned(),
                );
                return None;
            }
            None => {
                self.fail("id", "missing", "Field required".to_owned());
                return None;
            }
        };
        match id {
            Ok(id) => Some(id),
            Err(message) => {
                self.fail("id", "value_error", format!("Value error, {message}"));
                None
            }
        }
    }
}

/// Reads each record of a kind, refusing the first that is invalid
// `read` is the reader of that kind, giving a `T`
fn records<T>(
    seed: &CalibrationConfig,
    kind: &str,
    values: &[Seed],
    title: &str,
    read: impl Fn(&mut Record) -> T,
) -> Result<Vec<T>, ValidationError> {
    let units = seed.units.get(kind);
    let mut result = Vec::with_capacity(values.len());
    for (index, values) in values.iter().enumerate() {
        let mut errors = Vec::new();
        let item = read(&mut Record {
            values,
            units,
            loc: vec![index.into()],
            errors: &mut errors,
        });
        if !errors.is_empty() {
            return Err(ValidationError {
                title: title.to_owned(),
                errors,
            });
        }
        result.push(item);
    }
    Ok(result)
}

fn read_qubit(record: &mut Record) -> QubitCalibration {
    let id = record.id('q', true);
    let pulse_sigma = if record.values.contains_key("pulse_sigma") {
        record.float("pulse_sigma")
    } else {
        Some(CalibrationValue {
            value: 0.0,
            unit: String::new(),
            date: None,
        })
    };
    QubitCalibration {
        t1_decoherence: record.float("t1_decoherence"),
        t2_decoherence: record.float("t2_decoherence"),
        frequency: record.float("frequency"),
        anharmonicity: record.float("anharmonicity"),
        readout_assignment_error: record.float("readout_assignment_error"),
        pi_pulse_amplitude: record.float("pi_pulse_amplitude"),
        pi_pulse_duration: record.float("pi_pulse_duration"),
        pi_pulse_motzoi: record.float("pi_pulse_motzoi"),
        pulse_type: record.text("pulse_type"),
        pulse_sigma,
        id,
        index: record.int("index"),
        x_position: record.int("x_position"),
        y_position: record.int("y_position"),
        xy_drive_line: record.int("xy_drive_line"),
        z_drive_line: record.int("z_drive_line"),
        name: id.map(|id| format!("q{id}")),
    }
}

fn read_resonator(record: &mut Record) -> ResonatorCalibration {
    let id = record.id('q', true);
    ResonatorCalibration {
        acq_delay: record.float("acq_delay"),
        acq_integration_time: record.float("acq_integration_time"),
        frequency: record.float("frequency"),
        pulse_amplitude: record.float("pulse_amplitude"),
        pulse_delay: record.float("pulse_delay"),
        pulse_duration: record.float("pulse_duration"),
        pulse_type: record.text("pulse_type"),
        id,
        index: record.int("index"),
        x_position: record.int("x_position"),
        y_position: record.int("y_position"),
        readout_line: record.int("readout_line"),
        name: id.map(|id| format!("q{id}")),
    }
}

/// The coupler's full name, as the seed gives it, or else of its qubits in the device
/// config's coupling_dict
fn full_name_of(
    record: &mut Record,
    id: Option<i64>,
    coupling_dict: &IndexMap<String, (String, String)>,
) -> Option<String> {
    let full_name = record.coerced("full_name", to_str);
    if record.values.contains_key("full_name") {
        return full_name;
    }
    let short_name = format!("u{}", id?);
    let Some((first, second)) = coupling_dict.get(&short_name) else {
        record.fail(
            "full_name",
            "value_error",
            format!(
                "Value error, coupler {short_name} is in neither the seed's names nor the \
                 device config's coupling_dict"
            ),
        );
        return None;
    };
    Some(format!("{first}_{second}"))
}

fn read_coupler(
    record: &mut Record,
    coupling_dict: &IndexMap<String, (String, String)>,
) -> CouplerCalibration {
    let id = record.id('u', false);
    let full_name = full_name_of(record, id, coupling_dict);
    let mut control_qubit = record.coerced("control_qubit", to_str);
    let mut target_qubit = record.coerced("target_qubit", to_str);
    // a coupler that does not say its control and target takes its name's order
    if let Some(name) = &full_name
        && control_qubit.is_none()
    {
        match name.split('_').collect::<Vec<_>>()[..] {
            [control, target] => {
                control_qubit = Some(control.to_owned());
                target_qubit = Some(target.to_owned());
            }
            _ => record.fail(
                "full_name",
                "value_error",
                format!("Value error, {name} does not name two qubits"),
            ),
        }
    }
    CouplerCalibration {
        frequency: record.float("frequency"),
        frequency_detuning: record.float("frequency_detuning"),
        anharmonicity: record.float("anharmonicity"),
        coupling_strength_02: record.float("coupling_strength_02"),
        coupling_strength_12: record.float("coupling_strength_12"),
        cz_pulse_amplitude: record.float("cz_pulse_amplitude"),
        cz_pulse_dc_bias: record.float("cz_pulse_dc_bias"),
        cz_pulse_phase_offset: record.float("cz_pulse_phase_offset"),
        cz_pulse_duration_before: record.float("cz_pulse_duration_before"),
        cz_pulse_duration_rise: record.float("cz_pulse_duration_rise"),
        cz_pulse_duration_constant: record.float("cz_pulse_duration_constant"),
        control_rz_lambda: record.scalar("control_rz_lambda"),
        target_rz_lambda: record.scalar("target_rz_lambda"),
        pulse_type: record.text("pulse_type"),
        id,
        full_name,
        control_qubit,
        target_qubit,
        short_name: id.map(|id| format!("u{id}")),
    }
}
