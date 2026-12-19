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

//! What a run measured, by acquisition label: raw bins and traces turned into values, as
//! qblox-scheduler's instrument coordinator turns them.

use std::collections::BTreeMap;

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_schedule::Complex64;
use rfqontrol_schedule::TriggerCondition;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::compile::{
    AcquisitionMapping, AcquisitionProtocol, BinMode, ClusterInstructions, SequencerInstructions,
};
use crate::config::ModuleType;
use crate::transport::{Acquisition, Cluster};

/// The most bits of a register that are joined into one number.
pub const MAX_REGISTER_BITS: u32 = 64;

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

impl<'de> Deserialize<'de> for AcquisitionResult {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let result = JsonResult::deserialize(deserializer)?;
        let get = |value: Option<f64>| value.unwrap_or(f64::NAN);
        let values = match result.values {
            JsonValues::Distribution {
                counts,
                occurrences,
            } => AcquisitionValues::Distribution {
                counts,
                occurrences,
            },
            // A list with nothing in it is of what the protocol has.
            JsonValues::Numbers(values) => {
                let values: Vec<f64> = values.into_iter().map(get).collect();
                match result.protocol {
                    AcquisitionProtocol::TriggerCount => AcquisitionValues::Counts(values),
                    AcquisitionProtocol::Timetag => AcquisitionValues::Times(values),
                    AcquisitionProtocol::TimetagTrace => AcquisitionValues::TimeTraces(Vec::new()),
                    AcquisitionProtocol::ThresholdedIqIntegration
                    | AcquisitionProtocol::ThresholdedTriggerCount => {
                        AcquisitionValues::Thresholded(values)
                    }
                    _ if values.is_empty() => AcquisitionValues::Iq(Vec::new()),
                    _ => AcquisitionValues::Thresholded(values),
                }
            }
            JsonValues::Lists(lists) if result.protocol == AcquisitionProtocol::TimetagTrace => {
                let get_times = |times: Vec<Option<f64>>| times.into_iter().map(get).collect();
                AcquisitionValues::TimeTraces(lists.into_iter().map(get_times).collect())
            }
            JsonValues::Lists(points) => {
                let mut values = Vec::with_capacity(points.len());
                for point in points {
                    let [real, imaginary] = point.as_slice() else {
                        return Err(D::Error::custom(
                            "a point in the IQ plane is two numbers, [I, Q]",
                        ));
                    };
                    values.push(Complex64::new(get(*real), get(*imaginary)));
                }
                AcquisitionValues::Iq(values)
            }
        };
        Ok(Self {
            protocol: result.protocol,
            bin_mode: result.bin_mode,
            repetitions: result.repetitions,
            values,
        })
    }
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
    let get_error = |message: String| Error::new(ErrorKind::InvalidInput, message);
    let mut bits = Vec::new();
    for (label, result) in results {
        let Some(index) = get_bit_index(label, register) else {
            continue;
        };
        if index >= MAX_REGISTER_BITS {
            return Err(get_error(format!(
                "'{label}' is past bit {} of '{register}': at most {MAX_REGISTER_BITS} bits are \
                 joined into one number",
                MAX_REGISTER_BITS - 1
            )));
        }
        bits.push((index, label, result));
    }
    let Some((_, first_label, first)) = bits.first() else {
        return Err(get_error(format!(
            "the results have no bit of '{register}': a bit is the result '{register}' or \
             '{register}[0]', '{register}[1]' and so on"
        )));
    };
    let repetitions = first.repetitions as usize;
    let mut numbers = vec![0_u64; repetitions];
    for (index, label, result) in &bits {
        let AcquisitionValues::Thresholded(values) = &result.values else {
            return Err(get_error(format!(
                "'{label}' is not a bit: it is measured with the protocol {}, not with \
                 ThresholdedIQIntegration",
                result.protocol.get_name()
            )));
        };
        if result.bin_mode != BinMode::Append {
            return Err(get_error(format!(
                "'{label}' is averaged over the repetitions: a bit is kept for every repetition"
            )));
        }
        if result.repetitions as usize != repetitions {
            return Err(get_error(format!(
                "'{label}' has {} repetitions and '{first_label}' has {repetitions}",
                result.repetitions
            )));
        }
        // As many values for each repetition; the last of them is what the bit ends as.
        if values.is_empty() || repetitions == 0 || values.len() % repetitions != 0 {
            return Err(get_error(format!(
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
                return Err(get_error(format!(
                    "'{label}' is {value} in repetition {repetition}, not 0 or 1: was it \
                     acquired?"
                )));
            }
        }
    }
    Ok(numbers)
}

/// Which bit of the register a label is: 0 for the register's own name.
fn get_bit_index(label: &str, register: &str) -> Option<u32> {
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
                let has_scope = sequencer.acq_hardware_mapping.iter().any(|mapping| {
                    matches!(
                        mapping.protocol,
                        AcquisitionProtocol::Trace | AcquisitionProtocol::TimetagTrace
                    )
                });
                let scope = match is_timetag && has_scope {
                    true => Some(self.get_io_channel_scope_data(*slot, *index)?),
                    false => None,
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
struct Source<'a> {
    acquired: &'a BTreeMap<String, Acquisition>,
    is_timetag: bool,
    scope: Option<&'a serde_json::Value>,
}

/// Adds the results of one sequencer's labels, from what the sequencer acquired.
fn add_results(
    results: &mut BTreeMap<String, AcquisitionResult>,
    sequencer: &SequencerInstructions,
    source: &Source,
    repetitions: u32,
) -> Result<()> {
    let acquired = source.acquired;
    let timetag = sequencer.settings.timetag.as_ref();
    let mut labels: Vec<&str> = Vec::new();
    for mapping in &sequencer.acq_hardware_mapping {
        if !labels.contains(&mapping.acq_label.as_str()) {
            labels.push(&mapping.acq_label);
        }
    }
    // A sequencer integrates over one length, and records a trace of that length.
    let length = sequencer.settings.integration_length_acq.unwrap_or(0);
    for label in labels {
        let mappings: Vec<&AcquisitionMapping> = sequencer
            .acq_hardware_mapping
            .iter()
            .filter(|mapping| mapping.acq_label == label)
            .collect();
        let first = mappings[0];
        let stored_repetitions = match first.bin_mode {
            BinMode::Append => repetitions,
            BinMode::Average | BinMode::Distribution => 1,
        };
        let values = match (first.protocol, first.bin_mode) {
            (AcquisitionProtocol::Trace, _) if source.is_timetag => {
                let length = timetag.and_then(|timetag| timetag.trace_acq_duration);
                get_digital_trace(source.scope, length.unwrap_or(0))?
            }
            (AcquisitionProtocol::Trace, _) => get_trace(get_acquisition(acquired, first)?, length),
            (AcquisitionProtocol::TimetagTrace, _) => {
                get_time_traces(acquired, &mappings, source.scope, repetitions)?
            }
            (AcquisitionProtocol::Timetag, _) => {
                get_times(acquired, &mappings, stored_repetitions)?
            }
            (_, BinMode::Distribution) => get_distribution(get_acquisition(acquired, first)?),
            (
                AcquisitionProtocol::TriggerCount | AcquisitionProtocol::ThresholdedTriggerCount,
                _,
            ) => {
                // A QTM averages the counts of the repetitions; a QRM adds them up.
                let total = match (source.is_timetag, first.bin_mode) {
                    (false, _) => None,
                    (true, BinMode::Append) => Some(1),
                    (true, _) => Some(repetitions),
                };
                get_counts(acquired, &mappings, stored_repetitions, total)?
            }
            _ => get_binned_values(acquired, &mappings, stored_repetitions, length)?,
        };
        results.insert(
            label.to_owned(),
            AcquisitionResult {
                protocol: first.protocol,
                bin_mode: first.bin_mode,
                repetitions: stored_repetitions,
                values,
            },
        );
    }
    Ok(())
}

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
            let bins = &get_acquisition(acquired, mapping)?.acquisition.bins;
            let bin = (mapping.qblox_acq_bin + repetition * mapping.bins_per_repetition) as usize;
            let get_bin = |values: &[f64]| values.get(bin).copied().unwrap_or(f64::NAN);
            if is_thresholded {
                thresholded.push(get_bin(&bins.threshold));
                continue;
            }
            let point = Complex64::new(
                get_bin(&bins.integration.path0),
                get_bin(&bins.integration.path1),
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
/// `averaged` is for a QTM, which keeps the count where an integration has the input of a
/// path: how many repetitions a bin is the mean of.
fn get_counts(
    acquired: &BTreeMap<String, Acquisition>,
    mappings: &[&AcquisitionMapping],
    repetitions: u32,
    averaged: Option<u32>,
) -> Result<AcquisitionValues> {
    let mut values = Vec::new();
    for repetition in 0..repetitions {
        for mapping in mappings {
            let bins = &get_acquisition(acquired, mapping)?.acquisition.bins;
            let bin = (mapping.qblox_acq_bin + repetition * mapping.bins_per_repetition) as usize;
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A count.
            let count = match averaged {
                None => bins.avg_cnt.get(bin).copied(),
                Some(repetitions) => bins
                    .integration
                    .path0
                    .get(bin)
                    .filter(|mean| mean.is_finite())
                    .map(|mean| (mean * f64::from(repetitions)).round().max(0.0) as u32),
            };
            values.push(match (count, mapping.count_threshold) {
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
            });
        }
    }
    Ok(if mappings[0].count_threshold.is_some() {
        AcquisitionValues::Thresholded(values)
    } else {
        AcquisitionValues::Counts(values)
    })
}

/// A time of a QTM is a whole number of these in a nanosecond.
const TIME_STEPS_PER_NANOSECOND: f64 = 2048.0;

/// The time of each acquisition's time tag, in nanoseconds.
fn get_times(
    acquired: &BTreeMap<String, Acquisition>,
    mappings: &[&AcquisitionMapping],
    repetitions: u32,
) -> Result<AcquisitionValues> {
    let mut values = Vec::new();
    for repetition in 0..repetitions {
        for mapping in mappings {
            let bins = &get_acquisition(acquired, mapping)?.acquisition.bins;
            let bin = (mapping.qblox_acq_bin + repetition * mapping.bins_per_repetition) as usize;
            let time = bins.integration.path1.get(bin).copied();
            values.push(time.unwrap_or(f64::NAN) / TIME_STEPS_PER_NANOSECOND);
        }
    }
    Ok(AcquisitionValues::Times(values))
}

fn get_scope_error(what: &str) -> Error {
    Error::new(
        ErrorKind::Protocol,
        format!("what the scope of a channel of a QTM recorded is not {what}"),
    )
}

/// The level of the input each nanosecond, for the first `length` of them: a 0 or a 1, as the
/// real part of a point.
fn get_digital_trace(scope: Option<&serde_json::Value>, length: u32) -> Result<AcquisitionValues> {
    let samples = scope
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| get_scope_error("a list of levels"))?;
    let mut levels = Vec::new();
    for sample in samples.iter().take(length as usize) {
        let level = sample
            .as_f64()
            .ok_or_else(|| get_scope_error("a list of levels"))?;
        levels.push(Complex64::new(level, 0.0));
    }
    Ok(AcquisitionValues::Iq(levels))
}

/// The times of the triggers of each window, repetition by repetition. The scope lists the
/// windows in the order they were open: `OPEN`, a time for each trigger, `CLOSE`. The bin of a
/// window has the time of its first trigger, which the others are counted from.
fn get_time_traces(
    acquired: &BTreeMap<String, Acquisition>,
    mappings: &[&AcquisitionMapping],
    scope: Option<&serde_json::Value>,
    repetitions: u32,
) -> Result<AcquisitionValues> {
    let what = "a list of events, each a kind and a time";
    let events = scope
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| get_scope_error(what))?;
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
    let mut traces = Vec::new();
    let mut windows = windows.into_iter();
    for repetition in 0..repetitions {
        for mapping in mappings {
            let bins = &get_acquisition(acquired, mapping)?.acquisition.bins;
            let bin = (mapping.qblox_acq_bin + repetition * mapping.bins_per_repetition) as usize;
            let first = bins.integration.path1.get(bin).copied().unwrap_or(f64::NAN);
            // A window the scope has nothing of had no trigger, or was not recorded.
            let times = windows.next().unwrap_or_default();
            let start = times.first().copied().unwrap_or_default();
            let get_time = |time: &f64| (first + time - start) / TIME_STEPS_PER_NANOSECOND;
            traces.push(times.iter().map(get_time).collect());
        }
    }
    Ok(AcquisitionValues::TimeTraces(traces))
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
    AcquisitionValues::Iq(
        scope
            .path0
            .data
            .iter()
            .zip(&scope.path1.data)
            .take(length as usize)
            .map(|(path0, path1)| Complex64::new(*path0, *path1))
            .collect(),
    )
}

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

fn serialize_points<S: Serializer>(
    points: &[Complex64],
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    serializer.collect_seq(points.iter().map(|point| [point.re, point.im]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_bit(values: &[f64], repetitions: u32) -> AcquisitionResult {
        AcquisitionResult {
            protocol: AcquisitionProtocol::ThresholdedIqIntegration,
            bin_mode: BinMode::Append,
            repetitions,
            values: AcquisitionValues::Thresholded(values.to_vec()),
        }
    }

    fn get_bits(bits: &[(&str, &[f64])], repetitions: u32) -> BTreeMap<String, AcquisitionResult> {
        let get =
            |(label, values): &(&str, &[f64])| ((*label).to_owned(), get_bit(values, repetitions));
        bits.iter().map(get).collect()
    }

    #[test]
    fn the_bits_of_a_register_are_one_number_for_each_repetition() {
        let results = get_bits(
            &[
                ("c[0]", &[1.0, 0.0, 1.0, 0.0]),
                ("c[1]", &[0.0, 1.0, 1.0, 0.0]),
                // Bit 2 is not measured into, and bit 10 comes after bit 3 by name.
                ("c[3]", &[0.0, 0.0, 1.0, 0.0]),
                ("c[10]", &[1.0, 0.0, 0.0, 0.0]),
                // Of other registers.
                ("cc[0]", &[1.0, 1.0, 1.0, 1.0]),
                ("d", &[0.0, 1.0, 1.0, 1.0]),
            ],
            4,
        );

        assert_eq!(join_bits(&results, "c").unwrap(), [1025, 2, 11, 0]);
        assert_eq!(join_bits(&results, "cc").unwrap(), [1, 1, 1, 1]);
    }

    #[test]
    fn a_bit_alone_is_a_register_of_one_bit() {
        let results = get_bits(&[("flag", &[0.0, 1.0, 1.0])], 3);

        assert_eq!(join_bits(&results, "flag").unwrap(), [0, 1, 1]);
    }

    #[test]
    fn a_bit_that_is_measured_into_twice_is_what_it_was_last_measured_as() {
        let results = get_bits(
            &[
                ("c[0]", &[1.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
                ("c[1]", &[1.0, 0.0, 1.0]),
            ],
            3,
        );

        assert_eq!(join_bits(&results, "c").unwrap(), [2, 1, 3]);
    }

    #[test]
    fn the_last_bit_that_is_joined_is_the_64th() {
        let results = get_bits(&[("c[63]", &[1.0]), ("c[0]", &[1.0])], 1);
        assert_eq!(join_bits(&results, "c").unwrap(), [(1 << 63) + 1]);

        for label in ["c[64]", "c[99999999999999999999]"] {
            let results = get_bits(&[(label, &[1.0])], 1);
            let error = join_bits(&results, "c").unwrap_err();
            assert_eq!(error.kind, ErrorKind::InvalidInput);
            assert_eq!(
                error.message,
                format!(
                    "'{label}' is past bit 63 of 'c': at most 64 bits are joined into one number"
                )
            );
        }
    }

    #[test]
    fn what_is_not_the_bits_of_a_register_is_not_joined() {
        let mut results = get_bits(&[("c[0]", &[1.0, 0.0]), ("c[1]", &[0.0, 1.0])], 2);
        let get_message = |results: &BTreeMap<String, AcquisitionResult>, register: &str| {
            let error = join_bits(results, register).unwrap_err();
            assert_eq!(error.kind, ErrorKind::InvalidInput);
            error.message.clone()
        };

        // Labels that are not a bit of the register by name: no leading zero, sign or space.
        for register in ["d", "c[0", "", "c[", "C"] {
            assert!(
                get_message(&results, register)
                    .starts_with(&format!("the results have no bit of '{register}'")),
                "{register}"
            );
        }
        for label in ["c[01]", "c[+1]", "c[ 1]", "c[]", "c[1]x", "c[1][2]", "c.1"] {
            let mut results = results.clone();
            results.insert(label.to_owned(), get_bit(&[1.0, 1.0], 2));
            assert_eq!(join_bits(&results, "c").unwrap(), [1, 2], "{label}");
        }

        results.insert("c[2]".to_owned(), get_bit(&[1.0, f64::NAN], 2));
        assert_eq!(
            get_message(&results, "c"),
            "'c[2]' is NaN in repetition 1, not 0 or 1: was it acquired?"
        );
        results.insert("c[2]".to_owned(), get_bit(&[1.0, 0.0, 1.0], 3));
        assert_eq!(
            get_message(&results, "c"),
            "'c[2]' has 3 repetitions and 'c[0]' has 2"
        );
        results.insert("c[2]".to_owned(), get_bit(&[1.0, 0.0, 1.0], 2));
        assert_eq!(
            get_message(&results, "c"),
            "'c[2]' has 3 values for 2 repetitions"
        );
        let mut averaged = get_bit(&[0.5], 1);
        averaged.bin_mode = BinMode::Average;
        results.insert("c[2]".to_owned(), averaged);
        assert_eq!(
            get_message(&results, "c"),
            "'c[2]' is averaged over the repetitions: a bit is kept for every repetition"
        );
        results.insert(
            "c[2]".to_owned(),
            AcquisitionResult {
                protocol: AcquisitionProtocol::SsbIntegrationComplex,
                bin_mode: BinMode::Append,
                repetitions: 2,
                values: AcquisitionValues::Iq(vec![Complex64::new(1.0, 0.0); 2]),
            },
        );
        assert_eq!(
            get_message(&results, "c"),
            "'c[2]' is not a bit: it is measured with the protocol SSBIntegrationComplex, not \
             with ThresholdedIQIntegration"
        );
    }

    #[test]
    fn times_are_read_back_from_their_json_by_their_protocol() {
        let get_result = |protocol, values| AcquisitionResult {
            protocol,
            bin_mode: BinMode::Append,
            repetitions: 2,
            values,
        };
        let results = BTreeMap::from([
            (
                "none",
                get_result(
                    AcquisitionProtocol::SsbIntegrationComplex,
                    AcquisitionValues::Iq(Vec::new()),
                ),
            ),
            (
                "no traces",
                get_result(
                    AcquisitionProtocol::TimetagTrace,
                    AcquisitionValues::TimeTraces(Vec::new()),
                ),
            ),
            (
                "times",
                get_result(
                    AcquisitionProtocol::Timetag,
                    AcquisitionValues::Times(vec![12.5, -1.0]),
                ),
            ),
            (
                "traces",
                get_result(
                    AcquisitionProtocol::TimetagTrace,
                    AcquisitionValues::TimeTraces(vec![vec![1.0, 2.5, 4.0], vec![]]),
                ),
            ),
        ]);

        let json = serde_json::to_string(&results).unwrap();
        let read: BTreeMap<&str, AcquisitionResult> = serde_json::from_str(&json).unwrap();

        assert_eq!(read, results);
        assert!(json.contains(r#""values":[[1.0,2.5,4.0],[]]"#), "{json}");

        // A point in the IQ plane is two numbers.
        let error = serde_json::from_str::<AcquisitionResult>(
            r#"{"protocol": "Trace", "bin_mode": "average", "repetitions": 1, "values": [[1, 2, 3]]}"#,
        )
        .unwrap_err();
        assert!(error.to_string().contains("[I, Q]"), "{error}");
    }

    #[test]
    fn results_are_read_back_from_their_json() {
        let mut results = get_bits(&[("c[0]", &[1.0, f64::NAN]), ("c[1]", &[])], 2);
        results.insert(
            "iq".to_owned(),
            AcquisitionResult {
                protocol: AcquisitionProtocol::Trace,
                bin_mode: BinMode::Average,
                repetitions: 1,
                values: AcquisitionValues::Iq(vec![
                    Complex64::new(0.25, -0.5),
                    Complex64::new(f64::NAN, 1.0),
                ]),
            },
        );

        let json = serde_json::to_string(&results).unwrap();
        let read: BTreeMap<String, AcquisitionResult> = serde_json::from_str(&json).unwrap();

        assert_eq!(serde_json::to_string(&read).unwrap(), json);
        assert!(json.contains(r#""values":[1.0,null]"#), "{json}");
        assert!(
            json.contains(r#""values":[[0.25,-0.5],[null,1.0]]"#),
            "{json}"
        );
    }
    use crate::compile::compile;
    use crate::config::HardwareConfig;
    use crate::transport::{AcquisitionData, Bins, Integration, Scope, ScopePath};
    use rfqontrol_schedule::TimedSchedule;

    const SLOT: u32 = 4;

    /// Compiles acquisitions on one readout sequencer, and returns its instructions.
    fn compile_readout(operations: &str, repetitions: u32) -> SequencerInstructions {
        let schedule = TimedSchedule::from_json(&format!(
            r#"{{"repetitions": {repetitions}, "clocks": {{"q0.ro": 3e7}}, "operations": [{operations}]}}"#
        ))
        .unwrap();
        let config = HardwareConfig::from_json(&format!(
            r#"{{
                "hardware_description": {{"cluster0": {{"instrument_type": "Cluster", "ref": "internal",
                    "modules": {{"{SLOT}": {{"instrument_type": "QRM"}}}}}}}},
                "hardware_options": {{}},
                "connectivity": {{"graph": [
                    ["cluster0.module{SLOT}.complex_output_0", "q0:res"],
                    ["cluster0.module{SLOT}.complex_input_0", "q0:res"]]}}
            }}"#
        ))
        .unwrap();
        let mut compiled = compile(&schedule, &config).unwrap();
        let cluster = compiled.clusters.remove("cluster0").unwrap();
        assert_eq!(cluster.repetitions, repetitions);
        cluster.modules[&SLOT].sequencers[&0].clone()
    }

    fn get_integration(label: &str, time: f64, extra: &str) -> String {
        format!(
            r#"{{"time": {time}, "name": "IQIntegration", "duration": 1e-6, "acq_label": "{label}",
                "port": "q0:res", "clock": "q0.ro"{extra}}}"#
        )
    }

    /// An acquisition whose bin `n` integrated to `n + 1` on path 0 and `-(n + 1)` on path 1,
    /// with a threshold of `n` modulo 2, and whose scope recorded a ramp.
    fn get_acquired(bin_count: u32) -> BTreeMap<String, Acquisition> {
        let numbers: Vec<f64> = (1..=bin_count).map(f64::from).collect();
        let get_path = |sign: f64| ScopePath {
            data: (0..2000)
                .map(|sample| sign * f64::from(sample) / 2000.0)
                .collect(),
            is_out_of_range: false,
            avg_cnt: 1,
        };
        let get_acquisition = |index| Acquisition {
            index,
            acquisition: AcquisitionData {
                scope: Scope {
                    path0: get_path(1.0),
                    path1: get_path(-1.0),
                },
                bins: Bins {
                    integration: Integration {
                        path0: numbers.clone(),
                        path1: numbers.iter().map(|number| -number).collect(),
                    },
                    threshold: (0..bin_count).map(|bin| f64::from(bin % 2)).collect(),
                    avg_cnt: vec![1; bin_count as usize],
                },
            },
        };
        BTreeMap::from([
            ("0".to_owned(), get_acquisition(0)),
            ("1".to_owned(), get_acquisition(1)),
        ])
    }

    /// Compiles counts of triggers on a real input, and returns the sequencer's instructions.
    fn compile_counts(operations: &str, repetitions: u32) -> SequencerInstructions {
        let schedule = TimedSchedule::from_json(&format!(
            r#"{{"repetitions": {repetitions}, "clocks": {{"q0.ro": 3e7}}, "operations": [{operations}]}}"#
        ))
        .unwrap();
        let config = HardwareConfig::from_json(&format!(
            r#"{{
                "hardware_description": {{"cluster0": {{"instrument_type": "Cluster", "ref": "internal",
                    "modules": {{"{SLOT}": {{"instrument_type": "QRM"}}}}}}}},
                "hardware_options": {{}},
                "connectivity": {{"graph": [["cluster0.module{SLOT}.real_input_0", "q0:res"]]}}
            }}"#
        ))
        .unwrap();
        let mut compiled = compile(&schedule, &config).unwrap();
        let cluster = compiled.clusters.remove("cluster0").unwrap();
        cluster.modules[&SLOT].sequencers[&0].clone()
    }

    fn get_count(name: &str, label: &str, time: f64, extra: &str) -> String {
        format!(
            r#"{{"time": {time}, "name": "{name}", "duration": 1e-6, "acq_label": "{label}",
                "port": "q0:res", "clock": "q0.ro"{extra}}}"#
        )
    }

    /// What a sequencer acquired into acquisition `index` if its bins counted `counts`.
    fn get_counted(index: u32, counts: &[u32]) -> BTreeMap<String, Acquisition> {
        let mut acquired = get_acquired(counts.len() as u32);
        let mut acquisition = acquired.remove("0").unwrap();
        acquisition.index = index;
        acquisition.acquisition.bins.avg_cnt = counts.to_vec();
        BTreeMap::from([(index.to_string(), acquisition)])
    }

    #[test]
    fn a_count_of_triggers_is_what_its_bin_counted() {
        let shots = r#", "average_segment_repetitions": false"#;
        let operations = [
            get_count("TriggerCount", "mean", 0.0, ""),
            get_count("TriggerCount", "shots", 2e-6, shots),
            get_count("TriggerCount", "mean", 4e-6, ""),
        ]
        .join(",");
        let sequencer = compile_counts(&operations, 3);

        // Two averaged bins, then one for each of three repetitions.
        let results = get_results(&sequencer, &get_counted(0, &[12, 0, 5, 6, 7]), 3);

        assert_eq!(
            results["mean"],
            AcquisitionResult {
                protocol: AcquisitionProtocol::TriggerCount,
                bin_mode: BinMode::Average,
                repetitions: 1,
                values: AcquisitionValues::Counts(vec![12.0, 0.0]),
            }
        );
        assert_eq!(results["shots"].repetitions, 3);
        assert_eq!(
            results["shots"].values,
            AcquisitionValues::Counts(vec![5.0, 6.0, 7.0])
        );
    }

    #[test]
    fn a_thresholded_count_is_1_on_the_side_of_its_threshold_its_condition_names() {
        let shots = r#", "threshold": 3, "average_segment_repetitions": false"#;
        let fewer = format!(r#"{shots}, "feedback_trigger_condition": "less_than""#);
        let operations = [
            get_count("ThresholdedTriggerCount", "many", 0.0, shots),
            get_count("ThresholdedTriggerCount", "few", 2e-6, &fewer),
        ]
        .join(",");
        let sequencer = compile_counts(&operations, 3);

        // In each repetition, "many" then "few".
        let results = get_results(&sequencer, &get_counted(0, &[2, 2, 3, 3, 9, 0]), 3);

        assert_eq!(
            results["many"],
            AcquisitionResult {
                protocol: AcquisitionProtocol::ThresholdedTriggerCount,
                bin_mode: BinMode::Append,
                repetitions: 3,
                values: AcquisitionValues::Thresholded(vec![0.0, 1.0, 1.0]),
            }
        );
        assert_eq!(
            results["few"].values,
            AcquisitionValues::Thresholded(vec![1.0, 0.0, 1.0])
        );
    }

    #[test]
    fn a_distribution_is_how_many_repetitions_counted_each_number_of_triggers() {
        let sequencer = compile_counts(&get_count("TriggerCountDistribution", "d", 0.0, ""), 10);
        // Bin k has how many repetitions counted more than k triggers: of 10 that counted
        // any, 3 stopped at one, 5 at three and 2 at four.
        let mut counted = vec![10, 7, 7, 2];
        counted.resize(4096, 0);

        let results = get_results(&sequencer, &get_counted(0, &counted), 10);

        assert_eq!(
            results["d"],
            AcquisitionResult {
                protocol: AcquisitionProtocol::TriggerCount,
                bin_mode: BinMode::Distribution,
                repetitions: 1,
                values: AcquisitionValues::Distribution {
                    counts: vec![1, 3, 4],
                    occurrences: vec![3, 5, 2],
                },
            }
        );
    }

    #[test]
    fn counts_and_distributions_are_read_back_from_their_json() {
        let get = |protocol, bin_mode, values| AcquisitionResult {
            protocol,
            bin_mode,
            repetitions: 1,
            values,
        };
        let results = BTreeMap::from([
            (
                "count",
                get(
                    AcquisitionProtocol::TriggerCount,
                    BinMode::Average,
                    AcquisitionValues::Counts(vec![4.0, 0.0]),
                ),
            ),
            (
                "distribution",
                get(
                    AcquisitionProtocol::TriggerCount,
                    BinMode::Distribution,
                    AcquisitionValues::Distribution {
                        counts: vec![1, 3],
                        occurrences: vec![6, 2],
                    },
                ),
            ),
            (
                "thresholded",
                get(
                    AcquisitionProtocol::ThresholdedTriggerCount,
                    BinMode::Average,
                    AcquisitionValues::Thresholded(vec![1.0]),
                ),
            ),
        ]);

        let json = serde_json::to_string(&results).unwrap();
        let read: BTreeMap<&str, AcquisitionResult> = serde_json::from_str(&json).unwrap();

        assert_eq!(read, results);
        assert!(json.contains(r#""values":[4.0,0.0]"#), "{json}");
        assert!(
            json.contains(r#""values":{"counts":[1,3],"occurrences":[6,2]}"#),
            "{json}"
        );
    }

    fn get_results(
        sequencer: &SequencerInstructions,
        acquired: &BTreeMap<String, Acquisition>,
        repetitions: u32,
    ) -> BTreeMap<String, AcquisitionResult> {
        let mut results = BTreeMap::new();
        let source = Source {
            acquired,
            is_timetag: false,
            scope: None,
        };
        add_results(&mut results, sequencer, &source, repetitions).unwrap();
        results
    }

    #[test]
    fn averaged_integrations_are_scaled_by_the_integration_length() {
        let operations = [
            get_integration("a", 0.0, ""),
            get_integration("b", 2e-6, ""),
            get_integration("a", 4e-6, ""),
        ]
        .join(",");
        let sequencer = compile_readout(&operations, 10);

        let results = get_results(&sequencer, &get_acquired(3), 10);

        // The bins are in the order of the schedule: a, b, a.
        let get_point = |number: f64| Complex64::new(number / 1000.0, -number / 1000.0);
        assert_eq!(
            results["a"],
            AcquisitionResult {
                protocol: AcquisitionProtocol::SsbIntegrationComplex,
                bin_mode: BinMode::Average,
                repetitions: 1,
                values: AcquisitionValues::Iq(vec![get_point(1.0), get_point(3.0)]),
            }
        );
        assert_eq!(
            results["b"].values,
            AcquisitionValues::Iq(vec![get_point(2.0)])
        );
    }

    #[test]
    fn appended_integrations_come_repetition_by_repetition() {
        let extra = r#", "average_segment_repetitions": false"#;
        let operations = [
            get_integration("a", 0.0, extra),
            get_integration("a", 2e-6, extra),
        ]
        .join(",");
        let sequencer = compile_readout(&operations, 3);

        let results = get_results(&sequencer, &get_acquired(6), 3);

        let AcquisitionValues::Iq(points) = &results["a"].values else {
            panic!("{:?}", results["a"]);
        };
        let numbers: Vec<f64> = points
            .iter()
            .map(|point| (point.re * 1000.0).round())
            .collect();
        assert_eq!(numbers, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(results["a"].repetitions, 3);
        assert_eq!(results["a"].bin_mode, BinMode::Append);
    }

    #[test]
    fn weighted_integrations_are_not_scaled() {
        let extra = r#", "weights_a": [1.0, 1.0], "weights_b": [0.5, 0.5]"#;
        let sequencer = compile_readout(&get_integration("w", 0.0, extra), 1);

        let results = get_results(&sequencer, &get_acquired(1), 1);

        assert_eq!(
            results["w"].protocol,
            AcquisitionProtocol::NumericalSeparatedWeightedIntegration
        );
        assert_eq!(
            results["w"].values,
            AcquisitionValues::Iq(vec![Complex64::new(1.0, -1.0)])
        );
    }

    #[test]
    fn thresholded_acquisitions_are_the_thresholds() {
        let get_thresholded = |time: f64| {
            format!(
                r#"{{"time": {time}, "name": "ThresholdedIQIntegration", "duration": 1e-6,
                    "acq_label": "state", "port": "q0:res", "clock": "q0.ro"}}"#
            )
        };
        let operations = [get_thresholded(0.0), get_thresholded(2e-6)].join(",");
        let sequencer = compile_readout(&operations, 4);

        let results = get_results(&sequencer, &get_acquired(2), 4);

        assert_eq!(
            results["state"].values,
            AcquisitionValues::Thresholded(vec![0.0, 1.0])
        );
    }

    #[test]
    fn a_trace_is_the_scope_for_as_long_as_was_recorded() {
        let operations = format!(
            r#"{}, {{"time": 2e-6, "name": "Trace", "duration": 1e-6, "acq_label": "raw",
                "port": "q0:res", "clock": "q0.ro"}}"#,
            get_integration("a", 0.0, "")
        );
        let sequencer = compile_readout(&operations, 2);

        let results = get_results(&sequencer, &get_acquired(1), 2);

        let AcquisitionValues::Iq(samples) = &results["raw"].values else {
            panic!("{:?}", results["raw"]);
        };
        assert_eq!(results["raw"].protocol, AcquisitionProtocol::Trace);
        assert_eq!(samples.len(), 1000);
        assert_eq!(samples[500], Complex64::new(0.25, -0.25));
        assert!(matches!(&results["a"].values, AcquisitionValues::Iq(points) if points.len() == 1));
    }

    #[test]
    fn a_bin_nothing_was_acquired_into_is_nan() {
        let sequencer = compile_readout(&get_integration("a", 0.0, ""), 1);
        let mut acquired = get_acquired(1);
        acquired
            .get_mut("0")
            .unwrap()
            .acquisition
            .bins
            .integration
            .path0[0] = f64::NAN;

        let results = get_results(&sequencer, &acquired, 1);

        let AcquisitionValues::Iq(points) = &results["a"].values else {
            panic!("{:?}", results["a"]);
        };
        assert!(points[0].re.is_nan());
        assert_eq!(
            serde_json::to_string(&results["a"].values).unwrap(),
            "[[null,-0.001]]"
        );
    }

    #[test]
    fn an_acquisition_the_sequencer_does_not_have_is_a_protocol_error() {
        let sequencer = compile_readout(&get_integration("a", 0.0, ""), 1);

        let source = Source {
            acquired: &BTreeMap::new(),
            is_timetag: false,
            scope: None,
        };
        let error = add_results(&mut BTreeMap::new(), &sequencer, &source, 1).unwrap_err();

        assert_eq!(error.kind, ErrorKind::Protocol);
        assert!(error.message.contains("'a'"), "{error}");
    }
}
