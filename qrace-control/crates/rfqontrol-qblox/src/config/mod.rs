// This code is part of rfqontrol.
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

//! The hardware configuration: which instruments there are, how they are wired to the device,
//! and how each port and clock is driven. It is qblox-scheduler's file, read unchanged.

mod connectivity;
mod description;
mod options;

use std::collections::BTreeMap;

use rfqontrol_error::{Error, ErrorKind, Result};
use serde::{Deserialize, Serialize};

pub use connectivity::{Channel, ChannelKind, Connectivity, get_channel};
pub use description::{
    ChannelDescription, ClusterDescription, InstrumentDescription, LocalOscillatorDescription,
    ModuleDescription, ModuleType, ReferenceSource,
};
pub use options::{
    DigitizationThresholds, HardwareOptions, InputGain, LoCalibration, MixerCorrections,
    ModulationFrequencies, SequencerOptions, SidebandCalibration,
};

const SUPPORTED_CONFIG_TYPE: &str = "QbloxHardwareCompilationConfig";

/// A `QbloxHardwareCompilationConfig`, as qblox-scheduler writes it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HardwareConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// The instruments, by name.
    pub hardware_description: BTreeMap<String, InstrumentDescription>,
    #[serde(default)]
    pub hardware_options: HardwareOptions,
    pub connectivity: Connectivity,
    /// Read so that a file that has it is not refused; rfqontrol has no such options.
    #[serde(default, skip_serializing)]
    compilation_passes: Option<serde_json::Value>,
}

impl HardwareConfig {
    pub fn from_json(text: &str) -> Result<Self> {
        let config = serde_json::from_str(text).map_err(|error| get_parse_error(&error))?;
        check_config_type(config)
    }

    /// YAML tags, which qblox-scheduler writes to name its Python classes, are ignored.
    pub fn from_yaml(text: &str) -> Result<Self> {
        let config = yaml_serde::from_str(text).map_err(|error| get_parse_error(&error))?;
        check_config_type(config)
    }

    /// Reads a configuration from the text of a JSON or a YAML file.
    pub fn from_json_or_yaml(text: &str) -> Result<Self> {
        if text.trim_start().starts_with('{') {
            Self::from_json(text)
        } else {
            Self::from_yaml(text)
        }
    }
}

fn check_config_type(config: HardwareConfig) -> Result<HardwareConfig> {
    match config.config_type.as_deref() {
        None => Ok(config),
        // qblox-scheduler also accepts the dotted path of the class.
        Some(config_type) if config_type.ends_with(SUPPORTED_CONFIG_TYPE) => Ok(config),
        Some(config_type) => Err(Error::new(
            ErrorKind::Unsupported,
            format!(
                "the hardware configuration is a '{config_type}'; only '{SUPPORTED_CONFIG_TYPE}' is supported"
            ),
        )),
    }
}

