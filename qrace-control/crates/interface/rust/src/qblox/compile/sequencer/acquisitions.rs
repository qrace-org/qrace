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

//! The acquisitions of a sequencer, and the data they are kept in.

use crate::error::{Error, ErrorKind, Result};

use super::{Data, Group, MIN_COUNT_DURATION, get_error};
use crate::qblox::compile::assign::{Sequencer, get_input};
use crate::qblox::compile::instructions::AcquisitionProtocol;
use crate::qblox::compile::is_within;
use crate::qblox::compile::operations::{Acquisition, Operation, OperationKind};
use crate::qblox::compile::program::MIN_TIME_BETWEEN_OPERATIONS;
use crate::qblox::compile::waveforms::{WaveformStore, check_is_interpolable, interpolate};
use crate::qblox::config::ChannelKind;

/// Checks that triggers are counted where a sequencer can: on one real input, and either as a
/// distribution or not.
pub(super) fn check_counts(sequencer: &Sequencer, acquisitions: &[&Acquisition]) -> Result<()> {
    let counts: Vec<&&Acquisition> = acquisitions
        .iter()
        .filter(|acquisition| acquisition.is_count())
        .collect();
    let Some(first) = counts.first() else {
        return Ok(());
    };
    let input = get_input(sequencer);
    if input.is_none_or(|input| input.kind != ChannelKind::RealInput) {
        let wired = match input {
            Some(input) => format!("'{}'", input.name),
            None => "no input".to_owned(),
        };
        return Err(get_error(
            sequencer,
            format!(
                "'{}' counts triggers, which a QRM does on one real input; the port is wired to \
                 {wired}",
                first.label
            ),
        ));
    }
    if let Some(distribution) = counts.iter().find(|count| count.is_distribution)
        && let Some(other) = counts.iter().find(|count| !count.is_distribution)
    {
        return Err(get_error(
            sequencer,
            format!(
                "'{}' is a TriggerCountDistribution and '{}' another count of triggers; a port \
                 and clock counts in one of the two ways",
                distribution.label, other.label
            ),
        ));
    }
    Ok(())
}

/// Stores an acquisition's weights and counts it in its group.
pub(super) fn get_acquisition_data(
    acquisition: &Acquisition,
    passes: u32,
    index: u32,
    weights: &mut WaveformStore,
    groups: &mut Vec<Group>,
) -> Result<Data> {
    let what = format!("the acquisition '{}'", acquisition.label);
    check_duration(acquisition, &what)?;
    let weight_indices = store_weights(acquisition, &what, weights)?;
    let is_trace = acquisition.protocol == AcquisitionProtocol::Trace;
    if is_trace && passes > 1 {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "{what} is a trace in a loop that the instrument runs: a module records \
                 one trace"
            ),
        ));
    }
    if is_trace || acquisition.is_distribution {
        return Ok(Data::Acquisition {
            weights: None,
            group: None,
            index,
        });
    }
    let group = add_to_group(groups, acquisition, passes)?;
    Ok(Data::Acquisition {
        weights: weight_indices,
        group: Some(group),
        index,
    })
}

/// Checks that an acquisition lasts long enough; `what` is how an error names it.
fn check_duration(acquisition: &Acquisition, what: &str) -> Result<()> {
    if acquisition.duration < MIN_TIME_BETWEEN_OPERATIONS {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "{what} lasts {} ns; an acquisition lasts {MIN_TIME_BETWEEN_OPERATIONS} ns or \
                 longer, and one without weights needs its duration given",
                acquisition.duration
            ),
        ));
    }
    if acquisition.is_count() && acquisition.duration < MIN_COUNT_DURATION {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "{what} lasts {} ns; a count of triggers lasts {MIN_COUNT_DURATION} ns or longer",
                acquisition.duration
            ),
        ));
    }
    Ok(())
}

