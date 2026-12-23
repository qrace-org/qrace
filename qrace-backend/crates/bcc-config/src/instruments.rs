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

//! The instruments of a device, which instruments.yml lists: its clusters, by name and
//! address, and its SPI rack

use std::path::Path;

use indexmap::IndexMap;
use serde_json::{Map, Value};

use crate::lax::Fields;
use crate::{ConfigError, ValidationError};

const TOP_LEVEL_TYPES: [&str; 5] = [
    "Cluster",
    "LocalOscillator",
    "IQMixer",
    "OpticalModulator",
    "SPI-Rack",
];
const MODULE_TYPES: [&str; 5] = ["QCM", "QRM", "QCM_RF", "QRM_RF", "QTM"];

/// The configuration of a module in a cluster
#[derive(Debug, Clone, PartialEq)]
pub struct ModuleConfig {
    pub instrument_type: String,
    /// the module's other fields
    pub extra: Map<String, Value>,
}

/// A top-level instrument
#[derive(Debug, Clone, PartialEq)]
pub struct InstrumentConfig {
    pub instrument_type: String,
    pub reference: Option<String>,
    pub modules: Option<IndexMap<String, ModuleConfig>>,
    /// of a Cluster
    pub ip_address: Option<String>,
    pub is_dummy: Option<bool>,
    /// of an SPI rack
    pub port: Option<String>,
    /// seconds to wait between the experiments of a job
    pub experiment_delay: f64,
    pub extra: Map<String, Value>,
}

/// The device's instruments by name, in the file's order
#[derive(Debug, Clone, PartialEq)]
pub struct Instruments(pub IndexMap<String, InstrumentConfig>);

impl Instruments {
    /// Loads the instruments from a YAML file
    pub fn from_yaml(file: &Path) -> Result<Self, ConfigError> {
        let text = std::fs::read_to_string(file).map_err(|error| ConfigError::io(file, error))?;
        let document: serde_yaml_ng::Value =
            serde_yaml_ng::from_str(&text).map_err(|error| ConfigError::parse(file, error))?;
        Self::from_value(&to_json(document))
    }

    fn from_value(document: &Value) -> Result<Self, ConfigError> {
        let mut errors = Vec::new();
        let mut instruments = IndexMap::new();
        let Some(document) = document.as_object() else {
            return Err(ValidationError::value("Instruments", "the file is not a mapping").into());
        };
        for (name, value) in document {
            let mut fields = Fields::at(value, vec![name.as_str().into()], &mut errors);
            let instrument_type = fields.required_str("instrument_type");
            if let Some(kind) = &instrument_type
                && !TOP_LEVEL_TYPES.contains(&kind.as_str())
            {
                fields.value_error(
                    "instrument_type",
                    format!(
                        "Invalid top-level instrument_type '{kind}'. Allowed types: {}",
                        set_repr(&TOP_LEVEL_TYPES)
                    ),
                );
            }
            let reference = fields.optional_str("ref");
            let modules = fields.optional_table("modules", |fields, _| {
                let instrument_type = fields.required_str("instrument_type");
                if let Some(kind) = &instrument_type
                    && !MODULE_TYPES.contains(&kind.as_str())
                {
                    fields.value_error(
                        "instrument_type",
                        format!(
                            "Invalid module instrument_type '{kind}'. Allowed types: {}",
                            set_repr(&MODULE_TYPES)
                        ),
                    );
                }
                ModuleConfig {
                    instrument_type: instrument_type.unwrap_or_default(),
                    extra: fields.others(&["instrument_type"]),
                }
            });
            let instrument = InstrumentConfig {
                instrument_type: instrument_type.unwrap_or_default(),
                reference,
                modules,
                ip_address: fields.optional_str("ip_address"),
                is_dummy: fields.optional_bool("is_dummy"),
                port: fields.optional_str("port"),
                experiment_delay: fields.float_or("experiment_delay", 0.0),
                extra: fields.others(&[
                    "instrument_type",
                    "ref",
                    "modules",
                    "ip_address",
                    "is_dummy",
                    "port",
                    "experiment_delay",
                ]),
            };
            instruments.insert(name.clone(), instrument);
        }
        let title = "Instruments";
        if !errors.is_empty() {
            return Err(ValidationError {
                title: title.to_owned(),
                errors,
            }
            .into());
        }
        for (name, instrument) in &instruments {
            let is_missing = |value: &Option<String>| value.as_deref().unwrap_or("").is_empty();
            let problem = match instrument.instrument_type.as_str() {
                "Cluster" if !is_cluster_name(name) => Some(format!(
                    "Cluster name '{name}' does not match expected pattern 'cluster<number>'."
                )),
                "Cluster" if is_missing(&instrument.ip_address) => {
                    Some(format!("Cluster '{name}' must specify an ip_address."))
                }
                "SPI-Rack" if is_missing(&instrument.port) => {
                    Some(format!("SPI-Rack '{name}' must specify a serial 'port'."))
                }
                _ => None,
            };
            if let Some(problem) = problem {
                return Err(ValidationError::value(title, problem).into());
            }
        }
        Ok(Self(instruments))
    }

    /// The config of the SPI rack, or none if the file lists none
    pub fn spi_rack(&self) -> Option<(&str, &InstrumentConfig)> {
        self.of_type("SPI-Rack")
    }

    /// Seconds to wait between consecutive experiments, the first cluster's
    pub fn experiment_delay(&self) -> f64 {
        self.of_type("Cluster")
            .map_or(0.0, |(_, cluster)| cluster.experiment_delay)
    }

    fn of_type(&self, kind: &str) -> Option<(&str, &InstrumentConfig)> {
        self.0
            .iter()
            .find(|(_, instrument)| instrument.instrument_type == kind)
            .map(|(name, instrument)| (name.as_str(), instrument))
    }
}

fn is_cluster_name(name: &str) -> bool {
    name.get(..7)
        .is_some_and(|start| start.eq_ignore_ascii_case("cluster"))
        && name.len() > 7
        && name[7..].bytes().all(|byte| byte.is_ascii_alphanumeric())
}

fn set_repr(items: &[&str]) -> String {
    let items: Vec<String> = items.iter().map(|item| format!("'{item}'")).collect();
    format!("{{{}}}", items.join(", "))
}

/// The YAML value as JSON's, a key that is not a string left as a key pydantic refuses
fn to_json(value: serde_yaml_ng::Value) -> Value {
    use serde_yaml_ng::Value as Yaml;
    match value {
        Yaml::Null => Value::Null,
        Yaml::Bool(flag) => flag.into(),
        Yaml::Number(number) => {
            if let Some(integer) = number.as_i64() {
                integer.into()
            } else {
                number.as_f64().map_or(Value::Null, Value::from)
            }
        }
        Yaml::String(text) => text.into(),
        Yaml::Sequence(items) => items.into_iter().map(to_json).collect(),
        Yaml::Mapping(mapping) => Value::Object(
            mapping
                .into_iter()
                .map(|(key, value)| {
                    let key = match key {
                        Yaml::String(key) => key,
                        other => format!(
                            "{NOT_A_STRING}{}",
                            serde_yaml_ng::to_string(&other).unwrap_or_default().trim()
                        ),
                    };
                    (key, to_json(value))
                })
                .collect(),
        ),
        Yaml::Tagged(tagged) => to_json(tagged.value),
    }
}

/// marks a key of a YAML mapping that was not a string
pub(crate) const NOT_A_STRING: char = '\u{0}';