fn get_parse_error(error: &dyn std::fmt::Display) -> Error {
    Error::new(
        ErrorKind::InvalidInput,
        format!("the hardware configuration cannot be read: {error}"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const JSON: &str = r#"{
        "config_type": "QbloxHardwareCompilationConfig",
        "version": "0.2",
        "hardware_description": {
            "cluster0": {
                "instrument_type": "Cluster",
                "ref": "internal",
                "modules": {
                    "2": {"instrument_type": "QCM_RF", "rf_output_on": false},
                    "4": {"instrument_type": "QRM", "complex_output_0": {"mix_lo": false}}
                }
            }
        },
        "hardware_options": {
            "modulation_frequencies": {
                "q0:mw-q0.01": {"interm_freq": 50e6},
                "q0:res-q0.ro": {"lo_freq": 7.2e9, "interm_freq": null}
            },
            "latency_corrections": {"q0:mw-q0.01": 8e-9},
            "mixer_corrections": {"q0:mw-q0.01": {"dc_offset_i": -0.05, "amp_ratio": 0.99}},
            "input_gain": {"q0:res-q0.ro": {"gain_I": 2, "gain_Q": 3}},
            "output_att": {"q0:mw-q0.01": 4},
            "input_att": {"q0:res-q0.ro": 10}
        },
        "connectivity": {
            "graph": [
                ["cluster0.module2.complex_output_0", ["q0:mw", "q1:mw"]],
                ["cluster0.module4.complex_output_0", "q0:res"],
                ["cluster0.module4.complex_input_0", "q0:res"]
            ]
        }
    }"#;

    const YAML: &str = "
!QbloxHardwareCompilationConfig
config_type: QbloxHardwareCompilationConfig
version: '0.2'
hardware_description:
  cluster0:
    instrument_type: Cluster
    ref: internal
    modules:
      2: {instrument_type: QCM_RF, rf_output_on: false}
      4:
        instrument_type: QRM
        complex_output_0: {mix_lo: false}
hardware_options:
  modulation_frequencies:
    q0:mw-q0.01: {interm_freq: 50.0e+6}
    q0:res-q0.ro: {lo_freq: 7.2e+9, interm_freq: null}
  latency_corrections: {'q0:mw-q0.01': 8.0e-9}
  mixer_corrections:
    q0:mw-q0.01: {dc_offset_i: -0.05, amp_ratio: 0.99}
  input_gain:
    q0:res-q0.ro: {gain_I: 2, gain_Q: 3}
  output_att: {'q0:mw-q0.01': 4}
  input_att: {'q0:res-q0.ro': 10}
connectivity:
  graph:
    - [cluster0.module2.complex_output_0, ['q0:mw', 'q1:mw']]
    - [cluster0.module4.complex_output_0, 'q0:res']
    - [cluster0.module4.complex_input_0, 'q0:res']
";

    #[test]
    fn a_configuration_is_read_from_json() {
        let config = HardwareConfig::from_json(JSON).unwrap();

        let InstrumentDescription::Cluster(cluster) = &config.hardware_description["cluster0"]
        else {
            panic!("cluster0 should be a cluster");
        };
        assert_eq!(cluster.reference_source, ReferenceSource::Internal);
        assert_eq!(cluster.modules[&2].instrument_type, ModuleType::QcmRf);
        assert_eq!(cluster.modules[&2].rf_output_on, Some(false.into()));
        assert_eq!(cluster.modules[&4].instrument_type, ModuleType::Qrm);
        let channel = cluster.modules[&4].channels["complex_output_0"]
            .as_ref()
            .unwrap();
        assert!(!channel.mix_lo);
        let options = &config.hardware_options;
        assert_eq!(
            options.modulation_frequencies["q0:mw-q0.01"].interm_freq,
            Some(50e6)
        );
        assert_eq!(
            options.modulation_frequencies["q0:res-q0.ro"].lo_freq,
            Some(7.2e9)
        );
        assert_eq!(options.latency_corrections["q0:mw-q0.01"], 8e-9);
        assert_eq!(
            options.mixer_corrections["q0:mw-q0.01"].dc_offset_i,
            Some(-0.05)
        );
        assert_eq!(
            options.mixer_corrections["q0:mw-q0.01"].amp_ratio,
            Some(0.99)
        );
        assert_eq!(options.mixer_corrections["q0:mw-q0.01"].phase_error, None);
        assert_eq!(
            options.input_gain["q0:res-q0.ro"],
            InputGain::Complex {
                gain_i: 2,
                gain_q: 3
            }
        );
        assert_eq!(options.output_att["q0:mw-q0.01"], 4.0);
        assert_eq!(config.connectivity.graph.len(), 4);
        assert_eq!(
            config.connectivity.graph[1],
            (
                "cluster0.module2.complex_output_0".to_owned(),
                "q1:mw".to_owned()
            )
        );
    }

    #[test]
    fn the_same_configuration_in_yaml_reads_the_same() {
        assert_eq!(
            HardwareConfig::from_yaml(YAML).unwrap(),
            HardwareConfig::from_json(JSON).unwrap()
        );
    }

    #[test]
    fn a_field_that_does_not_exist_is_invalid_input() {
        let json = JSON.replace("\"version\"", "\"verzion\"");

        let error = HardwareConfig::from_json(&json).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput);
        assert!(error.message.contains("verzion"), "{}", error.message);
    }

    #[test]
    fn another_backends_configuration_is_unsupported() {
        let json = JSON.replace(
            "QbloxHardwareCompilationConfig",
            "ZIHardwareCompilationConfig",
        );

        assert_eq!(
            HardwareConfig::from_json(&json).unwrap_err().kind,
            ErrorKind::Unsupported
        );
    }

    #[test]
    fn a_configuration_survives_a_round_trip_through_json() {
        let config = HardwareConfig::from_json(JSON).unwrap();

        let json = serde_json::to_string(&config).unwrap();

        assert_eq!(HardwareConfig::from_json(&json).unwrap(), config);
    }
}
