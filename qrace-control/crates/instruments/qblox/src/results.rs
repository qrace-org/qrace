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

//! What a run measured, by acquisition label: raw bins and traces turned into values, as
//! qblox-scheduler's instrument coordinator turns them.

use std::collections::BTreeMap;

use qrace_control_error::{Error, ErrorKind, Result};
use qrace_control_schedule::Complex64;
use qrace_control_schedule::TriggerCondition;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::compile::{
    AcquisitionMapping, AcquisitionProtocol, BinMode, ClusterInstructions, CountThreshold,
    SequencerInstructions, SequencerSettings,
};
use crate::config::ModuleType;
use crate::transport::{Acquisition, Bins, Cluster};

/// The most bits of a register that are joined into one number.
pub const MAX_REGISTER_BITS: u32 = 64;
/// A time of a QTM is a whole number of these in a nanosecond.
const TIME_STEPS_PER_NANOSECOND: f64 = 2048.0;

/// What the acquisitions of one label measured.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AcquisitionResult {
    pub protocol: AcquisitionProtocol,
    pub bin_mode: BinMode,
    /// How many repetitions `values` holds: 1 if they were averaged into one.
    pub repetitions: u32,
    /// Repetition by repetition; within one, the label's acquisitions in the order they come
    /// in the schedule. A trace is one value per nanosecond instead.
    pub values: AcquisitionValues,
}

/// A value nothing was acquired for is NaN.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum AcquisitionValues {
    /// Points in the IQ plane. In JSON each is `[I, Q]`.
    Iq(#[serde(serialize_with = "serialize_points")] Vec<Complex64>),
    /// 0 or 1 per acquisition; averaged over repetitions, the fraction that were 1. Of a
    /// thresholded count of triggers that is averaged, 0 or 1 for what all repetitions
    /// counted together.
    Thresholded(Vec<f64>),
    /// The triggers each acquisition counted; averaged over repetitions, what all of them
    /// counted together. In JSON a list of numbers, as `Thresholded` is: the protocol of the
    /// result says which.
    Counts(Vec<f64>),
    /// How many repetitions counted each number of triggers. A count that none had is left
    /// out, and so is a count of no triggers.
    Distribution {
        counts: Vec<u32>,
        occurrences: Vec<u32>,
    },
    /// The time of the time tag of each acquisition, in nanoseconds, counted from what its
    /// `time_ref` names; averaged over repetitions, their mean. In JSON a list of numbers.
    Times(Vec<f64>),
    /// The times of all the triggers of each window of a `TimetagTrace`, in nanoseconds: the
    /// first is counted from what its `time_ref` names, and the others are as long after it
    /// as they came. A window with no trigger has none. In JSON a list of lists.
    TimeTraces(Vec<Vec<f64>>),
}

/// What `AcquisitionValues` is in JSON, where a NaN is `null`.
#[derive(Deserialize)]
#[serde(untagged)]
enum JsonValues {
    Distribution {
        counts: Vec<u32>,
        occurrences: Vec<u32>,
    },
    Numbers(Vec<Option<f64>>),
    Lists(Vec<Vec<Option<f64>>>),
}

#[derive(Deserialize)]
struct JsonResult {
    protocol: AcquisitionProtocol,
    bin_mode: BinMode,
    repetitions: u32,
    values: JsonValues,
}

// Written by hand rather than derived: what a list of numbers holds depends on the protocol.
// `Deserialize` is the trait serde reads a type with, and `'de` is how long the text being read
// lives.
impl<'de> Deserialize<'de> for AcquisitionResult {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let result = JsonResult::deserialize(deserializer)?;
        let values = match result.values {
            JsonValues::Distribution {
                counts,
                occurrences,
            } => AcquisitionValues::Distribution {
                counts,
                occurrences,
            },
            JsonValues::Numbers(values) => read_numbers(result.protocol, values),
            JsonValues::Lists(lists) if result.protocol == AcquisitionProtocol::TimetagTrace => {
                AcquisitionValues::TimeTraces(lists.into_iter().map(replace_nulls).collect())
            }
            JsonValues::Lists(points) => read_points(points).map_err(D::Error::custom)?,
        };
        Ok(Self {
            protocol: result.protocol,
            bin_mode: result.bin_mode,
            repetitions: result.repetitions,
            values,
        })
    }
}

