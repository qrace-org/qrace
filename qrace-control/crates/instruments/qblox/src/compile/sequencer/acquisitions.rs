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

//! The acquisitions of a sequencer, and the data they are kept in.

use rfqontrol_error::{Error, ErrorKind, Result};

use super::{Data, Group, MIN_COUNT_DURATION, get_error};
use crate::compile::assign::{Sequencer, get_input};
use crate::compile::instructions::AcquisitionProtocol;
use crate::compile::is_within;
use crate::compile::operations::{Acquisition, Operation, OperationKind};
use crate::compile::program::MIN_TIME_BETWEEN_OPERATIONS;
use crate::compile::waveforms::{WaveformStore, check_is_interpolable, interpolate};
use crate::config::ChannelKind;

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
        let wired = input.map_or_else(
            || "no input".to_owned(),
            |input| format!("'{}'", input.name),
        );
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
    let weight_indices = match &acquisition.weights {
        Some((weights_a, weights_b)) => {
            let sample_count = usize::try_from(acquisition.duration).unwrap_or_default();
            let times: Vec<f64> = (0..sample_count).map(|index| index as f64 / 1e9).collect();
            let mut indices = [0; 2];
            for (index, path_weights) in indices.iter_mut().zip([weights_a, weights_b]) {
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
                // The weights are spread evenly over the acquisition.
                let rate = path_weights.len() as f64 / acquisition.duration_seconds;
                let t_samples: Vec<f64> = (0..path_weights.len())
                    .map(|sample| sample as f64 / rate)
                    .collect();
                check_is_interpolable(
                    &t_samples,
                    path_weights.len(),
                    &format!("a path of {what}"),
                )?;
                let sampled = interpolate(&times, &t_samples, path_weights);
                if sampled.iter().any(|weight| !is_within(*weight, 1.0)) {
                    return Err(Error::new(
                        ErrorKind::InvalidInput,
                        format!(
                            "{what} has a weight beyond full scale; weights are between -1 and 1"
                        ),
                    ));
                }
                *index = weights.add(sampled);
            }
            Some((indices[0], indices[1]))
        }
        None => None,
    };
    if acquisition.protocol == AcquisitionProtocol::Trace {
        if passes > 1 {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "{what} is a trace in a loop that the instrument runs: a module records \
                     one trace"
                ),
            ));
        }
        return Ok(Data::Acquisition {
            weights: None,
            group: None,
            index,
        });
    }
    if acquisition.is_distribution {
        return Ok(Data::Acquisition {
            weights: None,
            group: None,
            index,
        });
    }
    // Each trace of times has bins of its own, one after the other, as its windows are in
    // what the scope of the channel records.
    let is_apart = acquisition.protocol == AcquisitionProtocol::TimetagTrace;
    let position = groups
        .iter()
        .position(|group| group.is_appended == acquisition.is_appended && !is_apart)
        .unwrap_or_else(|| {
            groups.push(Group {
                is_appended: acquisition.is_appended,
                count: 0,
                bin_offset: 0,
                register: 0,
            });
            groups.len() - 1
        });
    groups[position].count = groups[position].count.checked_add(passes).ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidInput,
            "it acquires more bins than can be counted",
        )
    })?;
    Ok(Data::Acquisition {
        weights: weight_indices,
        group: Some(position),
        index,
    })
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
        let count = open.iter().try_fold(1_u32, |count, repetitions| {
            count.checked_mul(*repetitions).ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidInput,
                    "its loops have more passes than can be counted",
                )
            })
        })?;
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
