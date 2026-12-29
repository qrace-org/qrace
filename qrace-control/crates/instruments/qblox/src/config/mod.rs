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

//! The hardware configuration: which instruments there are, how they are wired to the device,
//! and how each port and clock is driven. It is qblox-scheduler's file, read unchanged.

mod connectivity;
mod description;
mod options;

use std::collections::BTreeMap;

use qrace_control_error::{Error, ErrorKind, Result};
use serde::{Deserialize, Serialize};

pub use connectivity::{Channel, ChannelKind, Connectivity, get_channel};
pub use description::{
    ChannelDescription, ClusterDescription, InstrumentDescription, LocalOscillatorDescription,
    ModuleDescription, ModuleType, ReferenceSource, RfOutputMode,
};
pub use options::{
    CrosstalkValue, DigitizationThresholds, DistortionCorrection, DistortionFilter,
    HardwareDistortionCorrection, HardwareFilters, HardwareOptions, InputGain, LoCalibration,
    MixerCorrections, ModulationFrequencies, SequencerOptions, SidebandCalibration,
    SoftwareDistortionCorrection,
};

const SUPPORTED_CONFIG_TYPE: &str = "QbloxHardwareCompilationConfig";
/// The slots of a cluster.
const SLOTS: std::ops::RangeInclusive<u32> = 1..=20;
/// The highest frequency a sequencer's oscillator modulates at, either way, in Hz.
pub(crate) const MAX_NCO_FREQUENCY: f64 = 500e6;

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compiler_options: Option<CompilerOptions>,
    /// Read so that a file that has it is not refused; qrace-control has no such options.
    #[serde(default, skip_serializing)]
    compilation_passes: Option<serde_json::Value>,
}

/// What qblox-scheduler's compiler is told.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompilerOptions {
    /// Whether operations are moved to make room to switch an output on and off.
    #[serde(default)]
    pub retime_allowed: bool,
}

impl HardwareConfig {
    /// Reads a configuration from JSON, and checks it.
    pub fn from_json(text: &str) -> Result<Self> {
        let config: Self = serde_json::from_str(text).map_err(|error| get_parse_error(&error))?;
        config.check()?;
        Ok(config)
    }

    /// Reads a configuration from YAML, and checks it. YAML tags, which qblox-scheduler writes
    /// to name its Python classes, are ignored.
    pub fn from_yaml(text: &str) -> Result<Self> {
        let config: Self = yaml_serde::from_str(text).map_err(|error| get_parse_error(&error))?;
        config.check()?;
        Ok(config)
    }