/// A list of numbers as what the protocol has.
fn read_numbers(protocol: AcquisitionProtocol, values: Vec<Option<f64>>) -> AcquisitionValues {
    let values = replace_nulls(values);
    match protocol {
        AcquisitionProtocol::TriggerCount => AcquisitionValues::Counts(values),
        AcquisitionProtocol::Timetag => AcquisitionValues::Times(values),
        AcquisitionProtocol::TimetagTrace => AcquisitionValues::TimeTraces(Vec::new()),
        AcquisitionProtocol::ThresholdedIqIntegration
        | AcquisitionProtocol::ThresholdedTriggerCount => AcquisitionValues::Thresholded(values),
        // A list with nothing in it is of what the protocol has.
        _ if values.is_empty() => AcquisitionValues::Iq(Vec::new()),
        _ => AcquisitionValues::Thresholded(values),
    }
}

/// Reads a list of `[I, Q]` pairs, or says why it is not one.
fn read_points(points: Vec<Vec<Option<f64>>>) -> std::result::Result<AcquisitionValues, String> {
    let mut values = Vec::with_capacity(points.len());
    for point in points {
        let [real, imaginary] = point.as_slice() else {
            return Err("a point in the IQ plane is two numbers, [I, Q]".to_owned());
        };
        values.push(Complex64::new(
            real.unwrap_or(f64::NAN),
            imaginary.unwrap_or(f64::NAN),
        ));
    }
    Ok(AcquisitionValues::Iq(values))
}

/// A `null` in JSON is a NaN.
fn replace_nulls(values: Vec<Option<f64>>) -> Vec<f64> {
    values
        .into_iter()
        .map(|value| value.unwrap_or(f64::NAN))
        .collect()
}

/// Joins the bits of a register into one number for each repetition: bit `k` of the number is
/// what `register[k]` was measured as. A bit that was not measured into is 0, and one that was
/// measured into several times in a repetition has what it was last measured as.
///
/// `results` is what [`Cluster::get_results`] returns. A register of one bit, `bit c;`, is the
/// result `c` itself.
///
/// Fails with `InvalidInput` if no result is a bit of the register, if one is not a 0 or a 1
/// for every repetition, if two have different numbers of repetitions, or if the register has
/// a bit past the 64th.
pub fn join_bits(
    results: &BTreeMap<String, AcquisitionResult>,
    register: &str,
) -> Result<Vec<u64>> {
    let bits = find_bits(results, register)?;
    let (_, first_label, first) = bits[0];
    let repetitions = first.repetitions as usize;
    let mut numbers = vec![0_u64; repetitions];
    for (index, label, result) in bits {
        let values = get_bit_values(label, result)?;
        if result.repetitions as usize != repetitions {
            return Err(get_input_error(format!(
                "'{label}' has {} repetitions and '{first_label}' has {repetitions}",
                result.repetitions
            )));
        }
        set_bit(&mut numbers, index, label, values)?;
    }
    Ok(numbers)
}

/// The results that are bits of a register, each with which bit it is and its label. There is
/// at least one; `'a` says they are borrowed from `results`.
fn find_bits<'a>(
    results: &'a BTreeMap<String, AcquisitionResult>,
    register: &str,
) -> Result<Vec<(u32, &'a str, &'a AcquisitionResult)>> {
    let mut bits = Vec::new();
    for (label, result) in results {
        let Some(index) = get_bit_index(label, register) else {
            continue;
        };
        if index >= MAX_REGISTER_BITS {
            return Err(get_input_error(format!(
                "'{label}' is past bit {} of '{register}': at most {MAX_REGISTER_BITS} bits are \
                 joined into one number",
                MAX_REGISTER_BITS - 1
            )));
        }
        bits.push((index, label.as_str(), result));
    }
    if bits.is_empty() {
        return Err(get_input_error(format!(
            "the results have no bit of '{register}': a bit is the result '{register}' or \
             '{register}[0]', '{register}[1]' and so on"
        )));
    }
    Ok(bits)
}

