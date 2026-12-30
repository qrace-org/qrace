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

//! What compiling gives: for each cluster, module and sequencer, its settings and its sequence.
//! Field names are qblox-scheduler's.

use std::collections::BTreeMap;

use crate::schedule::{TimeRef, TimeSource, TriggerCondition};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

use crate::qblox::config::{LoCalibration, ModuleType, ReferenceSource, SidebandCalibration};
use crate::qblox::transport::Sequence;

/// Everything needed to run a schedule: the instructions of each cluster, by its name, and
/// under `generic` the settings of the instruments that qrace-control does not drive.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CompiledInstructions {
    #[serde(flatten)]
    pub clusters: BTreeMap<String, ClusterInstructions>,
    /// What to set the local oscillators outside the clusters to, by the name of the
    /// oscillator, a dot, and what is set: `lo0.frequency` in hertz, and `lo0.power`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub generic: BTreeMap<String, f64>,
}

/// The name that the settings of the instruments qrace-control does not drive are compiled under.
pub(crate) const GENERIC_NAME: &str = "generic";

// Written out: a flattened map cannot read the slots of a module, which are numbers, from the
// text that a format such as JSON keeps them as.
// `'de` is the lifetime of the text being read, which serde's trait asks for.
impl<'de> Deserialize<'de> for CompiledInstructions {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut entries = BTreeMap::<String, serde_json::Value>::deserialize(deserializer)?;
        let generic = match entries.remove(GENERIC_NAME) {
            Some(generic) => serde_json::from_value(generic).map_err(D::Error::custom)?,
            None => BTreeMap::new(),
        };
        let mut clusters = BTreeMap::new();
        for (name, cluster) in entries {
            let cluster = serde_json::from_value(cluster)
                .map_err(|error| D::Error::custom(format!("'{name}': {error}")))?;
            clusters.insert(name, cluster);
        }
        Ok(Self { clusters, generic })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClusterInstructions {
    /// How many times the schedule is run.
    pub repetitions: u32,
    pub settings: ClusterSettings,
    /// The modules that play or acquire something, by slot.
    pub modules: BTreeMap<u32, ModuleInstructions>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClusterSettings {
    pub reference_source: ReferenceSource,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModuleInstructions {
    pub instrument_type: ModuleType,
    pub settings: ModuleSettings,
    /// The sequencers that play or acquire something, by index.
    pub sequencers: BTreeMap<u32, SequencerInstructions>,
}

/// Settings of a module. One that is `None` is left as the module has it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ModuleSettings {
    /// Offsets on the paths of complex output 0 and 1: volts on a baseband module,
    /// millivolts on an RF one.
    #[serde(rename = "offset_ch0_path_I")]
    pub offset_ch0_path_i: Option<f64>,
    #[serde(rename = "offset_ch0_path_Q")]
    pub offset_ch0_path_q: Option<f64>,
    #[serde(rename = "offset_ch1_path_I")]
    pub offset_ch1_path_i: Option<f64>,
    #[serde(rename = "offset_ch1_path_Q")]
    pub offset_ch1_path_q: Option<f64>,
    /// Decibels.
    pub in0_gain: Option<i64>,
    pub in1_gain: Option<i64>,
    /// Hertz.
    pub lo0_freq: Option<f64>,
    pub lo1_freq: Option<f64>,
    /// Decibels.
    pub out0_att: Option<i64>,
    pub out1_att: Option<i64>,
    pub in0_att: Option<i64>,
    /// When the module calibrates the leakage of the local oscillator of output 0 and 1 by
    /// itself, as it is prepared. It then sets the offsets of that output.
    #[serde(default)]
    pub out0_lo_freq_cal_type_default: LoCalibration,
    #[serde(default)]
    pub out1_lo_freq_cal_type_default: LoCalibration,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SequencerInstructions {
    pub settings: SequencerSettings,
    /// The program, waveforms, weights and acquisitions to upload.
    pub sequence: Sequence,
    /// Where each acquisition of the schedule is found in what the sequencer acquired, in
    /// the order they are made.
    pub acq_hardware_mapping: Vec<AcquisitionMapping>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SequencerSettings {
    pub port: String,
    pub clock: String,
    pub sync_en: bool,
    /// The output the sequencer plays on, or the input if it only acquires.
    pub channel_name: String,
    /// The input, if the sequencer both plays and acquires.
    pub channel_name_measure: Option<String>,
    pub connected_output_indices: Vec<u32>,
    pub connected_input_indices: Vec<u32>,
    /// The markers held throughout: on an RF module, they switch the output on.
    pub default_markers: u32,
    pub nco_en: bool,
    /// Hertz, of the numerically controlled oscillator.
    pub modulation_freq: Option<f64>,
    #[serde(rename = "init_offset_awg_path_I")]
    pub init_offset_awg_path_i: f64,
    #[serde(rename = "init_offset_awg_path_Q")]
    pub init_offset_awg_path_q: f64,
    #[serde(rename = "init_gain_awg_path_I")]
    pub init_gain_awg_path_i: f64,
    #[serde(rename = "init_gain_awg_path_Q")]
    pub init_gain_awg_path_q: f64,
    /// Whether a sequencer on a real output is in real mode: it then puts out the real part
    /// of what it modulates, of both its paths.
    #[serde(default)]
    pub real_mode_enabled: bool,
    /// Degrees.
    pub mixer_corr_phase_offset_degree: Option<f64>,
    pub mixer_corr_gain_ratio: Option<f64>,
    /// When the module calibrates the unwanted sideband of the sequencer by itself, as it is
    /// prepared. It then sets the two corrections above.
    #[serde(default)]
    pub auto_sideband_cal: SidebandCalibration,
    /// Nanoseconds every acquisition integrates over.
    pub integration_length_acq: Option<u32>,
    /// The threshold of the integrated, not averaged, value.
    pub thresholded_acq_threshold: Option<f64>,
    /// Degrees.
    pub thresholded_acq_rotation: Option<f64>,
    /// Whether the result of every thresholded acquisition is sent to the trigger network.
    #[serde(default)]
    pub thresholded_acq_trigger_write_en: bool,
    /// The address of the trigger network it is sent to, 1 to 15.
    #[serde(default)]
    pub thresholded_acq_trigger_write_address: Option<u32>,
    /// Whether a trigger is sent for a result of 0 instead of 1.
    #[serde(default)]
    pub thresholded_acq_trigger_write_invert: bool,
    /// How the sequencer reads each address of the trigger network that it plays on.
    #[serde(default)]
    pub thresholded_acq_trigger_read_settings: BTreeMap<u32, TriggerReadSettings>,
    /// Nanoseconds.
    pub nco_prop_delay_comp: Option<i64>,
    /// The real input whose triggers are counted, 0 or 1.
    #[serde(default)]
    pub ttl_acq_input_select: Option<u32>,
    /// What the input rises above to be a trigger, a fraction of its full scale.
    #[serde(default)]
    pub ttl_acq_threshold: Option<f64>,
    /// Whether a count of triggers is kept as a distribution: the bin of every count that
    /// was reached is stepped up, and not one bin set.
    #[serde(default)]
    pub ttl_acq_auto_bin_incr_en: Option<bool>,
    /// What a sequencer of a QTM has beside: none of it on another module.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timetag: Option<TimetagSettings>,
}

/// The settings of the channel of a QTM that a sequencer is on.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TimetagSettings {
    /// Volts above which an input is high.
    pub analog_threshold: Option<f64>,
    /// Which trigger of a window is its time tag, and what its time is counted from.
    pub time_source: Option<TimeSource>,
    pub time_ref: Option<TimeRef>,
    /// The channel whose first trigger the time is counted from, for the `time_ref` port.
    pub time_ref_channel: Option<u32>,
    /// What the scope of the channel records, if the sequencer acquires a trace.
    pub scope_trace_type: Option<ScopeTraceType>,
    /// Nanoseconds a `Trace` lasts: as many samples are read.
    pub trace_acq_duration: Option<u32>,
    /// The address a trigger is sent to when a count is below the low threshold, and when it
    /// is at or above the high one; 0 for none.
    pub thresholded_acq_trigger_write_address_low: u32,
    pub thresholded_acq_trigger_write_address_high: u32,
    pub thresholded_acq_trigger_write_threshold_low: Option<u32>,
    pub thresholded_acq_trigger_write_threshold_high: Option<u32>,
}

/// What the scope of a channel of a QTM records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScopeTraceType {
    /// The level of the input, a sample each nanosecond.
    Scope,
    /// The times of the triggers.
    Timetag,
}

/// When a sequencer takes an address of the trigger network to have triggered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriggerReadSettings {
    /// Whether it has triggered when fewer triggers were counted than the count, not when
    /// as many or more were.
    pub thresholded_acq_trigger_invert: bool,
    /// How many triggers are counted before it has triggered.
    pub thresholded_acq_trigger_count: u32,
}

/// Where one acquisition's result is, in what a sequencer acquired.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcquisitionMapping {
    pub acq_label: String,
    pub protocol: AcquisitionProtocol,
    /// The acquisition, as the sequencer numbers and names it.
    pub qblox_acq_index: u32,
    pub bin_mode: BinMode,
    /// The bin of the first repetition; a trace has no bins.
    pub qblox_acq_bin: u32,
    /// With [`BinMode::Append`], how far apart the bins of successive repetitions are.
    pub bins_per_repetition: u32,
    /// Of a `ThresholdedTriggerCount`: what count is a 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count_threshold: Option<CountThreshold>,
}