    /// Checks what the configuration holds, whatever is compiled with it: that it is one
    /// qrace-control reads, that each module is in a slot of its cluster, and that each frequency,
    /// attenuation and latency is one its instrument takes.
    ///
    /// # Errors
    ///
    /// The configuration is of another type, or a value is out of its range.
    pub fn check(&self) -> Result<()> {
        check_config_type(self)?;
        check_slots(self)?;
        check_downconverter_frequencies(self)?;
        check_crosstalk(&self.hardware_options)?;
        check_modulation_frequencies(&self.hardware_options)?;
        check_attenuations(&self.hardware_options)?;
        check_latencies(&self.hardware_options)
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

fn check_config_type(config: &HardwareConfig) -> Result<()> {
    match config.config_type.as_deref() {
        None => Ok(()),
        // qblox-scheduler also accepts the dotted path of the class.
        Some(config_type) if config_type.ends_with(SUPPORTED_CONFIG_TYPE) => Ok(()),
        Some(config_type) => Err(Error::new(
            ErrorKind::Unsupported,
            format!(
                "the hardware configuration is a '{config_type}'; only '{SUPPORTED_CONFIG_TYPE}' is supported"
            ),
        )),
    }
}

/// Checks that each module of a cluster is in one of its slots.
fn check_slots(config: &HardwareConfig) -> Result<()> {
    for (name, instrument) in &config.hardware_description {
        if let InstrumentDescription::Cluster(cluster) = instrument
            && let Some(slot) = (cluster.modules.keys()).find(|slot| !SLOTS.contains(*slot))
        {
            return Err(get_range_error(format!(
                "cluster '{name}' has a module in slot {slot}; its slots are {} to {}",
                SLOTS.start(),
                SLOTS.end()
            )));
        }
    }
    Ok(())
}

/// Checks that each downconverter frequency is a number, 0 or more.
fn check_downconverter_frequencies(config: &HardwareConfig) -> Result<()> {
    for (name, instrument) in &config.hardware_description {
        let InstrumentDescription::Cluster(cluster) = instrument else {
            continue;
        };
        for (slot, module) in &cluster.modules {
            for (channel, description) in &module.channels {
                let Some(description) = description else {
                    continue;
                };
                if let Some(frequency) = description.downconverter_freq
                    && !(frequency.is_finite() && frequency >= 0.0)
                {
                    return Err(get_range_error(format!(
                        "the downconverter_freq of '{channel}' in slot {slot} of '{name}' \
                         is {frequency} Hz; it must be 0 or more"
                    )));
                }
            }
        }
    }
    Ok(())
}

/// Checks that each crosstalk is a number.
fn check_crosstalk(options: &HardwareOptions) -> Result<()> {
    for (key, row) in &options.crosstalk {
        for (other, value) in row {
            if !(value.0.re.is_finite() && value.0.im.is_finite()) {
                return Err(get_range_error(format!(
                    "the crosstalk of '{key}' to '{other}' is not a number"
                )));
            }
        }
    }
    Ok(())
}

/// Checks that each frequency is one an oscillator takes.
fn check_modulation_frequencies(options: &HardwareOptions) -> Result<()> {
    for (key, frequencies) in &options.modulation_frequencies {
        if let Some(frequency) = frequencies.interm_freq
            && !(frequency.is_finite() && frequency.abs() <= MAX_NCO_FREQUENCY)
        {
            return Err(get_range_error(format!(
                "the interm_freq of '{key}' is {frequency} Hz; a sequencer modulates at \
                 -{MAX_NCO_FREQUENCY} Hz to {MAX_NCO_FREQUENCY} Hz"
            )));
        }
        if let Some(frequency) = frequencies.lo_freq
            && !(frequency.is_finite() && frequency > 0.0)
        {
            return Err(get_range_error(format!(
                "the lo_freq of '{key}' is {frequency} Hz; it must be above 0"
            )));
        }
    }
    Ok(())
}

/// Checks that each attenuation is 0 dB or more.
fn check_attenuations(options: &HardwareOptions) -> Result<()> {
    for (what, values) in [
        ("output_att", &options.output_att),
        ("input_att", &options.input_att),
    ] {
        for (key, value) in values {
            if !(value.is_finite() && *value >= 0.0) {
                return Err(get_range_error(format!(
                    "the {what} of '{key}' is {value} dB; it must be 0 or more"
                )));
            }
        }
    }
    Ok(())
}

/// Checks that each latency correction is a number.
fn check_latencies(options: &HardwareOptions) -> Result<()> {
    for (key, value) in &options.latency_corrections {
        if !value.is_finite() {
            return Err(get_range_error(format!(
                "the latency correction of '{key}' is {value} s; it must be a number"
            )));
        }
    }
    Ok(())
}

fn get_range_error(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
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

    #[test]
    fn a_configuration_with_a_value_out_of_its_range_is_refused_when_read() {
        for (from, to, field) in [
            (
                r#""4": {"instrument_type": "QRM""#,
                r#""21": {"instrument_type": "QRM""#,
                "slot 21",
            ),
            (
                r#"{"interm_freq": 50e6}"#,
                r#"{"interm_freq": 1e12}"#,
                "interm_freq",
            ),
            (r#""lo_freq": 7.2e9"#, r#""lo_freq": -1"#, "lo_freq"),
            (
                r#"{"q0:mw-q0.01": 4}"#,
                r#"{"q0:mw-q0.01": -4}"#,
                "output_att",
            ),
        ] {
            let text = JSON.replace(from, to);
            assert_ne!(text, JSON, "{from}");
            let error = HardwareConfig::from_json(&text).unwrap_err();
            assert_eq!(error.kind, ErrorKind::InvalidInput);
            assert!(error.message.contains(field), "{error}");
        }
    }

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
        assert_eq!(cluster.modules[&2].rf_output_on, Some(RfOutputMode::Off));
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
