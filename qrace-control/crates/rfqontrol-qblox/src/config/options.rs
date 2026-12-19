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

//! `hardware_options`: how each port and clock is driven. Keys are `port-clock`, as in
//! `q0:mw-q0.01`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HardwareOptions {
    /// Seconds by which operations on a port and clock are delayed.
    #[serde(default, deserialize_with = "deserialize_map")]
    pub latency_corrections: BTreeMap<String, f64>,
    #[serde(default, deserialize_with = "deserialize_map")]
    pub modulation_frequencies: BTreeMap<String, ModulationFrequencies>,
    #[serde(default, deserialize_with = "deserialize_map")]
    pub mixer_corrections: BTreeMap<String, MixerCorrections>,
    #[serde(default, deserialize_with = "deserialize_map")]
    pub input_gain: BTreeMap<String, InputGain>,
    /// Decibels.
    #[serde(default, deserialize_with = "deserialize_map")]
    pub output_att: BTreeMap<String, f64>,
    /// Decibels.
    #[serde(default, deserialize_with = "deserialize_map")]
    pub input_att: BTreeMap<String, f64>,
    #[serde(default, deserialize_with = "deserialize_map")]
    pub sequencer_options: BTreeMap<String, SequencerOptions>,
    /// Nanoseconds of delay between the two paths of a numerically controlled oscillator.
    #[serde(default, deserialize_with = "deserialize_map")]
    pub nco_prop_delay_comp: BTreeMap<String, i64>,
    /// Volts above which a digital input of a QTM is high.
    #[serde(default, deserialize_with = "deserialize_map")]
    pub digitization_thresholds: BTreeMap<String, DigitizationThresholds>,
    /// Options rfqontrol does not implement. A configuration that sets one for a port and
    /// clock in use is refused when compiling, not silently ignored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crosstalk: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distortion_corrections: Option<BTreeMap<String, serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub net_zero_pulse_parameters: Option<BTreeMap<String, serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_mode: Option<BTreeMap<String, serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub measure_mode: Option<BTreeMap<String, serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slew_rate: Option<BTreeMap<String, serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub integration_time: Option<BTreeMap<String, serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub safe_voltage_range: Option<BTreeMap<String, serde_json::Value>>,
}

/// When an input of a QTM is high.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DigitizationThresholds {
    /// Volts.
    #[serde(default)]
    pub analog_threshold: Option<f64>,
}

/// A signal's carrier is the sum of the two; give one and the other follows from the clock.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModulationFrequencies {
    /// Hertz, of the sequencer's numerically controlled oscillator.
    #[serde(default)]
    pub interm_freq: Option<f64>,
    /// Hertz, of the local oscillator.
    #[serde(default)]
    pub lo_freq: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MixerCorrections {
    /// Volts.
    #[serde(default)]
    pub dc_offset_i: Option<f64>,
    /// Volts.
    #[serde(default)]
    pub dc_offset_q: Option<f64>,
    /// Left out, the sequencer's own is kept.
    #[serde(default)]
    pub amp_ratio: Option<f64>,
    /// Degrees.
    #[serde(default)]
    pub phase_error: Option<f64>,
    #[serde(default)]
    pub auto_lo_cal: LoCalibration,
    #[serde(default)]
    pub auto_sideband_cal: SidebandCalibration,
}

/// When the cluster calibrates a mixer's local oscillator leakage by itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoCalibration {
    #[default]
    Off,
    OnLoFreqChange,
    OnLoIntermFreqChange,
}

/// When the cluster calibrates a mixer's unwanted sideband by itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SidebandCalibration {
    #[default]
    Off,
    OnIntermFreqChange,
}

/// Decibels of gain on a readout module's inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum InputGain {
    Complex {
        #[serde(rename = "gain_I")]
        gain_i: i64,
        #[serde(rename = "gain_Q")]
        gain_q: i64,
    },
    Real(i64),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SequencerOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl_acq_threshold: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qasm_hook_func: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qasm_isa_version: Option<(u32, u32)>,
    /// What the sequencer's offsets and gains start at, as fractions of full scale.
    #[serde(
        default,
        rename = "init_offset_awg_path_I",
        skip_serializing_if = "Option::is_none"
    )]
    pub init_offset_awg_path_i: Option<f64>,
    #[serde(
        default,
        rename = "init_offset_awg_path_Q",
        skip_serializing_if = "Option::is_none"
    )]
    pub init_offset_awg_path_q: Option<f64>,
    #[serde(
        default,
        rename = "init_gain_awg_path_I",
        skip_serializing_if = "Option::is_none"
    )]
    pub init_gain_awg_path_i: Option<f64>,
    #[serde(
        default,
        rename = "init_gain_awg_path_Q",
        skip_serializing_if = "Option::is_none"
    )]
    pub init_gain_awg_path_q: Option<f64>,
}

/// qblox-scheduler writes an option nobody set as `null`, which reads as an empty map.
fn deserialize_map<'de, D, V>(deserializer: D) -> Result<BTreeMap<String, V>, D::Error>
where
    D: serde::Deserializer<'de>,
    V: Deserialize<'de>,
{
    Ok(Option::<BTreeMap<String, V>>::deserialize(deserializer)?.unwrap_or_default())
}
