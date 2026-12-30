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

//! `hardware_description`: the instruments and, for a cluster, the module in each slot.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// One entry of `hardware_description`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "instrument_type")]
pub enum InstrumentDescription {
    Cluster(ClusterDescription),
    /// An oscillator outside the cluster, which qrace-control does not drive: a schedule is
    /// compiled to the frequency and the power to set it to.
    LocalOscillator(LocalOscillatorDescription),
    /// A mixer outside the cluster: a channel on its `if`, a local oscillator on its `lo`, and a
    /// port on its `rf`.
    #[serde(rename = "IQMixer")]
    IqMixer(serde_json::Value),
    /// Read so that a file listing one is not refused; a port wired through one cannot be
    /// compiled for.
    OpticalModulator(serde_json::Value),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalOscillatorDescription {
    /// The name of the instrument in what drives it; qrace-control leaves that to the caller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrument_name: Option<String>,
    /// `generic`, if given: the settings of the oscillator are compiled under that name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generic_icc_name: Option<String>,
    /// What the frequency and the power of the oscillator are called.
    #[serde(default = "get_frequency_param")]
    pub frequency_param: String,
    #[serde(default = "get_power_param")]
    pub power_param: String,
    /// The power to set, in the unit of the instrument.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power: Option<i64>,
}

fn get_frequency_param() -> String {
    "frequency".to_owned()
}

fn get_power_param() -> String {
    "power".to_owned()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClusterDescription {
    /// Where the cluster takes its 10 MHz reference from.
    #[serde(rename = "ref")]
    pub reference_source: ReferenceSource,
    /// The module in each occupied slot.
    #[serde(default, deserialize_with = "deserialize_modules")]
    pub modules: BTreeMap<u32, ModuleDescription>,
    /// The cluster's address; qrace-control leaves connecting to the caller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module_base_port: Option<u16>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub sequence_to_file: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sync_on_external_trigger: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReferenceSource {
    Internal,
    External,
}

/// A module, with the description of each channel that has one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModuleDescription {
    pub instrument_type: ModuleType,
    /// For RF modules, whether the outputs are switched on: `true`, `false`, or `"auto"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rf_output_on: Option<RfOutputMode>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub sequence_to_file: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequencer_isa_version: Option<(u32, u32)>,
    /// By channel name, such as `complex_output_0`.
    #[serde(flatten)]
    pub channels: BTreeMap<String, Option<ChannelDescription>>,
}

/// When the outputs of an RF module are switched on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RfOutputMode {
    /// Throughout: `true`, and what a module is left at.
    #[default]
    On,
    /// Never: `false`.
    Off,
    /// While a pulse plays: `"auto"`.
    Auto,
}

impl Serialize for RfOutputMode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::On => serializer.serialize_bool(true),
            Self::Off => serializer.serialize_bool(false),
            Self::Auto => serializer.serialize_str("auto"),
        }
    }
}

impl<'de> Deserialize<'de> for RfOutputMode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            Flag(bool),
            Text(String),
        }

        match Raw::deserialize(deserializer) {
            Ok(Raw::Flag(true)) => Ok(Self::On),
            Ok(Raw::Flag(false)) => Ok(Self::Off),
            Ok(Raw::Text(text)) if text == "auto" => Ok(Self::Auto),
            _ => Err(serde::de::Error::custom(
                "'rf_output_on' is true, false or \"auto\"",
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ModuleType {
    #[serde(rename = "QCM")]
    Qcm,
    #[serde(rename = "QRM")]
    Qrm,
    #[serde(rename = "QCM_RF")]
    QcmRf,
    #[serde(rename = "QRM_RF")]
    QrmRf,
    /// Modules qrace-control does not compile for.
    #[serde(rename = "QRC")]
    Qrc,
    #[serde(rename = "QTM")]
    Qtm,
    #[serde(rename = "QSM")]
    Qsm,
}

impl fmt::Display for ModuleType {
    /// The name in a hardware configuration.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Qcm => "QCM",
            Self::Qrm => "QRM",
            Self::QcmRf => "QCM_RF",
            Self::QrmRf => "QRM_RF",
            Self::Qrc => "QRC",
            Self::Qtm => "QTM",
            Self::Qsm => "QSM",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChannelDescription {
    #[serde(default, skip_serializing_if = "is_false")]
    pub marker_debug_mode_enable: bool,
    /// Whether the output is mixed with a local oscillator. Without, the oscillator is at the
    /// clock's frequency. It is read for a baseband module's local oscillator only.
    #[serde(default = "get_true_flag")]
    pub mix_lo: bool,
    /// Hertz, of a downconverter after the output: what is compiled for is this less the
    /// clock's frequency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub downconverter_freq: Option<f64>,
    #[serde(default)]
    pub distortion_correction_latency_compensation: i64,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // The signature serde's `skip_serializing_if` calls.
fn is_false(value: &bool) -> bool {
    !*value
}

/// JSON object keys are text, so a slot arrives as `"2"` there and as `2` in YAML.
fn deserialize_modules<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<u32, ModuleDescription>, D::Error> {
    #[derive(Deserialize, PartialEq, Eq, PartialOrd, Ord)]
    #[serde(untagged)]
    enum Slot {
        Number(u32),
        Text(String),
    }

    let written = BTreeMap::<Slot, ModuleDescription>::deserialize(deserializer)?;
    let mut modules = BTreeMap::new();
    for (slot, module) in written {
        let slot = match slot {
            Slot::Number(slot) => slot,
            Slot::Text(text) => text
                .trim()
                .parse()
                .map_err(|_| serde::de::Error::custom(format!("'{text}' is not a slot number")))?,
        };
        modules.insert(slot, module);
    }
    Ok(modules)
}

fn get_true_flag() -> bool {
    true
}
