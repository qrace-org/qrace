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

//! What the caller supplies: tergite-tuner's device and node configurations, and the session.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use rfqontrol::qblox::HardwareConfig;
use serde::Deserialize;
use serde_json::Value;

use crate::Error;
use crate::state::{DeviceState, Record, merge};

/// The section of a configuration whose values every element of its kind takes, under its own.
const ALL: &str = "all";

/// tergite-tuner's `device_config.toml`: what is known of each resonator, qubit and coupler before tuning.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DeviceConfig {
    pub name: String,
    /// By qubit, each with the values of `[device.resonator.all]` under its own.
    pub resonators: BTreeMap<String, Record>,
    pub qubits: BTreeMap<String, Record>,
    pub couplers: BTreeMap<String, Record>,
}

/// tergite-tuner's `node_config.toml`: values laid over the device state while a node runs, by node, then
/// by element or `all`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NodeConfig {
    pub nodes: BTreeMap<String, BTreeMap<String, Record>>,
}

/// tergite-tuner's `spi_config.toml`: where each coupler's current comes from, by coupler, and the rack's
/// port.
#[derive(Debug, Clone, PartialEq)]
pub struct SpiConfig {
    /// The rack's serial port, or `socket://HOST:PORT` for an emulated one.
    pub port: String,
    pub dacs: BTreeMap<String, SpiDac>,
}

/// The DAC of an S4g that biases a coupler, and how its current may change.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpiDac {
    /// The module's address on the rack, tergite-tuner's `spi_module_number`.
    pub module: u8,
    /// The DAC's number in the module, 0 to 3, from tergite-tuner's `dac_name`, `dac0` to `dac3`.
    pub dac: u8,
    /// How fast the current ramps, in amperes a second: tergite-tuner's 40 µA/s unless `ramp_rate` says.
    pub ramp_rate: f64,
    /// The most a ramp's step changes it, in amperes: tergite-tuner's 1 µA unless `ramp_max_step` says.
    pub ramp_max_step: f64,
    /// The most current, either way, a node may set, in amperes: tergite-tuner's 3.1 mA unless
    /// `max_current` says.
    pub max_current: f64,
}

/// tergite-tuner's ramp and limit of a coupler's current.
const RAMP_RATE: f64 = 40e-6;
const RAMP_MAX_STEP: f64 = 1e-6;
const MAX_CURRENT: f64 = 3.1e-3;
/// The DACs of an S4g, and the most current its widest span gives.
const DAC_NAMES: [&str; 4] = ["dac0", "dac1", "dac2", "dac3"];
const S4G_MAX_CURRENT: f64 = 50e-3;
/// The addresses of a rack's modules.
const MODULE_ADDRESSES: std::ops::RangeInclusive<u8> = 1..=15;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpiDacFile {
    spi_module_number: u8,
    dac_name: String,
    #[serde(default, rename = "edge_group")]
    _edge_group: Option<Value>,
    ramp_rate: Option<f64>,
    ramp_max_step: Option<f64>,
    max_current: Option<f64>,
}

