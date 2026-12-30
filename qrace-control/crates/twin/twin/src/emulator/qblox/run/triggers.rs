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

//! The triggers a run sends: of the results of its acquisitions, and of the rising edges its
//! sequencers count on their inputs.

use super::measure::get_end_time;
use super::network::{TRIGGER_DELAY, Trigger};
use super::setup::{ModuleSetup, SequencerSetup};
use super::timeline::{Timeline, TriggerSwitch};
use super::{Played, Progressed, get_factor, is_acquiring};
use crate::emulator::qblox::link::{Link, Port};

/// The triggers of the sequencers that send their results that are counted until a time, and
/// were not sent yet.
pub(super) fn send_triggers(
    played: &Played<'_>,
    until: i64,
    progressed: &mut Progressed,
) -> Vec<(usize, Trigger)> {
    let mut triggers = Vec::new();
    for module in played.modules.iter().filter(|module| is_acquiring(module)) {
        for sequencer in &module.sequencers {
            send_results(played, module, sequencer, until, progressed, &mut triggers);
        }
    }
    triggers
}

/// Sends each trigger that the sequencers that send their results counted, and was not sent yet,
/// if it is counted on the network until a time.
pub(super) fn send_counted_triggers(
    played: &Played<'_>,
    link: &mut dyn Link,
    until: i64,
    progressed: &mut Progressed,
) -> Vec<(usize, Trigger)> {
    let mut triggers = Vec::new();
    // The last edge whose trigger is counted by `until`.
    let last_edge = until - TRIGGER_DELAY;
    for module in played.modules.iter().filter(|module| is_acquiring(module)) {
        for sequencer in &module.sequencers {
            let Some((address, _)) = sequencer.trigger_sending else {
                continue;
            };
            let owner = (module.get_id(), sequencer.index);
            let sent = progressed.edges_sent_until.get(&owner).copied();
            let sent = sent.unwrap_or(i64::MIN);
            for window in get_count_windows(played.timelines[&owner], i64::MAX) {
                // Each round reads on from where the one before stopped.
                let start = window.start.max(sent.saturating_add(1));
                let stop = window.stop.min(last_edge + 1);
                if start >= stop {
                    continue;
                }
                let edges = get_rising_edges(played, module, sequencer, link, start, stop);
                for edge in edges {
                    if edge > sent {
                        let time = edge + TRIGGER_DELAY;
                        triggers.push((module.cluster, Trigger { time, address }));
                    }
                }
            }
            progressed
                .edges_sent_until
                .insert(owner, last_edge.max(sent));
        }
    }
    triggers
}

/// A window in which a sequencer counts the triggers of its input, until `stop`: into `bin`,
/// or one trigger after another into the bins from `first_bin` on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct CountWindow {
    pub(super) start: i64,
    pub(super) stop: i64,
    pub(super) acquisition: u32,
    pub(super) first_bin: u32,
    pub(super) bin: u32,
}

/// The windows that count triggers: each from the `acquire_ttl` that switches counting on to
/// the one that switches it off, which names the bin, or else to `end`.
pub(super) fn get_count_windows(timeline: &Timeline, end: i64) -> Vec<CountWindow> {
    let mut windows = Vec::new();
    // The switch that opened the window that is open now.
    let mut opening: Option<TriggerSwitch> = None;
    for switch in &timeline.trigger_switches {
        match (opening, switch.is_enabled) {
            (None, true) => opening = Some(*switch),
            (Some(started), false) => {
                windows.push(CountWindow {
                    start: started.time,
                    stop: switch.time,
                    acquisition: switch.acquisition,
                    first_bin: started.bin,
                    bin: switch.bin,
                });
                opening = None;
            }
            _ => {}
        }
    }
    if let Some(started) = opening {
        windows.push(CountWindow {
            start: started.time,
            stop: end.max(started.time),
            acquisition: started.acquisition,
            first_bin: started.bin,
            bin: started.bin,
        });
    }
    windows
}