/// Which bit of the register a label is: 0 for the register's own name.
fn get_bit_index(label: &str, register: &str) -> Option<u32> {
    // Each `?` returns `None` from the function if there is nothing to unwrap.
    let rest = label.strip_prefix(register)?;
    if rest.is_empty() {
        return Some(0);
    }
    let digits = rest.strip_prefix('[')?.strip_suffix(']')?;
    let is_canonical = digits == "0" || !digits.starts_with('0');
    if digits.is_empty() || !is_canonical || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    // A number too long to read is a bit past the last one that is joined.
    Some(digits.parse().unwrap_or(u32::MAX))
}

/// The measurements of a result that is kept bit by bit.
// `'a`: the values are borrowed from `result`, not copied.
fn get_bit_values<'a>(label: &str, result: &'a AcquisitionResult) -> Result<&'a [f64]> {
    let AcquisitionValues::Thresholded(values) = &result.values else {
        return Err(get_input_error(format!(
            "'{label}' is not a bit: it is measured with the protocol {}, not with \
             ThresholdedIQIntegration",
            result.protocol.get_name()
        )));
    };
    if result.bin_mode != BinMode::Append {
        return Err(get_input_error(format!(
            "'{label}' is averaged over the repetitions: a bit is kept for every repetition"
        )));
    }
    Ok(values)
}

/// Sets bit `index` of each repetition's number where the bit was measured as 1.
fn set_bit(numbers: &mut [u64], index: u32, label: &str, values: &[f64]) -> Result<()> {
    let repetitions = numbers.len();
    // As many values for each repetition; the last of them is what the bit ends as.
    if values.is_empty() || repetitions == 0 || !values.len().is_multiple_of(repetitions) {
        return Err(get_input_error(format!(
            "'{label}' has {} values for {repetitions} repetitions",
            values.len()
        )));
    }
    let per_repetition = values.len() / repetitions;
    for (repetition, number) in numbers.iter_mut().enumerate() {
        let value = values[(repetition + 1) * per_repetition - 1];
        if value == 1.0 {
            *number |= 1 << index;
        } else if value != 0.0 {
            return Err(get_input_error(format!(
                "'{label}' is {value} in repetition {repetition}, not 0 or 1: was it \
                 acquired?"
            )));
        }
    }
    Ok(())
}

impl Cluster {
    /// Fetches what a run of the instructions measured, by acquisition label. Call it after
    /// [`Cluster::wait_done`].
    pub fn get_results(
        &mut self,
        instructions: &ClusterInstructions,
    ) -> Result<BTreeMap<String, AcquisitionResult>> {
        let mut results = BTreeMap::new();
        for (slot, module) in &instructions.modules {
            for (index, sequencer) in &module.sequencers {
                if sequencer.acq_hardware_mapping.is_empty() {
                    continue;
                }
                let acquired = self.get_acquisitions(*slot, *index)?;
                // A QTM keeps what the scope of a channel recorded with the channel.
                let is_timetag = module.instrument_type == ModuleType::Qtm;
                let scope = if is_timetag && records_scope(sequencer) {
                    Some(self.get_io_channel_scope_data(*slot, *index)?)
                } else {
                    None
                };
                let source = Source {
                    acquired: &acquired,
                    is_timetag,
                    scope: scope.as_ref(),
                };
                add_results(&mut results, sequencer, &source, instructions.repetitions)?;
            }
        }
        Ok(results)
    }
}

/// What a sequencer acquired, and what the scope of its channel recorded if it is of a QTM.
/// It borrows both rather than copying them: `'a` says it cannot outlive them.
struct Source<'a> {
    acquired: &'a BTreeMap<String, Acquisition>,
    is_timetag: bool,
    scope: Option<&'a serde_json::Value>,
}

/// Whether a sequencer acquires anything that is read from the scope.
fn records_scope(sequencer: &SequencerInstructions) -> bool {
    sequencer.acq_hardware_mapping.iter().any(|mapping| {
        matches!(
            mapping.protocol,
            AcquisitionProtocol::Trace | AcquisitionProtocol::TimetagTrace
        )
    })
}

