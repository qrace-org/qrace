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
//
// Modified from tergite_twin/sequencer/run.py and acquisition.py of tergite-twin,
// (C) Copyright Chalmers Next Labs AB 2026, licensed under the Apache License, Version 2.0.

//! The scope of a module: what reaches its inputs from the acquisitions it traces.

use num_complex::Complex64;

use super::measure::receive_into;
use super::setup::{ModuleSetup, SequencerSetup};
use super::timeline::Acquisition;
use super::{MAX_SAMPLE_VALUE, PATH_COUNT, Played, ScopeTrace, SequencerResult};
use crate::emulator::qblox::link::Link;

/// How many samples the scope records, one each nanosecond.
pub(super) const SCOPE_LENGTH: i64 = 16384;
pub(super) const SCOPE_DONE_FLAGS: [&str; PATH_COUNT] =
    ["ACQ_SCOPE_DONE_PATH_0", "ACQ_SCOPE_DONE_PATH_1"];
pub(super) const SCOPE_OUT_OF_RANGE_FLAGS: [&str; PATH_COUNT] = [
    "ACQ_SCOPE_OUT_OF_RANGE_PATH_0",
    "ACQ_SCOPE_OUT_OF_RANGE_PATH_1",
];

/// Records what reaches the inputs from each acquisition of the sequencer the scope follows:
/// the last one, or of an averaged path the sum of all.
pub(super) fn record_scope(
    played: &Played<'_>,
    module: &ModuleSetup,
    link: &mut dyn Link,
) -> Option<ScopeTrace> {
    let sequencer = module
        .sequencers
        .iter()
        .find(|sequencer| sequencer.index == module.scope.sequencer)?;
    let acquisitions = &played.timelines[&(module.get_id(), sequencer.index)].acquisitions;
    let last = acquisitions.last()?;
    let is_averaged = module.scope.is_averaged;
    let traced: &[Acquisition] = if is_averaged.contains(&true) {
        acquisitions
    } else {
        std::slice::from_ref(last)
    };
    let (mut paths, noise) = sum_traces(played, module, sequencer, link, traced);
    let counts = is_averaged.map(|is_averaged| if is_averaged { traced.len() as u32 } else { 0 });
    add_scope_noise(link, &mut paths, noise, counts);
    Some(get_trace(&paths, counts))
}

/// The flags of a recorded trace, on the sequencer the scope follows.
pub(super) fn add_scope_flags(scope: &ScopeTrace, triggering: &mut SequencerResult) {
    for path in 0..PATH_COUNT {
        triggering.info_flags.push(SCOPE_DONE_FLAGS[path]);
        if scope.is_out_of_range[path] {
            triggering.info_flags.push(SCOPE_OUT_OF_RANGE_FLAGS[path]);
        }
    }
}

/// Each path of what reaches the inputs from the start of the traced acquisitions, over the
/// length of the scope: the sum over all of them for an averaged path, and else the last one's
/// own. With it, the noise on a sample.
fn sum_traces(
    played: &Played<'_>,
    module: &ModuleSetup,
    sequencer: &SequencerSetup,
    link: &mut dyn Link,
    traced: &[Acquisition],
) -> ([Vec<f64>; PATH_COUNT], [f64; PATH_COUNT]) {
    let is_averaged = module.scope.is_averaged;
    // What the last acquisition adds is kept apart if a path wants it alone.
    let mut summed = vec![Complex64::ZERO; SCOPE_LENGTH as usize];
    let mut own = vec![Complex64::ZERO; SCOPE_LENGTH as usize];
    let mut noise = [0.0; PATH_COUNT];
    for acquisition in traced {
        let samples = if Some(acquisition) == traced.last() && is_averaged.contains(&false) {
            &mut own
        } else {
            &mut summed
        };
        noise = receive_into(played, module, sequencer, link, acquisition.time, samples);
    }
    if is_averaged.contains(&true) && is_averaged.contains(&false) {
        for (sum, sample) in summed.iter_mut().zip(&own) {
            *sum += sample;
        }
    }
    let paths = [0, 1].map(|path| {
        let source = if is_averaged[path] || !is_averaged.contains(&false) {
            &summed
        } else {
            &own
        };
        source
            .iter()
            .map(|sample| if path == 0 { sample.re } else { sample.im })
            .collect()
    });
    (paths, noise)
}

/// Adds noise to the paths of a trace. That of a sum of samples is drawn once: that of each
/// sample, as many times over.
fn add_scope_noise(
    link: &mut dyn Link,
    paths: &mut [Vec<f64>; PATH_COUNT],
    noise: [f64; PATH_COUNT],
    counts: [u32; PATH_COUNT],
) {
    let deviations: [f64; PATH_COUNT] =
        std::array::from_fn(|path| noise[path] * f64::from(counts[path].max(1)).sqrt());
    if deviations.iter().any(|deviation| *deviation > 0.0) {
        for index in 0..SCOPE_LENGTH as usize {
            let normal = link.draw_normal();
            paths[0][index] += normal.re * deviations[0];
            paths[1][index] += normal.im * deviations[1];
        }
    }
}

/// A trace as the scope keeps it: whole numbers, clipped at full scale. `counts` are the traces
/// summed into each path, 0 for one that is not averaged.
fn get_trace(paths: &[Vec<f64>; PATH_COUNT], counts: [u32; PATH_COUNT]) -> ScopeTrace {
    let mut trace = ScopeTrace::default();
    for path in 0..PATH_COUNT {
        let count = counts[path];
        let limit = MAX_SAMPLE_VALUE * f64::from(count.max(1));
        trace.trace_counts[path] = count;
        trace.samples[path] = paths[path]
            .iter()
            .map(|sum| {
                let sample = (sum * MAX_SAMPLE_VALUE).round();
                trace.is_out_of_range[path] |= sample >= limit || sample < -limit;
                sample.clamp(-limit, limit - 1.0) as i32
            })
            .collect();
    }
    trace
}