impl SpiConfig {
    /// The configuration from tergite-tuner's `spi_config.toml`, a section for each coupler, and the rack's
    /// `port`. A field it does not know is refused, where tergite-tuner ignores it, so that a misspelt one is
    /// not.
    pub fn from_toml(text: &str, port: &str) -> Result<Self, Error> {
        let sections: BTreeMap<String, SpiDacFile> = toml::from_str(text).map_err(|error| {
            Error::invalid_input(format!("the SPI configuration is not valid: {error}"))
        })?;
        let dacs = (sections.into_iter())
            .map(|(coupler, section)| {
                let invalid = |what: String| {
                    Error::invalid_input(format!("the SPI configuration of {coupler}: {what}"))
                };
                if !MODULE_ADDRESSES.contains(&section.spi_module_number) {
                    return Err(invalid(format!(
                        "spi_module_number is {}, not an address from 1 to 15",
                        section.spi_module_number
                    )));
                }
                let dac = (DAC_NAMES.iter())
                    .position(|name| *name == section.dac_name)
                    .map(|dac| dac as u8)
                    .ok_or_else(|| {
                        invalid(format!(
                            "dac_name is {:?}, not dac0, dac1, dac2 or dac3",
                            section.dac_name
                        ))
                    })?;
                let get_positive = |value: Option<f64>, name: &str, default: f64| {
                    let value = value.unwrap_or(default);
                    if value.is_finite() && value > 0.0 {
                        Ok(value)
                    } else {
                        Err(invalid(format!("{name} is {value}: give a number above 0")))
                    }
                };
                let dac = SpiDac {
                    module: section.spi_module_number,
                    dac,
                    ramp_rate: get_positive(section.ramp_rate, "ramp_rate", RAMP_RATE)?,
                    ramp_max_step: get_positive(
                        section.ramp_max_step,
                        "ramp_max_step",
                        RAMP_MAX_STEP,
                    )?,
                    max_current: get_positive(section.max_current, "max_current", MAX_CURRENT)?,
                };
                if dac.max_current > S4G_MAX_CURRENT {
                    return Err(invalid(format!(
                        "max_current is {} A: give at most an S4g's {S4G_MAX_CURRENT} A",
                        dac.max_current
                    )));
                }
                if dac.ramp_max_step > dac.max_current {
                    return Err(invalid(format!(
                        "ramp_max_step is {} A, more than max_current, {} A: give at most it",
                        dac.ramp_max_step, dac.max_current
                    )));
                }
                Ok((coupler, dac))
            })
            .collect::<Result<BTreeMap<_, _>, Error>>()?;
        Ok(Self {
            port: port.to_string(),
            dacs,
        })
    }
}

/// What a session needs: which qubits, the configurations, and where the instruments are.
#[derive(Debug, Clone)]
pub struct SessionConfig {
    /// The qubits to tune, numbered from 0 in this order in the device file.
    pub qubits: Vec<String>,
    /// The couplers to tune, each of two of the qubits, as the device configuration names them.
    pub couplers: Vec<String>,
    /// Where the couplers' currents come from; needed only with couplers.
    pub spi: Option<SpiConfig>,
    pub device: DeviceConfig,
    pub nodes: NodeConfig,
    /// qblox-scheduler's hardware configuration, as rfqontrol reads it.
    pub hardware: HardwareConfig,
    /// The address of each cluster of the hardware configuration, by its name.
    pub clusters: BTreeMap<String, String>,
    /// An earlier run's results, laid over the device configuration.
    pub start: Option<DeviceState>,
    /// The run's folder; nothing is written if there is none.
    pub output: Option<PathBuf>,
    /// How long a cluster may take to answer, and to run a program beyond how long the program plays.
    pub timeout: Duration,
    /// The nodes each named node runs after, in place of those it runs after in the graph.
    pub depends_on: BTreeMap<String, Vec<String>>,
}

/// How long a cluster may take to answer, and to run a program beyond how long it plays, when a session's
/// JSON does not say.
const DEFAULT_TIMEOUT_MS: u64 = 60_000;

/// A session's configuration as JSON, for a caller in another language.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SessionConfigJson {
    qubits: Vec<String>,
    #[serde(default)]
    couplers: Vec<String>,
    #[serde(default)]
    spi_config: Option<String>,
    #[serde(default)]
    spi_port: Option<String>,
    device_config: String,
    #[serde(default)]
    node_config: String,
    hardware_config: Value,
    clusters: BTreeMap<String, String>,
    #[serde(default)]
    start: Option<Value>,
    #[serde(default)]
    output: Option<PathBuf>,
    #[serde(default)]
    timeout_ms: Option<u64>,
    #[serde(default)]
    depends_on: BTreeMap<String, Vec<String>>,
}