/// Adds the results of one sequencer's labels, from what the sequencer acquired.
fn add_results(
    results: &mut BTreeMap<String, AcquisitionResult>,
    sequencer: &SequencerInstructions,
    source: &Source,
    repetitions: u32,
) -> Result<()> {
    for label in get_labels(&sequencer.acq_hardware_mapping) {
        let mappings: Vec<&AcquisitionMapping> = sequencer
            .acq_hardware_mapping
            .iter()
            .filter(|mapping| mapping.acq_label == label)
            .collect();
        let result = get_result(&mappings, &sequencer.settings, source, repetitions)?;
        results.insert(label.to_owned(), result);
    }
    Ok(())
}

/// Each label of the mappings once, in the order they first come.
fn get_labels(mappings: &[AcquisitionMapping]) -> Vec<&str> {
    let mut labels: Vec<&str> = Vec::new();
    for mapping in mappings {
        if !labels.contains(&mapping.acq_label.as_str()) {
            labels.push(&mapping.acq_label);
        }
    }
    labels
}

/// The result of one label, whose acquisitions are `mappings`.
fn get_result(
    mappings: &[&AcquisitionMapping],
    settings: &SequencerSettings,
    source: &Source,
    repetitions: u32,
) -> Result<AcquisitionResult> {
    let first = mappings[0];
    let stored_repetitions = match first.bin_mode {
        BinMode::Append => repetitions,
        BinMode::Average | BinMode::Distribution => 1,
    };
    // A sequencer integrates over one length, and records a trace of that length.
    let length = settings.integration_length_acq.unwrap_or(0);
    let acquired = source.acquired;
    let values = match (first.protocol, first.bin_mode) {
        (AcquisitionProtocol::Trace, _) if source.is_timetag => {
            let timetag = settings.timetag.as_ref();
            let length = timetag.and_then(|timetag| timetag.trace_acq_duration);
            get_digital_trace(source.scope, length.unwrap_or(0))?
        }
        (AcquisitionProtocol::Trace, _) => get_trace(get_acquisition(acquired, first)?, length),
        (AcquisitionProtocol::TimetagTrace, _) => {
            get_time_traces(acquired, mappings, source.scope, repetitions)?
        }
        (AcquisitionProtocol::Timetag, _) => get_times(acquired, mappings, stored_repetitions)?,
        (_, BinMode::Distribution) => get_distribution(get_acquisition(acquired, first)?),
        (AcquisitionProtocol::TriggerCount | AcquisitionProtocol::ThresholdedTriggerCount, _) => {
            // A QTM averages the counts of the repetitions; a QRM adds them up.
            let averaged_repetitions = match (source.is_timetag, first.bin_mode) {
                (false, _) => None,
                (true, BinMode::Append) => Some(1),
                (true, _) => Some(repetitions),
            };
            get_counts(acquired, mappings, stored_repetitions, averaged_repetitions)?
        }
        _ => get_binned_values(acquired, mappings, stored_repetitions, length)?,
    };
    Ok(AcquisitionResult {
        protocol: first.protocol,
        bin_mode: first.bin_mode,
        repetitions: stored_repetitions,
        values,
    })
}

/// The points in the IQ plane, or the thresholded bits, of each acquisition.
fn get_binned_values(
    acquired: &BTreeMap<String, Acquisition>,
    mappings: &[&AcquisitionMapping],
    repetitions: u32,
    integration_length: u32,
) -> Result<AcquisitionValues> {
    let is_thresholded = mappings[0].protocol == AcquisitionProtocol::ThresholdedIqIntegration;
    let mut points = Vec::new();
    let mut thresholded = Vec::new();
    for repetition in 0..repetitions {
        for mapping in mappings {
            let (bins, bin) = get_bin(acquired, mapping, repetition)?;
            if is_thresholded {
                thresholded.push(get_or_nan(&bins.threshold, bin));
                continue;
            }
            let point = Complex64::new(
                get_or_nan(&bins.integration.path0, bin),
                get_or_nan(&bins.integration.path1, bin),
            );
            // An integration against weights is already scaled by them.
            let divisor = match mapping.protocol {
                AcquisitionProtocol::SsbIntegrationComplex => f64::from(integration_length),
                _ => 1.0,
            };
            points.push(point / divisor);
        }
    }
    Ok(if is_thresholded {
        AcquisitionValues::Thresholded(thresholded)
    } else {
        AcquisitionValues::Iq(points)
    })
}