/// Stores the weights of a weighted integration, sampled, and returns the indices of those of
/// paths I and Q.
fn store_weights(
    acquisition: &Acquisition,
    what: &str,
    store: &mut WaveformStore,
) -> Result<Option<(u32, u32)>> {
    let Some((weights_a, weights_b)) = &acquisition.weights else {
        return Ok(None);
    };
    if weights_a.len() != weights_b.len() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "{what} has {} weights for one path and {} for the other",
                weights_a.len(),
                weights_b.len()
            ),
        ));
    }
    let sample_count = usize::try_from(acquisition.duration).unwrap_or_default();
    let times: Vec<f64> = (0..sample_count).map(|index| index as f64 / 1e9).collect();
    let duration = acquisition.duration_seconds;
    let index_a = store.add(sample_weights(weights_a, &times, duration, what)?);
    let index_b = store.add(sample_weights(weights_b, &times, duration, what)?);
    Ok(Some((index_a, index_b)))
}

/// The weights of one path at each of the `times`. They are spread evenly over the
/// acquisition, which lasts `duration` seconds.
fn sample_weights(
    path_weights: &[f64],
    times: &[f64],
    duration: f64,
    what: &str,
) -> Result<Vec<f64>> {
    let rate = path_weights.len() as f64 / duration;
    let t_samples: Vec<f64> = (0..path_weights.len())
        .map(|sample| sample as f64 / rate)
        .collect();
    check_is_interpolable(&t_samples, path_weights.len(), &format!("a path of {what}"))?;
    let sampled = interpolate(times, &t_samples, path_weights);
    if sampled.iter().any(|weight| !is_within(*weight, 1.0)) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("{what} has a weight beyond full scale; weights are between -1 and 1"),
        ));
    }
    Ok(sampled)
}

/// Counts an acquisition, done `passes` times, in the group of those binned like it, and
/// returns the group's position.
fn add_to_group(groups: &mut Vec<Group>, acquisition: &Acquisition, passes: u32) -> Result<usize> {
    // Each trace of times has bins of its own, one after the other, as its windows are in
    // what the scope of the channel records.
    let is_apart = acquisition.protocol == AcquisitionProtocol::TimetagTrace;
    let found = groups
        .iter()
        .position(|group| group.is_appended == acquisition.is_appended && !is_apart);
    let position = match found {
        Some(position) => position,
        None => {
            groups.push(Group {
                is_appended: acquisition.is_appended,
                count: 0,
                bin_offset: 0,
                register: 0,
            });
            groups.len() - 1
        }
    };
    let Some(count) = groups[position].count.checked_add(passes) else {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "it acquires more bins than can be counted",
        ));
    };
    groups[position].count = count;
    Ok(position)
}

/// How many times each operation is done in one repetition of the schedule: once, or as often
/// as the loops it is in have passes.
pub(super) fn get_passes(operations: &[Operation]) -> Result<Vec<u32>> {
    let mut open: Vec<u32> = Vec::new();
    let mut passes = Vec::with_capacity(operations.len());
    for operation in operations {
        if matches!(operation.kind, OperationKind::RepeatEnd) {
            open.pop();
        }
        let mut count = 1_u32;
        for repetitions in &open {
            let Some(product) = count.checked_mul(*repetitions) else {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    "its loops have more passes than can be counted",
                ));
            };
            count = product;
        }
        passes.push(count);
        if let OperationKind::RepeatBegin { repetitions, .. } = operation.kind {
            open.push(repetitions);
        }
    }
    Ok(passes)
}

/// The positions of the acquisitions in the order they are done in one repetition: one in a
/// loop once for each pass.
pub(super) fn get_acquisition_order(operations: &[Operation]) -> Vec<usize> {
    // For each open loop, innermost last, its passes and what one pass acquires.
    let mut open: Vec<(u32, Vec<usize>)> = vec![(1, Vec::new())];
    for (index, operation) in operations.iter().enumerate() {
        match operation.kind {
            OperationKind::RepeatBegin { repetitions, .. } => open.push((repetitions, Vec::new())),
            OperationKind::RepeatEnd if open.len() > 1 => {
                let (repetitions, pass) = open.pop().unwrap_or_default();
                if let Some((_, outer)) = open.last_mut() {
                    for _ in 0..repetitions {
                        outer.extend(&pass);
                    }
                }
            }
            OperationKind::Acquisition(_) => {
                if let Some((_, pass)) = open.last_mut() {
                    pass.push(index);
                }
            }
            _ => {}
        }
    }
    open.pop().map(|(_, order)| order).unwrap_or_default()
}
