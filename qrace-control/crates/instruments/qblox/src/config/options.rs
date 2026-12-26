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
use std::str::FromStr;

use rfqontrol_schedule::Complex64;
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
    /// How much of what is put on a port and clock, the outer key, reaches each other one.
    #[serde(default, deserialize_with = "deserialize_crosstalk")]
    pub crosstalk: BTreeMap<String, BTreeMap<String, CrosstalkValue>>,
    /// What is done to the waveforms of a port and clock before they are uploaded.
    #[serde(default, deserialize_with = "deserialize_map")]
    pub distortion_corrections: BTreeMap<String, DistortionCorrection>,
    /// Options rfqontrol does not implement. A configuration that sets one for a port and
    /// clock in use is refused when compiling, not silently ignored.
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

fn deserialize_crosstalk<'de, D>(
    deserializer: D,
) -> Result<BTreeMap<String, BTreeMap<String, CrosstalkValue>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_map(deserializer)
}

/// How much of one port and clock reaches another: a number, or a complex one written as
/// Python does, such as `"0.1-0.02j"`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrosstalkValue(pub Complex64);

impl Serialize for CrosstalkValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Complex64 { re, im } = self.0;
        if im == 0.0 {
            serializer.serialize_f64(re)
        } else {
            let sign = if im.is_sign_negative() { '-' } else { '+' };
            serializer.serialize_str(&format!("{re}{sign}{}j", im.abs()))
        }
    }
}

impl<'de> Deserialize<'de> for CrosstalkValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            Number(f64),
            Text(String),
        }

        let text = match Raw::deserialize(deserializer)? {
            Raw::Number(number) => return Ok(Self(Complex64::new(number, 0.0))),
            Raw::Text(text) => text,
        };
        // Python writes a complex number in parentheses.
        let written = text.trim().trim_start_matches('(').trim_end_matches(')');
        match Complex64::from_str(written) {
            Ok(value) => Ok(Self(value)),
            Err(_) => {
                let message = format!("'{text}' is not a crosstalk: a number");
                Err(serde::de::Error::custom(message))
            }
        }
    }
}

/// What is done to the waveforms of one port and clock.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DistortionCorrection {
    /// A filter run on the waveforms when compiling.
    Software(SoftwareDistortionCorrection),
    /// The filters of a module's outputs, one set for a real channel and two for a complex
    /// one. rfqontrol does not set them.
    Hardware(HardwareDistortionCorrection),
}

/// The filters of a module's outputs, as the file gives them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum HardwareDistortionCorrection {
    Outputs(Vec<HardwareFilters>),
    Output(HardwareFilters),
}

/// The exponential, FIR and inverse high-pass filters of one output.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HardwareFilters {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exp0_coeffs: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exp1_coeffs: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exp2_coeffs: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exp3_coeffs: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fir_coeffs: Option<Vec<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ihp_coeffs: Option<serde_json::Value>,
}

/// A filter applied to the samples of each waveform, which qblox-scheduler names by the path
/// of a Python function.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RawSoftwareCorrection", into = "RawSoftwareCorrection")]
pub struct SoftwareDistortionCorrection {
    pub filter: DistortionFilter,
    /// The least and the most a filtered sample is.
    pub clipping_values: Option<[f64; 2]>,
    /// Hertz, at which the pulse is sampled for the filter.
    pub sampling_rate: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DistortionFilter {
    /// `scipy.signal.lfilter`, with the coefficients of its numerator and denominator.
    Lfilter { b: Vec<f64>, a: Vec<f64> },
    /// `scipy.signal.sosfilt`, with its second-order sections, each `b0 b1 b2 a0 a1 a2`.
    Sosfilt { sos: Vec<[f64; 6]> },
    /// A function rfqontrol has none of: compiling a configuration with it is refused.
    Other {
        filter_func: String,
        input_var_name: String,
        kwargs: serde_json::Map<String, serde_json::Value>,
    },
}

const LFILTER: &str = "scipy.signal.lfilter";
const SOSFILT: &str = "scipy.signal.sosfilt";
/// What the two filters call the samples.
const FILTER_INPUT: &str = "x";
const DEFAULT_SAMPLING_RATE: f64 = 1e9;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSoftwareCorrection {
    filter_func: String,
    input_var_name: String,
    kwargs: serde_json::Map<String, serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    clipping_values: Option<Vec<f64>>,
    #[serde(default = "get_default_sampling_rate")]
    sampling_rate: f64,
}

fn get_default_sampling_rate() -> f64 {
    DEFAULT_SAMPLING_RATE
}

// `TryFrom` is how serde turns what is in the file into the type, or refuses it.
impl TryFrom<RawSoftwareCorrection> for SoftwareDistortionCorrection {
    type Error = String;