/// The triggers each acquisition counted, which a QRM keeps where an integration has how many
/// times it was averaged. A thresholded count is 1 if the count is on the side of its
/// threshold that its condition names.
///
/// `averaged_repetitions` is for a QTM, which keeps the count where an integration has the
/// input of a path: how many repetitions a bin is the mean of.
fn get_counts(
    acquired: &BTreeMap<String, Acquisition>,
    mappings: &[&AcquisitionMapping],
    repetitions: u32,
    averaged_repetitions: Option<u32>,
) -> Result<AcquisitionValues> {
    let mut values = Vec::new();
    for repetition in 0..repetitions {
        for mapping in mappings {
            let (bins, bin) = get_bin(acquired, mapping, repetition)?;
            let count = get_count(bins, bin, averaged_repetitions);
            values.push(get_count_value(count, mapping.count_threshold));
        }
    }
    Ok(if mappings[0].count_threshold.is_some() {
        AcquisitionValues::Thresholded(values)
    } else {
        AcquisitionValues::Counts(values)
    })
}

/// The triggers a bin counted, if it has a count. See [`get_counts`].
fn get_count(bins: &Bins, bin: usize, averaged_repetitions: Option<u32>) -> Option<u32> {
    let Some(repetitions) = averaged_repetitions else {
        return bins.avg_cnt.get(bin).copied();
    };
    let mean = bins.integration.path0.get(bin)?;
    if !mean.is_finite() {
        return None;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A count.
    let count = (mean * f64::from(repetitions)).round().max(0.0) as u32;
    Some(count)
}

/// A count as a value: itself, or if it has a threshold, 0 or 1. NaN for no count.
fn get_count_value(count: Option<u32>, threshold: Option<CountThreshold>) -> f64 {
    match (count, threshold) {
        (None, _) => f64::NAN,
        (Some(count), None) => f64::from(count),
        (Some(count), Some(threshold)) => {
            let is_reached = count >= threshold.threshold;
            let is_one = match threshold.condition {
                TriggerCondition::GreaterThanEqualTo => is_reached,
                TriggerCondition::LessThan => !is_reached,
            };
            f64::from(u8::from(is_one))
        }
    }
}

/// The time of each acquisition's time tag, in nanoseconds.
fn get_times(
    acquired: &BTreeMap<String, Acquisition>,
    mappings: &[&AcquisitionMapping],
    repetitions: u32,
) -> Result<AcquisitionValues> {
    let mut values = Vec::new();
    for repetition in 0..repetitions {
        for mapping in mappings {
            let (bins, bin) = get_bin(acquired, mapping, repetition)?;
            let time = get_or_nan(&bins.integration.path1, bin);
            values.push(time / TIME_STEPS_PER_NANOSECOND);
        }
    }
    Ok(AcquisitionValues::Times(values))
}

/// The level of the input each nanosecond, for the first `length` of them: a 0 or a 1, as the
/// real part of a point.
fn get_digital_trace(scope: Option<&serde_json::Value>, length: u32) -> Result<AcquisitionValues> {
    let what = "a list of levels";
    let Some(samples) = scope.and_then(serde_json::Value::as_array) else {
        return Err(get_scope_error(what));
    };
    let mut levels = Vec::new();
    for sample in samples.iter().take(length as usize) {
        let Some(level) = sample.as_f64() else {
            return Err(get_scope_error(what));
        };
        levels.push(Complex64::new(level, 0.0));
    }
    Ok(AcquisitionValues::Iq(levels))
}

/// The times of the triggers of each window, repetition by repetition. The bin of a window has
/// the time of its first trigger, which the others are counted from.
fn get_time_traces(
    acquired: &BTreeMap<String, Acquisition>,
    mappings: &[&AcquisitionMapping],
    scope: Option<&serde_json::Value>,
    repetitions: u32,
) -> Result<AcquisitionValues> {
    let mut windows = read_windows(scope)?.into_iter();
    let mut traces = Vec::new();
    for repetition in 0..repetitions {
        for mapping in mappings {
            let (bins, bin) = get_bin(acquired, mapping, repetition)?;
            let first = get_or_nan(&bins.integration.path1, bin);
            // A window the scope has nothing of had no trigger, or was not recorded.
            let times = windows.next().unwrap_or_default();
            let start = times.first().copied().unwrap_or_default();
            let get_time = |time: &f64| (first + time - start) / TIME_STEPS_PER_NANOSECOND;
            traces.push(times.iter().map(get_time).collect());
        }
    }
    Ok(AcquisitionValues::TimeTraces(traces))
}

/// The times of the triggers in each window the scope recorded. The scope lists the windows in
/// the order they were open: `OPEN`, a time for each trigger, `CLOSE`.
fn read_windows(scope: Option<&serde_json::Value>) -> Result<Vec<Vec<f64>>> {
    let what = "a list of events, each a kind and a time";
    let Some(events) = scope.and_then(serde_json::Value::as_array) else {
        return Err(get_scope_error(what));
    };
    let mut windows: Vec<Vec<f64>> = Vec::new();
    for event in events {
        let kind = event.get(0).and_then(serde_json::Value::as_str);
        let time = event.get(1).and_then(serde_json::Value::as_f64);
        match (kind, time, windows.last_mut()) {
            (Some("OPEN"), _, _) => windows.push(Vec::new()),
            (Some("CLOSE"), _, _) => {}
            (Some(_), Some(time), Some(window)) => window.push(time),
            _ => return Err(get_scope_error(what)),
        }
    }
    Ok(windows)
}

/// How many repetitions counted each number of triggers. Bin `k` of the sequencer holds how
/// many counted more than `k`.
fn get_distribution(acquisition: &Acquisition) -> AcquisitionValues {
    let reached = &acquisition.acquisition.bins.avg_cnt;
    let mut counts = Vec::new();
    let mut occurrences = Vec::new();
    for (bin, at_least) in (1_u32..).zip(reached) {
        let more = reached.get(bin as usize).copied().unwrap_or(0);
        if *at_least > more {
            counts.push(bin);
            occurrences.push(at_least - more);
        }
    }
    AcquisitionValues::Distribution {
        counts,
        occurrences,
    }
}

/// The first `length` samples of the scope, one per nanosecond.
fn get_trace(acquisition: &Acquisition, length: u32) -> AcquisitionValues {
    let scope = &acquisition.acquisition.scope;
    let paths = scope.path0.data.iter().zip(&scope.path1.data);
    let samples = paths.take(length as usize);
    let points = samples.map(|(path0, path1)| Complex64::new(*path0, *path1));
    AcquisitionValues::Iq(points.collect())
}

/// The bins of the acquisition a mapping is in, and which of them it has in a repetition.
// `'a`: the bins are borrowed from `acquired`.
fn get_bin<'a>(
    acquired: &'a BTreeMap<String, Acquisition>,
    mapping: &AcquisitionMapping,
    repetition: u32,
) -> Result<(&'a Bins, usize)> {
    let bins = &get_acquisition(acquired, mapping)?.acquisition.bins;
    let bin = (mapping.qblox_acq_bin + repetition * mapping.bins_per_repetition) as usize;
    Ok((bins, bin))
}

/// The acquisition that a mapping names. Fails if the sequencer has none of that number.
// `'a`: the acquisition is borrowed from `acquired`.
fn get_acquisition<'a>(
    acquired: &'a BTreeMap<String, Acquisition>,
    mapping: &AcquisitionMapping,
) -> Result<&'a Acquisition> {
    let name = mapping.qblox_acq_index.to_string();
    acquired.get(&name).ok_or_else(|| {
        Error::new(
            ErrorKind::Protocol,
            format!(
                "the sequencer has no acquisition '{name}', which holds '{}'; were the \
                 instructions prepared?",
                mapping.acq_label
            ),
        )
    })
}

/// The value at an index, or NaN past the end.
fn get_or_nan(values: &[f64], index: usize) -> f64 {
    values.get(index).copied().unwrap_or(f64::NAN)
}

/// An `InvalidInput` error.
fn get_input_error(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}

fn get_scope_error(what: &str) -> Error {
    Error::new(
        ErrorKind::Protocol,
        format!("what the scope of a channel of a QTM recorded is not {what}"),
    )
}

fn serialize_points<S: Serializer>(
    points: &[Complex64],
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    serializer.collect_seq(points.iter().map(|point| [point.re, point.im]))
}

#[cfg(test)]
mod tests;