/// The count of triggers that a thresholded count is 1 for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountThreshold {
    pub threshold: u32,
    /// Whether 1 is that many triggers or more, or fewer.
    pub condition: TriggerCondition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AcquisitionProtocol {
    /// Integration over a square window.
    #[serde(rename = "SSBIntegrationComplex")]
    SsbIntegrationComplex,
    NumericalSeparatedWeightedIntegration,
    #[serde(rename = "ThresholdedIQIntegration")]
    ThresholdedIqIntegration,
    Trace,
    /// The triggers on a real input, counted.
    TriggerCount,
    /// The triggers on a real input, counted and compared with a threshold.
    ThresholdedTriggerCount,
    /// The time of one trigger of a window, which a QTM records.
    Timetag,
    /// The times of all the triggers of a window, which a QTM records.
    TimetagTrace,
}

impl AcquisitionProtocol {
    /// The name `qblox-scheduler` has for it.
    pub fn get_name(self) -> &'static str {
        match self {
            Self::SsbIntegrationComplex => "SSBIntegrationComplex",
            Self::NumericalSeparatedWeightedIntegration => "NumericalSeparatedWeightedIntegration",
            Self::ThresholdedIqIntegration => "ThresholdedIQIntegration",
            Self::Trace => "Trace",
            Self::TriggerCount => "TriggerCount",
            Self::ThresholdedTriggerCount => "ThresholdedTriggerCount",
            Self::Timetag => "Timetag",
            Self::TimetagTrace => "TimetagTrace",
        }
    }
}

/// What repeating the schedule does to an acquisition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BinMode {
    /// All repetitions are averaged into one bin.
    Average,
    /// Each repetition has a bin of its own.
    Append,
    /// A count of triggers: one bin for each count, holding how many times it was reached.
    Distribution,
}