impl SessionConfig {
    /// A session from JSON: `qubits`, `device_config` and `node_config` as the text of tergite-tuner's TOML
    /// files, `hardware_config` as qblox-scheduler's, `clusters` by name, and optionally `start`, an earlier
    /// `results.json`, `output`, a folder, `timeout_ms`, 60,000 if left out, `depends_on`, the nodes each
    /// named node runs after, and `couplers`, with `spi_config`, the text of tergite-tuner's
    /// `spi_config.toml`, and `spi_port`, the rack's.
    pub fn from_json(text: &str) -> Result<Self, Error> {
        let json: SessionConfigJson = serde_json::from_str(text)
            .map_err(|error| Error::invalid_input(format!("the session: {error}")))?;
        let start = match json.start {
            Some(start @ Value::Object(_)) => Some(DeviceState::from_json(&start.to_string())?),
            Some(Value::Null) | None => None,
            Some(other) => {
                return Err(Error::invalid_input(format!(
                    "the session's start is {other}, not the object of a results.json"
                )));
            }
        };
        if json
            .output
            .as_ref()
            .is_some_and(|folder| folder.as_os_str().is_empty())
        {
            return Err(Error::invalid_input(
                "the session's output is empty: give a folder, or leave it out",
            ));
        }
        let spi = match (json.spi_config, json.spi_port) {
            (Some(text), Some(port)) => Some(SpiConfig::from_toml(&text, &port)?),
            (None, None) => None,
            _ => {
                return Err(Error::invalid_input(
                    "the session gives one of spi_config and spi_port: give both, or neither",
                ));
            }
        };
        Ok(Self {
            qubits: json.qubits,
            couplers: json.couplers,
            spi,
            device: DeviceConfig::from_toml(&json.device_config)?,
            nodes: NodeConfig::from_toml(&json.node_config)?,
            hardware: HardwareConfig::from_json(&json.hardware_config.to_string())?,
            clusters: json.clusters,
            start,
            output: json.output,
            timeout: Duration::from_millis(json.timeout_ms.unwrap_or(DEFAULT_TIMEOUT_MS)),
            depends_on: json.depends_on,
        })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceConfigFile {
    device: DeviceSection,
    #[serde(default, rename = "layout")]
    _layout: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceSection {
    #[serde(default)]
    name: String,
    #[serde(default, rename = "owner")]
    _owner: Value,
    #[serde(default)]
    resonator: BTreeMap<String, Record>,
    #[serde(default)]
    qubit: BTreeMap<String, Record>,
    #[serde(default)]
    coupler: BTreeMap<String, Record>,
}

impl DeviceConfig {
    pub fn from_toml(text: &str) -> Result<Self, Error> {
        let file: DeviceConfigFile = toml::from_str(text).map_err(|error| {
            Error::invalid_input(format!("the device configuration is not valid: {error}"))
        })?;
        let DeviceSection {
            name,
            resonator,
            qubit,
            coupler,
            ..
        } = file.device;
        Ok(Self {
            name,
            resonators: get_elements(resonator),
            qubits: get_elements(qubit),
            couplers: get_elements(coupler),
        })
    }
}

impl NodeConfig {
    pub fn from_toml(text: &str) -> Result<Self, Error> {
        let nodes = toml::from_str(text).map_err(|error| {
            Error::invalid_input(format!("the node configuration is not valid: {error}"))
        })?;
        Ok(Self { nodes })
    }

    /// What `node` lays over `element`: its `all` section, and the element's own over that.
    pub fn get_overrides(&self, node: &str, element: &str) -> Record {
        let mut overrides = Record::new();
        if let Some(sections) = self.nodes.get(node) {
            for section in [ALL, element] {
                if let Some(record) = sections.get(section) {
                    merge(&mut overrides, record);
                }
            }
        }
        overrides
    }
}

/// Each element's section with the `all` section under it; `all` itself is dropped.
fn get_elements(mut sections: BTreeMap<String, Record>) -> BTreeMap<String, Record> {
    let all = sections.remove(ALL).unwrap_or_default();
    sections
        .into_iter()
        .map(|(element, record)| {
            let mut merged = all.clone();
            merge(&mut merged, &record);
            (element, merged)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::ErrorKind;

    #[test]
    fn a_device_configuration_gives_each_element_its_all_section_under_its_own() {
        let text = r#"
            [device]
            name = "chip"
            owner = "lab"
            [device.resonator.all]
            attenuation = 10
            [device.resonator]
            q0 = { VNA_frequency = 6.5e9 }
            q1 = { VNA_frequency = 6.8e9, attenuation = 12 }
            [device.qubit.all]
            measure.pulse_amp = 0.1
            measure.acq_delay = 2.2e-7
            [device.qubit.q0]
            measure.pulse_amp = 0.2
            [layout.qubit.q0]
            position = { column = 0, row = 0 }
        "#;

        let config = DeviceConfig::from_toml(text).unwrap();

        assert_eq!(config.name, "chip");
        assert_eq!(config.resonators["q0"]["attenuation"], json!(10));
        assert_eq!(config.resonators["q1"]["attenuation"], json!(12));
        assert!(!config.resonators.contains_key(ALL));
        let measure = json!({"pulse_amp": 0.2, "acq_delay": 2.2e-7});
        assert_eq!(config.qubits["q0"]["measure"], measure);
    }

    #[test]
    fn a_device_configuration_with_an_unknown_section_is_refused() {
        let error = DeviceConfig::from_toml("[device]\n[device.resonators]\nq0 = {}").unwrap_err();

        assert_eq!(error.kind, crate::ErrorKind::InvalidInput);
    }

    #[test]
    fn an_elements_own_node_section_is_over_the_all_section() {
        let text = r#"
            [resonator_spectroscopy.all]
            reset.duration = 6e-5
            frequency_span = 4e6
            [resonator_spectroscopy.q1]
            frequency_span = 2e6
        "#;

        let config = NodeConfig::from_toml(text).unwrap();

        let q1 = config.get_overrides("resonator_spectroscopy", "q1");
        assert_eq!(
            Value::Object(q1),
            json!({"reset": {"duration": 6e-5}, "frequency_span": 2e6})
        );
        let q0 = config.get_overrides("resonator_spectroscopy", "q0");
        assert_eq!(q0["frequency_span"], json!(4e6));
        assert!(config.get_overrides("punchout", "q0").is_empty());
    }

    fn get_session_json() -> serde_json::Value {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/chips/two_transmons/");
        let read = |file: &str| std::fs::read_to_string(format!("{folder}{file}")).unwrap();
        json!({
            "qubits": ["q06"],
            "device_config": read("device_config.toml"),
            "hardware_config": serde_json::from_str::<Value>(&read("hardware.json")).unwrap(),
            "clusters": {"cluster0": "127.0.0.1:5025"},
        })
    }

    #[test]
    fn a_session_from_json_reads_each_file_as_its_text_and_takes_defaults() {
        let mut json = get_session_json();
        let config = SessionConfig::from_json(&json.to_string()).unwrap();
        assert_eq!(config.qubits, ["q06"]);
        assert!(config.device.qubits.contains_key("q06"));
        assert!(config.nodes.nodes.is_empty());
        assert_eq!(config.timeout, Duration::from_millis(DEFAULT_TIMEOUT_MS));
        assert!(config.start.is_none() && config.output.is_none());
        assert!(config.depends_on.is_empty());

        json["start"] = json!({"transmons": {"q06": {"rxy": {"amp180": 0.5}}}, "cs": {}});
        json["output"] = json!("run");
        json["timeout_ms"] = json!(5);
        json["depends_on"] = json!({"t1": ["rabi_oscillations"]});
        let config = SessionConfig::from_json(&json.to_string()).unwrap();
        assert_eq!(config.depends_on["t1"], ["rabi_oscillations"]);
        let start = config.start.unwrap();
        assert_eq!(start.transmons["q06"]["rxy"]["amp180"], json!(0.5));
        assert_eq!(config.output, Some(PathBuf::from("run")));
        assert_eq!(config.timeout, Duration::from_millis(5));
    }

    #[test]
    fn a_session_s_start_is_an_object_and_its_output_a_folder() {
        let mut json = get_session_json();
        json["start"] = json!(null);
        assert!(
            SessionConfig::from_json(&json.to_string())
                .unwrap()
                .start
                .is_none()
        );
        for start in [json!([]), json!("{}"), json!(5)] {
            json["start"] = start;
            let error = SessionConfig::from_json(&json.to_string()).unwrap_err();
            assert_eq!(error.kind, ErrorKind::InvalidInput);
            assert!(error.message.contains("results.json"), "{error}");
        }
        json["start"] = json!(null);
        json["output"] = json!("");
        let error = SessionConfig::from_json(&json.to_string()).unwrap_err();
        assert!(error.message.contains("output is empty"), "{error}");
    }

    #[test]
    fn a_session_from_json_refuses_a_field_it_does_not_know_or_lacks_one_it_needs() {
        let mut json = get_session_json();
        json["timeout"] = json!(5);
        let error = SessionConfig::from_json(&json.to_string()).unwrap_err();
        assert!(error.message.contains("timeout"), "{error}");
        let mut json = get_session_json();
        json.as_object_mut().unwrap().remove("clusters");
        let error = SessionConfig::from_json(&json.to_string()).unwrap_err();
        assert_eq!(error.kind, crate::ErrorKind::InvalidInput);
        assert!(error.message.contains("clusters"), "{error}");
    }
}
