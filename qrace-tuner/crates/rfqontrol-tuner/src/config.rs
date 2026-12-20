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

/// What a session needs: which qubits, the configurations, and where the instruments are.
#[derive(Debug, Clone)]
pub struct SessionConfig {
    /// The qubits to tune, numbered from 0 in this order in the device file.
    pub qubits: Vec<String>,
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
    /// How long a cluster may take to answer, and to run a program.
    pub timeout: Duration,
    /// The nodes each named node runs after, in place of those it runs after in the graph.
    pub depends_on: BTreeMap<String, Vec<String>>,
}

/// How long a cluster may take to answer, and to run a program, when a session's JSON does not say.
const DEFAULT_TIMEOUT_MS: u64 = 60_000;

/// A session's configuration as JSON, for a caller in another language.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SessionConfigJson {
    qubits: Vec<String>,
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
    /// `results.json`, `output`, a folder, `timeout_ms`, 60,000 if left out, and `depends_on`, the nodes each
    /// named node runs after.
    pub fn from_json(text: &str) -> Result<Self, Error> {
        let json: SessionConfigJson = serde_json::from_str(text)
            .map_err(|error| Error::invalid_input(format!("the session: {error}")))?;
        let start = match json.start {
            Some(start) => Some(DeviceState::from_json(&start.to_string())?),
            None => None,
        };
        Ok(Self {
            qubits: json.qubits,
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