/// The times from `start` until `stop` that the input of a sequencer's counting rises above its
/// threshold, as a fraction of full scale.
pub(super) fn get_rising_edges(
    played: &Played<'_>,
    module: &ModuleSetup,
    sequencer: &SequencerSetup,
    link: &mut dyn Link,
    start: i64,
    stop: i64,
) -> Vec<i64> {
    if stop <= start {
        return Vec::new();
    }
    // From the nanosecond before the window, which says whether its first one rises.
    let samples = receive_counted(played, module, sequencer, link, start - 1, stop);
    let threshold = sequencer.ttl_threshold;
    let mut edges = Vec::new();
    for (index, pair) in samples.windows(2).enumerate() {
        if pair[0] <= threshold && pair[1] > threshold {
            edges.push(start + index as i64);
        }
    }
    edges
}

/// Adds the triggers of the results of one sequencer, if it sends them.
fn send_results(
    played: &Played<'_>,
    module: &ModuleSetup,
    sequencer: &SequencerSetup,
    until: i64,
    progressed: &mut Progressed,
    triggers: &mut Vec<(usize, Trigger)>,
) {
    let Some((address, is_inverted)) = sequencer.trigger_sending else {
        return;
    };
    let owner = (module.get_id(), sequencer.index);
    // The first `done` acquisitions are dealt with; one dealt with after a gap is in
    // `sent_ahead`.
    let mut done = progressed.sent.get(&owner).copied().unwrap_or_default();
    let mut is_in_turn = true;
    let acquisitions = played.timelines[&owner].acquisitions.iter().enumerate();
    for (index, acquisition) in acquisitions.skip(done) {
        // No result of this one or a later one is counted by then.
        if acquisition.time + TRIGGER_DELAY > until {
            break;
        }
        let key = (owner.0, owner.1, index);
        let is_sent = progressed.sent_ahead.remove(&key);
        let end = get_end_time(sequencer, acquisition);
        let counted_at = end.map(|end| end + TRIGGER_DELAY);
        let is_counted = counted_at.is_some_and(|time| time <= until);
        if !is_sent
            && is_counted
            && let (Some(time), Some(Ok((_, is_above)))) =
                (counted_at, progressed.measurements.get(&key))
            && *is_above != is_inverted
        {
            triggers.push((module.cluster, Trigger { time, address }));
        }
        // One whose weights were not uploaded has no result to wait for.
        let is_done = is_sent || is_counted || counted_at.is_none();
        if is_in_turn && is_done {
            done = index + 1;
        } else {
            is_in_turn = false;
            if is_done {
                progressed.sent_ahead.insert(key);
            }
        }
    }
    progressed.sent.insert(owner, done);
}

/// What reaches the input that a sequencer counts triggers on, from `start` until `stop`, noise
/// and all.
fn receive_counted(
    played: &Played<'_>,
    module: &ModuleSetup,
    sequencer: &SequencerSetup,
    link: &mut dyn Link,
    start: i64,
    stop: i64,
) -> Vec<f64> {
    let input = Port {
        cluster: module.cluster,
        slot: module.slot,
        index: sequencer.ttl_input,
    };
    let gain = module.input_gains.get(sequencer.ttl_input as usize);
    let scale = get_factor(gain.copied().unwrap_or_default());
    let mut samples = vec![0.0; (stop - start) as usize];
    for tone in link.get_arriving(played, input, start, stop) {
        for time in tone.start.max(start)..tone.get_stop().min(stop) {
            let sample = tone.envelope[(time - tone.start) as usize] * tone.get_carrier(time, 0.0);
            samples[(time - start) as usize] += sample.re * scale;
        }
    }
    let noise = link.get_noise(input) * scale;
    if noise > 0.0 {
        for sample in &mut samples {
            *sample += link.draw_normal().re * noise;
        }
    }
    samples
}