    fn try_from(raw: RawSoftwareCorrection) -> Result<Self, String> {
        let written_clipping = raw.clipping_values.clone();
        let sampling_rate = raw.sampling_rate;
        let filter = read_filter(raw)?;
        let clipping_values = match written_clipping.as_deref() {
            None | Some([]) => None,
            Some(&[low, high]) => Some([low, high]),
            Some(_) => return Err("'clipping_values' are two: the least and the most".to_owned()),
        };
        if !(sampling_rate.is_finite() && sampling_rate > 0.0) {
            return Err("'sampling_rate' is above 0".to_owned());
        }
        Ok(Self {
            filter,
            clipping_values,
            sampling_rate,
        })
    }
}

/// The filter a `filter_func` names, with its coefficients.
fn read_filter(raw: RawSoftwareCorrection) -> Result<DistortionFilter, String> {
    match raw.filter_func.as_str() {
        LFILTER => {
            let [b, a] = get_arguments(&raw, ["b", "a"])?;
            let (b, a): (Vec<f64>, Vec<f64>) = (read_argument(b)?, read_argument(a)?);
            if b.is_empty() || a.first().is_none_or(|first| *first == 0.0) {
                return Err(
                    "'b' has a coefficient, and 'a' starts with one that is not 0".to_owned(),
                );
            }
            Ok(DistortionFilter::Lfilter { b, a })
        }
        SOSFILT => {
            let [sos] = get_arguments(&raw, ["sos"])?;
            let sos: Vec<[f64; 6]> = read_argument(sos)?;
            if sos.is_empty() || sos.iter().any(|section| section[3] != 1.0) {
                return Err("'sos' has a section, and the 'a0' of each is 1".to_owned());
            }
            Ok(DistortionFilter::Sosfilt { sos })
        }
        _ => Ok(DistortionFilter::Other {
            filter_func: raw.filter_func,
            input_var_name: raw.input_var_name,
            kwargs: raw.kwargs,
        }),
    }
}

/// The keyword arguments a filter takes, which are all there are.
// `COUNT` is how many names there are, so that the caller can unpack as many arguments; `'a`
// says they are borrowed from `raw`.
fn get_arguments<'a, const COUNT: usize>(
    raw: &'a RawSoftwareCorrection,
    names: [&str; COUNT],
) -> Result<[&'a serde_json::Value; COUNT], String> {
    let wanted = names.join("' and '");
    // A closure, so that the message is only written when there is an error.
    let error = || {
        format!(
            "'{}' takes 'input_var_name' '{FILTER_INPUT}' and the 'kwargs' '{wanted}'",
            raw.filter_func
        )
    };
    if raw.input_var_name != FILTER_INPUT || raw.kwargs.len() != COUNT {
        return Err(error());
    }
    let arguments: Vec<&serde_json::Value> = names
        .iter()
        .filter_map(|name| raw.kwargs.get(*name))
        .collect();
    arguments.try_into().map_err(|_| error())
}

/// Reads an argument as whichever type the caller expects.
fn read_argument<T: serde::de::DeserializeOwned>(value: &serde_json::Value) -> Result<T, String> {
    T::deserialize(value).map_err(|error| format!("a 'kwargs' of a distortion filter: {error}"))
}

impl From<SoftwareDistortionCorrection> for RawSoftwareCorrection {
    fn from(correction: SoftwareDistortionCorrection) -> Self {
        let (filter_func, input_var_name, kwargs) = match correction.filter {
            DistortionFilter::Lfilter { b, a } => (
                LFILTER.to_owned(),
                FILTER_INPUT.to_owned(),
                [("b".to_owned(), b.into()), ("a".to_owned(), a.into())]
                    .into_iter()
                    .collect(),
            ),
            DistortionFilter::Sosfilt { sos } => {
                let sections: Vec<serde_json::Value> = sos
                    .into_iter()
                    .map(|section| section.to_vec().into())
                    .collect();
                (
                    SOSFILT.to_owned(),
                    FILTER_INPUT.to_owned(),
                    [("sos".to_owned(), sections.into())].into_iter().collect(),
                )
            }
            DistortionFilter::Other {
                filter_func,
                input_var_name,
                kwargs,
            } => (filter_func, input_var_name, kwargs),
        };
        Self {
            filter_func,
            input_var_name,
            kwargs,
            clipping_values: correction.clipping_values.map(Vec::from),
            sampling_rate: correction.sampling_rate,
        }
    }
}
