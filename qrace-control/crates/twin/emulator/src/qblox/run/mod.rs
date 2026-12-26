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
//
// Modified from tergite_twin/sequencer/run.py and acquisition.py of tergite-twin,
// (C) Copyright Chalmers Next Labs AB 2026, licensed under the Apache License, Version 2.0.

//! A run of the started sequencers of a cluster, all from one start: what they send out of the
//! outputs, and what they acquire of what comes back to the inputs.

pub(crate) mod core;
pub(crate) mod network;
pub(crate) mod output;
pub(crate) mod setup;
pub(crate) mod timeline;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;
use std::iter::Peekable;

use num_complex::Complex64;

use self::core::{Core, Progress, RunError};
use self::network::{Network, TRIGGER_DELAY, Trigger};
use self::output::{
    Carrier, EnvelopeCache, QUARTER_HERTZ_PER_HERTZ, Segment, SequencerOutput, get_phase_turns,
};
pub(crate) use self::setup::get_module_id;
use self::setup::{ModuleSetup, SequencerSetup, get_cluster};
use self::timeline::{Acquisition, Timeline, TriggerSwitch};
use super::link::{Link, Outputs, Port, Tone};
use super::module::{ModuleType, RawBin};

/// An input is sampled as a signed number of 12 bits.
const MAX_SAMPLE_VALUE: f64 = 2048.0;
/// A bin holds a sum of products of two samples.
const BIN_SCALE: f64 = MAX_SAMPLE_VALUE * MAX_SAMPLE_VALUE;
/// How many samples the scope records, one each nanosecond.
const SCOPE_LENGTH: i64 = 16384;
const DECIBELS_PER_DECADE: f64 = 20.0;
const PATH_COUNT: usize = 2;
/// How many samples a carrier is turned by a step before its phase is worked out again.
const RESYNC_SAMPLES: i64 = 1024;
const NANOSECONDS_PER_SECOND: f64 = 1e9;
/// The RF output a marker switches on: of a QCM-RF the marker of its number, and of a QRM-RF
/// the second marker.
const READOUT_OUTPUT_MARKER: u32 = 0b10;

const WAVEFORM_FLAGS: [&str; PATH_COUNT] = [
    "AWG_WAVE_PLAYBACK_INDEX_INVALID_PATH_0",
    "AWG_WAVE_PLAYBACK_INDEX_INVALID_PATH_1",
];
const WEIGHT_FLAGS: [&str; PATH_COUNT] = [
    "ACQ_WEIGHT_PLAYBACK_INDEX_INVALID_PATH_0",
    "ACQ_WEIGHT_PLAYBACK_INDEX_INVALID_PATH_1",
];
const ACQUISITION_FLAG: &str = "ACQ_INDEX_INVALID";
const BIN_FLAG: &str = "ACQ_BIN_INDEX_INVALID";
const BINNING_DONE_FLAG: &str = "ACQ_BINNING_DONE";
const SCOPE_DONE_FLAGS: [&str; PATH_COUNT] = ["ACQ_SCOPE_DONE_PATH_0", "ACQ_SCOPE_DONE_PATH_1"];
const SCOPE_OUT_OF_RANGE_FLAGS: [&str; PATH_COUNT] = [
    "ACQ_SCOPE_OUT_OF_RANGE_PATH_0",
    "ACQ_SCOPE_OUT_OF_RANGE_PATH_1",
];

/// What a sequencer did in a run.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct SequencerResult {
    pub(crate) info_flags: Vec<&'static str>,
    pub(crate) error_flags: Vec<&'static str>,
    /// What went wrong, if anything did.
    pub(crate) log: String,
    /// What each acquisition gained, by its index: a sum for each bin.
    pub(crate) bins: BTreeMap<u32, Vec<RawBin>>,
}

/// What the scope of a module recorded: of each path its samples, whether one was out of range,
/// and how many traces were summed, 0 for one that was not averaged.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ScopeTrace {
    pub(crate) samples: [Vec<i32>; PATH_COUNT],
    pub(crate) is_out_of_range: [bool; PATH_COUNT],
    pub(crate) trace_counts: [u32; PATH_COUNT],
}

/// What a module did in a run: each of its sequencers by its index, and its scope.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct ModuleResult {
    pub(crate) sequencers: BTreeMap<usize, SequencerResult>,
    pub(crate) scope: Option<ScopeTrace>,
}

/// Every sequencer of a run with its timeline.
///
/// The `'a` says it only borrows: it is made anew each round, of what the run holds, and
/// copies none of it.
struct Played<'a> {
    modules: &'a [ModuleSetup],
    /// By the slot of the module and the index of the sequencer.
    timelines: BTreeMap<(u32, usize), &'a Timeline>,
    /// The envelopes worked out so far, which a repetition of a program plays again.
    /// `RefCell`: they are added to by what only borrows this.
    envelopes: &'a RefCell<EnvelopeCache>,
}

/// What an acquisition measured: its integration, and whether it is above the threshold once
/// rotated. An error is the flag of what it needed and was not uploaded.
type Measurement = Result<(Complex64, bool), &'static str>;

/// The measurements of a run, by the slot, the index of the sequencer and that of the
/// acquisition in its timeline.
type Measurements = BTreeMap<(u32, usize, usize), Measurement>;

/// What the bins of a sequencer gained, by the index of the acquisition.
type BinSums = BTreeMap<u32, Vec<BinSum>>;

/// Runs the sequencers of every module together, and gives what each module did, by its slot.
///
/// A sequencer that plays on a condition waits until the results it counts are known. The run
/// goes on in rounds: each runs every sequencer as far as it can, and measures what was
/// acquired early enough to be counted at the first condition that is waited on.
pub(crate) fn run(modules: &[ModuleSetup], link: &mut dyn Link) -> BTreeMap<u32, ModuleResult> {
    let mut cores = get_cores(modules);
    link.start_run();
    let envelopes = RefCell::new(EnvelopeCache::new());
    let mut progressed = Progressed::default();

    let errors = run_rounds(modules, &mut cores, link, &envelopes, &mut progressed);

    let played = Played {
        modules,
        timelines: get_timelines(&cores),
        envelopes: &envelopes,
    };
    measure_in_order(&played, link, i64::MAX, &mut progressed);
    let mut results = get_run_results(&played, errors);
    add_acquisitions(&played, link, &mut progressed.measurements, &mut results);
    results
}

/// A processor for each sequencer, by the slot of its module and its index.
fn get_cores(modules: &[ModuleSetup]) -> BTreeMap<(u32, usize), Core<'_>> {
    let mut cores = BTreeMap::new();
    for module in modules {
        for sequencer in &module.sequencers {
            let core = Core::new(
                &sequencer.program,
                sequencer.nco_frequency,
                sequencer.trigger_counting,
            );
            cores.insert((module.get_id(), sequencer.index), core);
        }
    }
    cores
}

/// Runs the sequencers in rounds until none waits on a condition, and gives the error each
/// ended with, if any.
fn run_rounds(
    modules: &[ModuleSetup],
    cores: &mut BTreeMap<(u32, usize), Core<'_>>,
    link: &mut dyn Link,
    envelopes: &RefCell<EnvelopeCache>,
    progressed: &mut Progressed,
) -> BTreeMap<(u32, usize), Option<RunError>> {
    let mut networks = get_networks(modules);
    let mut errors = BTreeMap::new();
    // Each round knows the triggers up to the earliest time a sequencer waits at.
    while let Some(known_until) = run_cores(cores, &networks, &mut errors) {
        let played = Played {
            modules,
            timelines: get_timelines(cores),
            envelopes,
        };
        measure_in_order(&played, link, known_until, progressed);
        let mut triggers = send_triggers(&played, known_until, progressed);
        let counted = send_counted_triggers(&played, link, known_until, progressed);
        triggers.extend(counted);
        add_to_networks(&mut networks, &triggers, known_until);
    }
    errors
}

/// A trigger network for each cluster, by its index. A network is on a cluster's backplane: no
/// trigger passes to another cluster.
fn get_networks(modules: &[ModuleSetup]) -> BTreeMap<usize, Network> {
    let mut networks = BTreeMap::<usize, Network>::new();
    for module in modules {
        networks.entry(module.cluster).or_default();
    }
    networks
}

/// Runs every processor as far as its network allows, and keeps the error of each that ended.
/// Gives the earliest time one waits at; `None` once all have ended.
fn run_cores(
    cores: &mut BTreeMap<(u32, usize), Core<'_>>,
    networks: &BTreeMap<usize, Network>,
    errors: &mut BTreeMap<(u32, usize), Option<RunError>>,
) -> Option<i64> {
    let mut first_blocked: Option<i64> = None;
    for (key, core) in cores.iter_mut() {
        match core.run(&networks[&get_cluster(key.0)]) {
            Progress::Blocked(time) => {
                let earliest = match first_blocked {
                    Some(first) => first.min(time),
                    None => time,
                };
                first_blocked = Some(earliest);
            }
            Progress::Done(error) => {
                errors.insert(*key, error);
            }
        }
    }
    first_blocked
}

/// Adds to each network the triggers sent on its cluster.
fn add_to_networks(
    networks: &mut BTreeMap<usize, Network>,
    triggers: &[(usize, Trigger)],
    known_until: i64,
) {
    for (cluster, network) in networks {
        let sent = triggers.iter().filter(|(from, _)| from == cluster);
        network.add(sent.map(|(_, trigger)| *trigger).collect(), known_until);
    }
}

/// The timeline of each processor, borrowed from it.
fn get_timelines<'a>(
    cores: &'a BTreeMap<(u32, usize), Core<'_>>,
) -> BTreeMap<(u32, usize), &'a Timeline> {
    cores
        .iter()
        .map(|(key, core)| (*key, &core.timeline))
        .collect()
}

/// How far a run has measured the acquisitions of each sequencer and sent their results, by
/// the slot and the index of the sequencer: the acquisitions before the count are done.
#[derive(Default)]
struct Progressed {
    /// What was measured and is not in a bin yet.
    measurements: Measurements,
    measured: BTreeMap<(u32, usize), usize>,
    sent: BTreeMap<(u32, usize), usize>,
    /// Sent after the count, out of turn.
    sent_ahead: BTreeSet<(u32, usize, usize)>,
    /// Until when the edges a sequencer counted have been sent.
    edges_sent_until: BTreeMap<(u32, usize), i64>,
}

/// An acquisition that is not measured yet.
///
/// The `'a` says it borrows the setups and the timeline of its round.
struct Unmeasured<'a> {
    /// The slot, the index of the sequencer and that of the acquisition in its timeline.
    key: (u32, usize, usize),
    module: &'a ModuleSetup,
    sequencer: &'a SequencerSetup,
    acquisition: &'a Acquisition,
}

/// Measures the acquisitions not measured yet, the earliest first, so that a link sees the
/// readouts of a run in the order they are played: until one ends after a time, when not all it
/// integrates may have been played.
fn measure_in_order(
    played: &Played<'_>,
    link: &mut dyn Link,
    until: i64,
    progressed: &mut Progressed,
) {
    for waiting in get_unmeasured(played, until, progressed) {
        let (key, sequencer, acquisition) = (waiting.key, waiting.sequencer, waiting.acquisition);
        let end = get_end_time(sequencer, acquisition).unwrap_or(acquisition.time);
        if end > until {
            break;
        }
        let measurement = measure(played, waiting.module, sequencer, link, acquisition);
        progressed.measurements.insert(key, measurement);
        progressed.measured.insert((key.0, key.1), key.2 + 1);
    }
}

/// The acquisitions not measured yet that start no later than a time, the earliest first.
fn get_unmeasured<'a>(
    played: &Played<'a>,
    until: i64,
    progressed: &Progressed,
) -> Vec<Unmeasured<'a>> {
    let mut unmeasured = Vec::new();
    for module in played.modules.iter().filter(|module| is_acquiring(module)) {
        for sequencer in &module.sequencers {
            let owner = (module.get_id(), sequencer.index);
            let done = progressed.measured.get(&owner).copied();
            let acquisitions = played.timelines[&owner].acquisitions.iter().enumerate();
            for (index, acquisition) in acquisitions.skip(done.unwrap_or_default()) {
                if acquisition.time > until {
                    break;
                }
                unmeasured.push(Unmeasured {
                    key: (owner.0, owner.1, index),
                    module,
                    sequencer,
                    acquisition,
                });
            }
        }
    }
    unmeasured.sort_by_key(|waiting| (waiting.acquisition.time, waiting.key));
    unmeasured
}

/// The triggers of the sequencers that send their results that are counted until a time, and
/// were not sent yet.
fn send_triggers(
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

/// Sends each trigger that the sequencers that send their results counted, and was not sent yet,
/// if it is counted on the network until a time.
fn send_counted_triggers(
    played: &Played<'_>,
    link: &mut dyn Link,
    until: i64,
    progressed: &mut Progressed,
) -> Vec<(usize, Trigger)> {
    let mut triggers = Vec::new();
    for module in played.modules.iter().filter(|module| is_acquiring(module)) {
        for sequencer in &module.sequencers {
            send_edges(
                played,
                module,
                sequencer,
                link,
                until,
                progressed,
                &mut triggers,
            );
        }
    }
    triggers
}

/// Adds the triggers of the rising edges one sequencer counted, if it sends its results.
fn send_edges(
    played: &Played<'_>,
    module: &ModuleSetup,
    sequencer: &SequencerSetup,
    link: &mut dyn Link,
    until: i64,
    progressed: &mut Progressed,
    triggers: &mut Vec<(usize, Trigger)>,
) {
    let Some((address, _)) = sequencer.trigger_sending else {
        return;
    };
    // The last edge whose trigger is counted by `until`.
    let last_edge = until - TRIGGER_DELAY;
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

/// The result of each sequencer as far as running its program goes: its flags and its log.
fn get_run_results(
    played: &Played<'_>,
    mut errors: BTreeMap<(u32, usize), Option<RunError>>,
) -> BTreeMap<u32, ModuleResult> {
    let mut results: BTreeMap<u32, ModuleResult> = BTreeMap::new();
    for module in played.modules {
        for sequencer in &module.sequencers {
            let key = (module.get_id(), sequencer.index);
            let mut result = SequencerResult::default();
            // The outer `Some` says the sequencer is there, the inner one that it failed.
            if let Some(Some(RunError { flag, message })) = errors.remove(&key) {
                result.error_flags.push(flag);
                result.log = message;
            }
            flag_missing_waveforms(sequencer, played.timelines[&key], &mut result);
            let sequencers = &mut results.entry(module.get_id()).or_default().sequencers;
            sequencers.insert(sequencer.index, result);
        }
    }
    results
}

/// Raises a flag for each path that plays a waveform that was not uploaded.
fn flag_missing_waveforms(
    sequencer: &SequencerSetup,
    timeline: &Timeline,
    result: &mut SequencerResult,
) {
    for path in 0..PATH_COUNT {
        let missing = timeline
            .plays
            .iter()
            .find(|play| !sequencer.waveforms.contains_key(&play.waveforms[path]));
        if let Some(play) = missing {
            result.error_flags.push(WAVEFORM_FLAGS[path]);
            add_to_log(
                &mut result.log,
                &format!(
                    "path {path} played waveform {}, which it was not given",
                    play.waveforms[path]
                ),
            );
        }
    }
}

/// Adds what each module that has inputs acquired, and what its scope recorded.
fn add_acquisitions(
    played: &Played<'_>,
    link: &mut dyn Link,
    measurements: &mut Measurements,
    results: &mut BTreeMap<u32, ModuleResult>,
) {
    for module in played.modules.iter().filter(|module| is_acquiring(module)) {
        let result = results.entry(module.get_id()).or_default();
        for sequencer in &module.sequencers {
            let acquired = result.sequencers.entry(sequencer.index).or_default();
            acquire(played, module, sequencer, link, measurements, acquired);
        }
        result.scope = record_scope(played, module, link);
        let triggering = result.sequencers.get_mut(&module.scope.sequencer);
        if let (Some(scope), Some(triggering)) = (&result.scope, triggering) {
            add_scope_flags(scope, triggering);
        }
    }
}

/// What a bin gained in a run.
#[derive(Debug, Clone, Copy, Default)]
struct BinSum {
    value: Complex64,
    threshold: u32,
    count: u32,
    is_valid: bool,
}

/// Integrates each acquisition of a sequencer into its bins, and counts the triggers of each
/// window that counts them.
fn acquire(
    played: &Played<'_>,
    module: &ModuleSetup,
    sequencer: &SequencerSetup,
    link: &mut dyn Link,
    measurements: &mut Measurements,
    result: &mut SequencerResult,
) {
    let mut sums = BinSums::new();
    let flags = &mut result.error_flags;
    add_integrations(
        played,
        module,
        sequencer,
        link,
        measurements,
        &mut sums,
        flags,
    );
    add_trigger_counts(played, module, sequencer, link, &mut sums, flags);
    if !sums.is_empty() {
        result.info_flags.push(BINNING_DONE_FLAG);
    }
    for (index, bins) in sums {
        let raw_bins = bins.into_iter().map(get_raw_bin).collect();
        result.bins.insert(index, raw_bins);
    }
}

/// Adds the integration of each acquisition to its bin, measuring those not measured yet.
fn add_integrations(
    played: &Played<'_>,
    module: &ModuleSetup,
    sequencer: &SequencerSetup,
    link: &mut dyn Link,
    measurements: &mut Measurements,
    sums: &mut BinSums,
    error_flags: &mut Vec<&'static str>,
) {
    let timeline = played.timelines[&(module.get_id(), sequencer.index)];
    for (index, acquisition) in timeline.acquisitions.iter().enumerate() {
        let measured = measurements.remove(&(module.get_id(), sequencer.index, index));
        let measurement = match measured {
            Some(measurement) => measurement,
            None => measure(played, module, sequencer, link, acquisition),
        };
        let (value, is_above) = match measurement {
            Ok(measured) => measured,
            Err(flag) => {
                add_flag(error_flags, flag);
                continue;
            }
        };
        let bin_count = sequencer.bin_counts[&acquisition.acquisition];
        let bins = sums
            .entry(acquisition.acquisition)
            .or_insert_with(|| vec![BinSum::default(); bin_count]);
        let bin = &mut bins[acquisition.bin as usize];
        bin.value += value;
        bin.threshold += u32::from(is_above);
        bin.count += 1;
        bin.is_valid = true;
    }
}

/// Adds the triggers counted in each window: all into one bin, or each into the next one.
fn add_trigger_counts(
    played: &Played<'_>,
    module: &ModuleSetup,
    sequencer: &SequencerSetup,
    link: &mut dyn Link,
    sums: &mut BinSums,
    error_flags: &mut Vec<&'static str>,
) {
    let timeline = played.timelines[&(module.get_id(), sequencer.index)];
    for window in get_count_windows(timeline, timeline.duration) {
        let Some(&bin_count) = sequencer.bin_counts.get(&window.acquisition) else {
            add_flag(error_flags, ACQUISITION_FLAG);
            continue;
        };
        let edges = get_rising_edges(played, module, sequencer, link, window.start, window.stop);
        let bins = sums
            .entry(window.acquisition)
            .or_insert_with(|| vec![BinSum::default(); bin_count]);
        // Each bin that gains, with how many triggers.
        let counted: Vec<(usize, u32)> = if sequencer.is_ttl_stepping {
            let first = window.first_bin as usize;
            (first..first + edges.len()).map(|bin| (bin, 1)).collect()
        } else {
            vec![(window.bin as usize, edges.len() as u32)]
        };
        for (bin, count) in counted {
            let Some(bin) = bins.get_mut(bin) else {
                add_flag(error_flags, BIN_FLAG);
                break;
            };
            bin.count += count;
            bin.is_valid = true;
        }
    }
}

/// A bin as a cluster sends it: a whole number of products of two samples.
fn get_raw_bin(sum: BinSum) -> RawBin {
    RawBin {
        is_valid: sum.is_valid,
        path0: (sum.value.re * BIN_SCALE).round() as i64,
        path1: (sum.value.im * BIN_SCALE).round() as i64,
        threshold: sum.threshold,
        avg_cnt: sum.count,
    }
}

/// A window in which a sequencer counts the triggers of its input, until `stop`: into `bin`,
/// or one trigger after another into the bins from `first_bin` on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CountWindow {
    start: i64,
    stop: i64,
    acquisition: u32,
    first_bin: u32,
    bin: u32,
}

/// The windows that count triggers: each from the `acquire_ttl` that switches counting on to
/// the one that switches it off, which names the bin, or else to `end`.
fn get_count_windows(timeline: &Timeline, end: i64) -> Vec<CountWindow> {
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
fn get_rising_edges(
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

/// Integrates what reaches the inputs over an acquisition, and thresholds it.
fn measure(
    played: &Played<'_>,
    module: &ModuleSetup,
    sequencer: &SequencerSetup,
    link: &mut dyn Link,
    acquisition: &Acquisition,
) -> Measurement {
    // `?` leaves at once with the flag of the weight that was not uploaded.
    let weights = get_weights(sequencer, acquisition).map_err(|path| WEIGHT_FLAGS[path])?;
    let Some(bin_count) = sequencer.bin_counts.get(&acquisition.acquisition) else {
        return Err(ACQUISITION_FLAG);
    };
    if acquisition.bin as usize >= *bin_count {
        return Err(BIN_FLAG);
    }
    let stop = acquisition.time + get_length(&weights);
    let received = receive(played, module, sequencer, link, acquisition.time, stop);
    let output = played.get_output(module.get_id(), sequencer);
    let value = integrate(&output, &received, acquisition.time, &weights, link);
    let rotated = sequencer.rotation[0] * value.re + sequencer.rotation[1] * value.im;
    Ok((value, rotated > sequencer.threshold))
}

/// When the integration of an acquisition ends; `None` if a weight it needs was not uploaded.
fn get_end_time(sequencer: &SequencerSetup, acquisition: &Acquisition) -> Option<i64> {
    match get_weights(sequencer, acquisition) {
        Ok(weights) => Some(acquisition.time + get_length(&weights)),
        Err(_) => None,
    }
}

/// How many samples an acquisition with these weights integrates.
fn get_length(weights: &[Vec<f64>; PATH_COUNT]) -> i64 {
    weights[0].len().max(weights[1].len()) as i64
}

/// The weights of each path: ones over the integration length for an acquisition without
/// weights. An error is the path whose weight was not uploaded.
fn get_weights(
    sequencer: &SequencerSetup,
    acquisition: &Acquisition,
) -> Result<[Vec<f64>; PATH_COUNT], usize> {
    let Some(indices) = acquisition.weights else {
        let ones = vec![1.0; sequencer.integration_length];
        return Ok([ones.clone(), ones]);
    };
    let get_weight = |path: usize| sequencer.weights.get(&indices[path]).cloned().ok_or(path);
    Ok([get_weight(0)?, get_weight(1)?])
}

/// What reaches the inputs of a sequencer over a stretch: a sample each nanosecond, path 0
/// plus i times path 1, before demodulation, and the white noise on it.
struct Received {
    samples: Vec<Complex64>,
    /// The standard deviation of the noise on the real and on the imaginary part of each
    /// sample, which are independent of each other and of every other sample.
    noise: [f64; PATH_COUNT],
}

/// What reaches the inputs of a sequencer from `start` until `stop`.
fn receive(
    played: &Played<'_>,
    module: &ModuleSetup,
    sequencer: &SequencerSetup,
    link: &mut dyn Link,
    start: i64,
    stop: i64,
) -> Received {
    let mut samples = vec![Complex64::ZERO; (stop - start).max(0) as usize];
    let noise = receive_into(played, module, sequencer, link, start, &mut samples);
    Received { samples, noise }
}

/// Adds what reaches the inputs of a sequencer from `start` on to samples, and gives the
/// standard deviation of the noise on the real and on the imaginary part of each.
fn receive_into(
    played: &Played<'_>,
    module: &ModuleSetup,
    sequencer: &SequencerSetup,
    link: &mut dyn Link,
    start: i64,
    samples: &mut [Complex64],
) -> [f64; PATH_COUNT] {
    if module.is_rf() {
        receive_rf_into(played, module, sequencer, link, start, samples)
    } else {
        receive_baseband_into(played, module, sequencer, link, start, samples)
    }
}

/// [`receive_into`] for the one RF input of a module, which carries both paths.
fn receive_rf_into(
    played: &Played<'_>,
    module: &ModuleSetup,
    sequencer: &SequencerSetup,
    link: &mut dyn Link,
    start: i64,
    samples: &mut [Complex64],
) -> [f64; PATH_COUNT] {
    let is_acquired = sequencer.inputs.iter().any(|channels| !channels.is_empty());
    if !is_acquired {
        return [0.0; PATH_COUNT];
    }
    let stop = start + samples.len() as i64;
    let input = Port {
        cluster: module.cluster,
        slot: module.slot,
        index: 0,
    };
    let scale = get_factor(-module.input_attenuation);
    for tone in link.get_arriving(played, input, start, stop) {
        add_tone(samples, start, &tone, module.input_frequency, |sample| {
            sample * scale
        });
    }
    // The mixer that brings an RF input down turns its noise, which stays as it was.
    [link.get_noise(input) * scale; PATH_COUNT]
}

/// [`receive_into`] for baseband inputs: each path hears the sum of its channels.
fn receive_baseband_into(
    played: &Played<'_>,
    module: &ModuleSetup,
    sequencer: &SequencerSetup,
    link: &mut dyn Link,
    start: i64,
    samples: &mut [Complex64],
) -> [f64; PATH_COUNT] {
    let stop = start + samples.len() as i64;
    let mut noise = [0.0_f64; PATH_COUNT];
    let paths = [Complex64::ONE, Complex64::i()];
    for path in 0..PATH_COUNT {
        for channel in &sequencer.inputs[path] {
            let input = Port {
                cluster: module.cluster,
                slot: module.slot,
                index: *channel,
            };
            let gain = module.input_gains.get(*channel as usize).copied();
            let scale = get_factor(gain.unwrap_or_default());
            for tone in link.get_arriving(played, input, start, stop) {
                add_tone(samples, start, &tone, 0.0, |sample| {
                    paths[path] * sample.re * scale
                });
            }
            // Independent noises add as the root of the sum of their squares.
            noise[path] = noise[path].hypot(link.get_noise(input) * scale);
        }
    }
    noise
}

/// Adds the samples of a tone, lowered by a frequency, to those of a stretch from `start`, each
/// as a function gives it.
fn add_tone(
    samples: &mut [Complex64],
    start: i64,
    tone: &Tone,
    lowered_by: f64,
    // The compiler builds a copy of `add_tone` for each function passed, so calling it costs
    // nothing.
    get_sample: impl Fn(Complex64) -> Complex64,
) {
    let stop = start + samples.len() as i64;
    let (from, to) = (tone.start.max(start), tone.get_stop().min(stop));
    let step = get_rotation(tone.frequency - lowered_by);
    let mut carrier = Complex64::ONE;
    for time in from..to {
        if (time - from) % RESYNC_SAMPLES == 0 {
            carrier = tone.get_carrier(time, lowered_by);
        }
        let sample = tone.envelope[(time - tone.start) as usize] * carrier;
        samples[(time - start) as usize] += get_sample(sample);
        carrier *= step;
    }
}

/// What a carrier of a frequency in Hz turns by in a nanosecond.
fn get_rotation(frequency: f64) -> Complex64 {
    Complex64::cis(TAU * frequency / NANOSECONDS_PER_SECOND)
}

/// The weighted sum of what was received, demodulated by the NCO if the sequencer does so: of
/// its real part with the weights of path 0, and of its imaginary part with those of path 1.
///
/// The noise on the sum is drawn at once where its distribution is that of the sum of the noise
/// on each sample: where the noise on the parts of a sample is alike, which demodulation turns
/// into noise of the same kind, or where it is not demodulated. Otherwise it is drawn on each
/// sample.
fn integrate(
    output: &SequencerOutput<'_>,
    received: &Received,
    start: i64,
    weights: &[Vec<f64>; PATH_COUNT],
    link: &mut dyn Link,
) -> Complex64 {
    let setup = output.setup;
    let [real_noise, imaginary_noise] = received.noise;
    let is_noisy = real_noise > 0.0 || imaginary_noise > 0.0;
    let is_drawn_at_once = !setup.is_demodulated || real_noise == imaginary_noise;
    let mut sum = Complex64::ZERO;
    let mut squares = [0.0; PATH_COUNT];
    let nco_start = start - setup.demodulation_delay;
    let segments = if setup.is_demodulated {
        output.get_segments(nco_start, nco_start + received.samples.len() as i64)
    } else {
        Vec::new()
    };
    let mut demodulator = Demodulator::new(output, nco_start, &segments);
    for (index, sample) in received.samples.iter().enumerate() {
        let mut sample = *sample;
        if is_noisy && !is_drawn_at_once {
            let normal = link.draw_normal();
            sample += Complex64::new(normal.re * real_noise, normal.im * imaginary_noise);
        }
        if setup.is_demodulated {
            sample *= demodulator.get_turn(nco_start + index as i64);
        }
        let weight = |path: usize| weights[path].get(index).copied().unwrap_or_default();
        sum += Complex64::new(weight(0) * sample.re, weight(1) * sample.im);
        for (path, square) in squares.iter_mut().enumerate() {
            *square += weight(path) * weight(path);
        }
    }
    if is_noisy && is_drawn_at_once {
        let normal = link.draw_normal();
        sum += Complex64::new(
            normal.re * real_noise * squares[0].sqrt(),
            normal.im * imaginary_noise * squares[1].sqrt(),
        );
    }
    sum
}

/// The NCO of a sequencer as it demodulates, a nanosecond after another. It turns at its
/// frequency from each of its updates on.
///
/// The `'a` says it borrows the output whose NCO it is, and the stretches of its frequency.
struct Demodulator<'a> {
    output: &'a SequencerOutput<'a>,
    /// The stretches of one frequency still to come. `Peekable` lets the next one be looked at
    /// before it is taken.
    segments: Peekable<std::slice::Iter<'a, Segment>>,
    carrier: Complex64,
    step: Complex64,
    /// When the carrier was last worked out from the phase, rather than turned by a step.
    synced: i64,
}

impl<'a> Demodulator<'a> {
    /// The NCO from `start` on, over the stretches of one frequency that follow.
    fn new(output: &'a SequencerOutput<'a>, start: i64, segments: &'a [Segment]) -> Self {
        Self {
            output,
            segments: segments.iter().peekable(),
            carrier: Complex64::ONE,
            step: Complex64::ONE,
            synced: start,
        }
    }

    /// What the sample at a time is multiplied by. It is asked for each nanosecond in turn.
    fn get_turn(&mut self, time: i64) -> Complex64 {
        if let Some(segment) = self.segments.next_if(|segment| segment.start <= time) {
            let frequency = segment.frequency as f64 / QUARTER_HERTZ_PER_HERTZ;
            self.step = get_rotation(-frequency);
            self.synced = time - RESYNC_SAMPLES;
        }
        if time - self.synced >= RESYNC_SAMPLES {
            self.carrier = Complex64::cis(-TAU * get_phase_turns(self.output.get_nco_phase(time)));
            self.synced = time;
        }
        let turn = self.carrier;
        self.carrier *= self.step;
        turn
    }
}

/// Records what reaches the inputs from each acquisition of the sequencer the scope follows:
/// the last one, or of an averaged path the sum of all.
fn record_scope(
    played: &Played<'_>,
    module: &ModuleSetup,
    link: &mut dyn Link,
) -> Option<ScopeTrace> {
    let sequencer = module
        .sequencers
        .iter()
        .find(|sequencer| sequencer.index == module.scope.sequencer)?;
    let acquisitions = &played.timelines[&(module.get_id(), sequencer.index)].acquisitions;
    // `?` gives `None`, no trace, if nothing was acquired.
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

/// The flags of a recorded trace, on the sequencer the scope follows.
fn add_scope_flags(scope: &ScopeTrace, triggering: &mut SequencerResult) {
    for path in 0..PATH_COUNT {
        triggering.info_flags.push(SCOPE_DONE_FLAGS[path]);
        if scope.is_out_of_range[path] {
            triggering.info_flags.push(SCOPE_OUT_OF_RANGE_FLAGS[path]);
        }
    }
}

impl Played<'_> {
    /// The output of one of the sequencers.
    fn get_output<'a>(&'a self, slot: u32, sequencer: &'a SequencerSetup) -> SequencerOutput<'a> {
        SequencerOutput {
            setup: sequencer,
            timeline: self.timelines[&(slot, sequencer.index)],
        }
    }

    /// The module that an output is on, if it takes part in the run.
    fn get_module(&self, output: Port) -> Option<&ModuleSetup> {
        self.modules
            .iter()
            .find(|module| module.cluster == output.cluster && module.slot == output.slot)
    }
}

/// What a link reads of a run: `Outputs` is the trait it asks through.
impl Outputs for Played<'_> {
    fn get_tones(&self, output: Port, start: i64, stop: i64) -> Vec<Tone> {
        let Some(module) = self.get_module(output) else {
            return Vec::new();
        };
        let mut tones = Vec::new();
        for sequencer in &module.sequencers {
            for carrier in get_carriers(module, sequencer, output.index) {
                let played = self.get_output(module.get_id(), sequencer);
                let key = (module.get_id(), sequencer.index);
                let mut cache = self.envelopes.borrow_mut();
                tones.extend(played.get_cached_tones(key, start, stop, &carrier, &mut cache));
            }
        }
        tones
    }

    fn is_played(&self, output: Port, start: i64, stop: i64) -> bool {
        let Some(module) = self.get_module(output) else {
            return false;
        };
        module.sequencers.iter().any(|sequencer| {
            !get_carriers(module, sequencer, output.index).is_empty()
                && self
                    .get_output(module.get_id(), sequencer)
                    .is_active(start, stop)
        })
    }
}

/// How an output of a module carries a sequencer: once for an RF output, which carries both
/// paths, and once for each path that plays on a baseband one.
fn get_carriers(module: &ModuleSetup, sequencer: &SequencerSetup, output: u32) -> Vec<Carrier> {
    if module.is_rf() {
        get_rf_carriers(module, sequencer, output)
    } else {
        get_baseband_carriers(sequencer, output)
    }
}

/// [`get_carriers`] for an RF output: none if the sequencer does not play on it.
fn get_rf_carriers(module: &ModuleSetup, sequencer: &SequencerSetup, output: u32) -> Vec<Carrier> {
    // Each RF output is a pair of channels.
    let is_played = sequencer
        .outputs
        .iter()
        .flatten()
        .any(|channel| channel / PATH_COUNT as u32 == output);
    let index = output as usize;
    if !is_played || index >= PATH_COUNT {
        return Vec::new();
    }
    let marker_mask = match module.module_type {
        ModuleType::QrmRf => READOUT_OUTPUT_MARKER,
        _ => 1 << output,
    };
    vec![Carrier {
        lo_frequency: module.output_frequencies[index],
        scale: get_factor(-module.output_attenuations[index]),
        turn: Complex64::ONE,
        marker_mask: Some(marker_mask),
    }]
}

/// [`get_carriers`] for a baseband output: one for each path that plays on it.
fn get_baseband_carriers(sequencer: &SequencerSetup, output: u32) -> Vec<Carrier> {
    let turns = [Complex64::ONE, -Complex64::i()];
    (0..PATH_COUNT)
        .filter(|path| sequencer.outputs[*path].contains(&output))
        .map(|path| Carrier {
            lo_frequency: 0.0,
            scale: 1.0,
            turn: turns[path],
            marker_mask: None,
        })
        .collect()
}

/// Whether a module has inputs that acquire.
fn is_acquiring(module: &ModuleSetup) -> bool {
    matches!(module.module_type, ModuleType::Qrm | ModuleType::QrmRf)
}

/// The factor on an amplitude of a gain in dB.
fn get_factor(decibels: f64) -> f64 {
    10.0_f64.powf(decibels / DECIBELS_PER_DECADE)
}

/// Raises a flag, once.
fn add_flag(flags: &mut Vec<&'static str>, flag: &'static str) {
    if !flags.contains(&flag) {
        flags.push(flag);
    }
}

/// Appends a message to the log of a sequencer.
fn add_to_log(log: &mut String, message: &str) {
    if !log.is_empty() {
        log.push_str(", ");
    }
    log.push_str(message);
}

#[cfg(test)]
mod tests {
    use super::setup::ScopeSetup;
    use super::*;
    use crate::qblox::link::{Cable, Cables, Silence};
    use crate::qblox::q1asm::{MAX_INSTRUCTION_COUNT, assemble};

    const SLOT: u32 = 4;
    const DRIVE_SLOT: u32 = 2;
    const LENGTH: usize = 100;
    const LO_FREQUENCY: f64 = 7.1e9;
    /// 102.5 MHz, in quarter hertz.
    const NCO_FREQUENCY: i64 = 410_000_000;
    /// A raw bin is a whole number, so a sum is known to half of one a sample.
    const TOLERANCE: f64 = 2.0;
    const PULSE: &str = "set_mrk 3\nplay 0,1,20\nacquire 0,0,180\nstop\n";

    fn get_sequencer(source: &str) -> SequencerSetup {
        SequencerSetup {
            program: assemble(source, MAX_INSTRUCTION_COUNT).unwrap(),
            waveforms: BTreeMap::from([(0, vec![0.5; 200]), (1, vec![-0.25; 200])]),
            weights: BTreeMap::from([(0, vec![1.0; 50]), (1, vec![0.5; 50])]),
            bin_counts: BTreeMap::from([(0, 2)]),
            gains: [1.0, 1.0],
            integration_length: LENGTH,
            rotation: [1.0, 0.0],
            outputs: [vec![0], vec![1]],
            inputs: [vec![0], vec![1]],
            ..SequencerSetup::default()
        }
    }

    fn get_module(module_type: ModuleType, sequencer: SequencerSetup) -> ModuleSetup {
        ModuleSetup {
            cluster: 0,
            slot: SLOT,
            module_type,
            sequencers: vec![sequencer],
            output_frequencies: [LO_FREQUENCY; 2],
            input_frequency: LO_FREQUENCY,
            output_attenuations: [0.0; 2],
            input_attenuation: 0.0,
            input_gains: [0.0; 2],
            scope: ScopeSetup::default(),
        }
    }

    fn get_cable(index: u32, delay: i64) -> Cable {
        let port = Port {
            cluster: 0,
            slot: SLOT,
            index,
        };
        Cable {
            output: port,
            input: port,
            gain: 1.0,
            delay,
        }
    }

    fn get_loop() -> Cables {
        Cables(vec![get_cable(0, 0), get_cable(1, 0)])
    }

    /// The first bin of the first acquisition, as a number of full-scale samples.
    fn get_bin(results: &BTreeMap<u32, ModuleResult>) -> Complex64 {
        let bin = results[&SLOT].sequencers[&0].bins[&0][0];
        Complex64::new(bin.path0 as f64, bin.path1 as f64) / BIN_SCALE
    }

    fn assert_close(left: Complex64, right: Complex64) {
        assert!(
            (left - right).norm() < TOLERANCE / BIN_SCALE,
            "{left} is not {right}"
        );
    }

    /// Notes when each run starts, and the start of each stretch that is asked for.
    #[derive(Default)]
    struct Listener(Vec<Option<i64>>);

    impl Link for Listener {
        fn start_run(&mut self) {
            self.0.push(None);
        }

        fn get_arriving(&mut self, _: &dyn Outputs, _: Port, start: i64, _: i64) -> Vec<Tone> {
            if self.0.last() != Some(&Some(start)) {
                self.0.push(Some(start));
            }
            Vec::new()
        }
    }

    #[test]
    fn a_link_is_asked_for_the_acquisitions_of_every_sequencer_the_earliest_first() {
        let mut first = get_sequencer("wait 100\nacquire 0,0,200\nacquire 0,1,100\nstop\n");
        first.bin_counts = BTreeMap::from([(0, 2)]);
        let mut second = get_sequencer("wait 200\nacquire 0,0,200\nacquire 0,1,100\nstop\n");
        second.index = 1;
        let mut module = get_module(ModuleType::Qrm, first);
        module.sequencers.push(second);
        let mut listener = Listener::default();

        run(std::slice::from_ref(&module), &mut listener);

        // The scope then records the last acquisition of the sequencer it follows.
        let expected = [None, Some(100), Some(200), Some(300), Some(400), Some(300)];
        assert_eq!(listener.0, expected);
    }

    #[test]
    fn a_baseband_module_acquires_what_its_cables_bring_back() {
        let module = get_module(ModuleType::Qrm, get_sequencer(PULSE));

        let results = run(&[module], &mut get_loop());

        let sequencer = &results[&SLOT].sequencers[&0];
        assert_close(
            get_bin(&results),
            Complex64::new(0.5, -0.25) * LENGTH as f64,
        );
        assert_eq!(sequencer.bins[&0][0].avg_cnt, 1);
        assert!(!sequencer.bins[&0][1].is_valid);
        assert!(sequencer.error_flags.is_empty());
        assert!(sequencer.info_flags.contains(&BINNING_DONE_FLAG));
    }

    #[test]
    fn a_sequencer_that_waits_on_its_own_result_measures_what_it_played() {
        let measure = |program: &str| {
            let mut sequencer = get_sequencer(program);
            sequencer.trigger_sending = Some((1, false));
            get_bin(&run(
                &[get_module(ModuleType::Qrm, sequencer)],
                &mut get_loop(),
            ))
        };

        let waiting = measure("play 0,1,4\nacquire 0,0,1000\nset_cond 1,1,0,4\nwait 4\nstop\n");
        let plain = measure("play 0,1,4\nacquire 0,0,1000\nwait 4\nstop\n");

        assert_close(waiting, plain);
        assert_close(plain, Complex64::new(0.5, -0.25) * LENGTH as f64);
    }

    #[test]
    fn a_sequencer_plays_on_what_another_measured() {
        // A strong pulse and then none, each measured and sent to address 1.
        let measuring = "set_awg_gain 32767,32767\nplay 0,1,4\nacquire 0,0,1996\n\
                         set_awg_gain 0,0\nplay 0,1,4\nacquire 0,1,1996\nstop\n";
        // A pulse 500 ns into each shot if a result was counted, acquired 100 ns later.
        let conditional = "set_cond 1,1,0,4\nplay 0,1,100\nset_cond 1,1,1,4\nupd_param 100\n\
                           set_cond 0,0,0,0\n";
        let playing = format!(
            "set_latch_en 1,4\nlatch_rst 496\n{conditional}acquire 0,0,1396\n\
             latch_rst 4\nwait 496\n{conditional}acquire 0,1,100\nstop\n"
        );
        let mut sending = get_sequencer(measuring);
        sending.threshold = 25.0;
        sending.trigger_sending = Some((1, false));
        let mut counting = get_sequencer(&playing);
        counting.index = 1;
        let mut module = get_module(ModuleType::Qrm, sending);
        module.sequencers.push(counting);

        let results = run(&[module], &mut get_loop());

        let get_value = |sequencer: usize, bin: usize| {
            let bin = results[&SLOT].sequencers[&sequencer].bins[&0][bin];
            assert_eq!(bin.avg_cnt, 1);
            Complex64::new(bin.path0 as f64, bin.path1 as f64) / BIN_SCALE
        };
        assert_eq!(get_value(0, 0).re.round(), 50.0);
        assert_close(get_value(0, 1), Complex64::ZERO);
        // The pulse is acquired from 604 ns: the wait after it lasts 4 ns when it plays.
        assert_close(get_value(1, 0), Complex64::new(0.5, -0.25) * 96.0);
        assert_close(get_value(1, 1), Complex64::ZERO);
        assert!(results[&SLOT].sequencers[&1].error_flags.is_empty());
    }

    #[test]
    fn a_result_that_is_inverted_before_it_is_sent_plays_on_the_opposite() {
        let measuring = "play 0,1,4\nacquire 0,0,996\nstop\n";
        let playing = "set_latch_en 1,500\nset_cond 1,4,0,4\nplay 0,1,100\nset_cond 0,0,0,0\n\
                       acquire 0,0,100\nstop\n";
        let mut sending = get_sequencer(measuring);
        sending.trigger_sending = Some((3, true));
        let mut counting = get_sequencer(playing);
        counting.index = 1;
        counting.trigger_counting[2].threshold = 1;
        let mut module = get_module(ModuleType::Qrm, sending);
        module.sequencers.push(counting);
        let bin = |threshold: f64| {
            let mut module = module.clone();
            module.sequencers[0].threshold = threshold;
            let results = run(&[module], &mut get_loop());
            results[&SLOT].sequencers[&1].bins[&0][0].path0
        };

        // Above the threshold, the result is 1, sent as 0: no trigger.
        assert_eq!(bin(25.0), 0);
        assert_ne!(bin(75.0), 0);
    }

    /// Three short pulses in a window that counts the triggers of input 0.
    const THREE_PULSES: &str = "acquire_ttl 0,0,1,4\nplay 2,2,50\nplay 2,2,50\nplay 2,2,50\n\
                                acquire_ttl 0,0,0,4\nstop\n";

    fn get_counting(source: &str) -> SequencerSetup {
        let mut sequencer = get_sequencer(source);
        sequencer.waveforms.insert(2, vec![0.5; 10]);
        sequencer.bin_counts.insert(0, 4);
        sequencer.ttl_threshold = 0.25;
        sequencer
    }

    fn get_counts(results: &BTreeMap<u32, ModuleResult>, sequencer: usize) -> Vec<u32> {
        let bins = &results[&SLOT].sequencers[&sequencer].bins[&0];
        bins.iter().map(|bin| bin.avg_cnt).collect()
    }

    #[test]
    fn a_window_counts_the_times_its_input_rises_above_the_threshold() {
        let module = get_module(ModuleType::Qrm, get_counting(THREE_PULSES));
        assert_eq!(
            get_counts(&run(std::slice::from_ref(&module), &mut get_loop()), 0),
            [3, 0, 0, 0]
        );

        let mut stepping = module.clone();
        stepping.sequencers[0].is_ttl_stepping = true;
        assert_eq!(
            get_counts(&run(&[stepping], &mut get_loop()), 0),
            [1, 1, 1, 0]
        );

        let mut high = module;
        high.sequencers[0].ttl_threshold = 0.5;
        let results = run(&[high], &mut get_loop());
        assert_eq!(get_counts(&results, 0), [0, 0, 0, 0]);
        assert!(results[&SLOT].sequencers[&0].bins[&0][0].is_valid);
    }

    #[test]
    fn each_trigger_counted_on_an_input_is_sent() {
        let playing = "set_latch_en 1,600\nset_cond 1,1,0,4\nplay 0,1,100\nset_cond 0,0,0,0\n\
                       acquire 0,0,100\nstop\n";
        let is_played = |count_threshold: u32| {
            let mut sending = get_counting(THREE_PULSES);
            sending.trigger_sending = Some((1, false));
            let mut counting = get_sequencer(playing);
            counting.index = 1;
            counting.trigger_counting[0].threshold = count_threshold;
            let mut module = get_module(ModuleType::Qrm, sending);
            module.sequencers.push(counting);
            let results = run(&[module], &mut get_loop());
            results[&SLOT].sequencers[&1].bins[&0][0].path0 != 0
        };

        assert!(is_played(3));
        assert!(!is_played(4));
    }

    #[test]
    fn an_input_with_no_cable_hears_silence() {
        let module = get_module(ModuleType::Qrm, get_sequencer(PULSE));

        let results = run(&[module], &mut Silence);

        let bin = results[&SLOT].sequencers[&0].bins[&0][0];
        assert_eq!((bin.path0, bin.path1, bin.avg_cnt), (0, 0, 1));
    }

    #[test]
    fn what_is_modulated_and_demodulated_by_one_nco_comes_back_as_it_was_played() {
        let mut sequencer = get_sequencer(PULSE);
        sequencer.nco_frequency = NCO_FREQUENCY;
        sequencer.is_modulated = true;
        sequencer.is_demodulated = true;
        let module = get_module(ModuleType::Qrm, sequencer);

        let results = run(&[module], &mut get_loop());

        assert_close(
            get_bin(&results),
            Complex64::new(0.5, -0.25) * LENGTH as f64,
        );
    }

    #[test]
    fn an_rf_module_acquires_its_own_output_turned_by_the_delay_of_the_cable() {
        let mut sequencer = get_sequencer(PULSE);
        sequencer.nco_frequency = NCO_FREQUENCY;
        sequencer.is_modulated = true;
        sequencer.is_demodulated = true;
        let mut module = get_module(ModuleType::QrmRf, sequencer);
        module.output_attenuations = [20.0, 0.0];
        module.input_attenuation = 6.0;
        let delay = 10;

        let results = run(&[module], &mut Cables(vec![get_cable(0, delay)]));

        // 7.2025 GHz over 10 ns is 72.025 turns, which the carrier is behind by.
        let turned = Complex64::cis(-TAU * 0.025);
        let scale = 0.1 * 10.0_f64.powf(-6.0 / 20.0);
        let expected = Complex64::new(0.5, -0.25) * turned * scale * LENGTH as f64;
        assert_close(get_bin(&results), expected);
    }

    #[test]
    fn an_rf_output_plays_only_while_its_marker_is_set() {
        let source = "play 0,1,20\nacquire 0,0,180\nstop\n";
        let module = get_module(ModuleType::QrmRf, get_sequencer(source));
        let mut overridden = module.clone();
        overridden.sequencers[0].marker_override = Some(READOUT_OUTPUT_MARKER);

        let silent = run(&[module], &mut Cables(vec![get_cable(0, 0)]));
        let played = run(&[overridden], &mut Cables(vec![get_cable(0, 0)]));

        assert_eq!(get_bin(&silent), Complex64::ZERO);
        assert_close(get_bin(&played), Complex64::new(0.5, -0.25) * LENGTH as f64);
    }

    #[test]
    fn a_drive_module_is_heard_by_a_readout_module_started_with_it() {
        let mut drive = get_module(
            ModuleType::QcmRf,
            get_sequencer("set_mrk 2\nplay 0,1,200\nstop\n"),
        );
        drive.slot = DRIVE_SLOT;
        drive.sequencers[0].outputs = [vec![2], vec![3]];
        let readout = get_module(
            ModuleType::QrmRf,
            get_sequencer("wait 20\nacquire 0,0,180\nstop\n"),
        );
        let cable = Cable {
            output: Port {
                cluster: 0,
                slot: DRIVE_SLOT,
                index: 1,
            },
            gain: 0.5,
            ..get_cable(0, 0)
        };

        let results = run(&[drive, readout], &mut Cables(vec![cable]));

        assert_close(
            get_bin(&results),
            Complex64::new(0.25, -0.125) * LENGTH as f64,
        );
        assert!(results[&DRIVE_SLOT].sequencers[&0].bins.is_empty());
    }

    #[test]
    fn weights_scale_each_path_and_a_threshold_counts_the_turned_result() {
        let source = "play 0,1,20\nacquire_weighed 0,1,0,1,180\nstop\n";
        let mut sequencer = get_sequencer(source);
        // Turned a quarter of a turn, path 1 is what is compared.
        sequencer.rotation = [0.0, -1.0];
        sequencer.threshold = 6.0;
        let mut below = sequencer.clone();
        below.threshold = 6.5;

        let counted = run(&[get_module(ModuleType::Qrm, sequencer)], &mut get_loop());
        let missed = run(&[get_module(ModuleType::Qrm, below)], &mut get_loop());

        // 50 samples: 0.5 with a weight of 1, and -0.25 with one of 0.5.
        let bin = counted[&SLOT].sequencers[&0].bins[&0][1];
        assert_eq!(bin.path0, (25.0 * BIN_SCALE) as i64);
        assert_eq!(bin.path1, (-6.25 * BIN_SCALE) as i64);
        assert_eq!(bin.threshold, 1);
        assert_eq!(missed[&SLOT].sequencers[&0].bins[&0][1].threshold, 0);
    }

    #[test]
    fn bins_sum_over_the_shots_of_a_program() {
        let source =
            "move 3,R0\nshot: play 0,1,20\nacquire 0,0,180\nwait 800\nloop R0,@shot\nstop\n";
        let module = get_module(ModuleType::Qrm, get_sequencer(source));

        let results = run(&[module], &mut get_loop());

        let bin = results[&SLOT].sequencers[&0].bins[&0][0];
        assert_eq!(bin.avg_cnt, 3);
        assert_eq!(bin.path0, (150.0 * BIN_SCALE) as i64);
    }

    #[test]
    fn what_was_not_uploaded_raises_a_flag_and_is_skipped() {
        let source = "play 0,7,20\nacquire 3,0,100\nacquire 0,2,100\nacquire_weighed 0,0,0,9,100\n\
                      acquire 0,1,100\nstop\n";
        let module = get_module(ModuleType::Qrm, get_sequencer(source));

        let results = run(&[module], &mut get_loop());

        let sequencer = &results[&SLOT].sequencers[&0];
        assert_eq!(
            sequencer.error_flags,
            [
                WAVEFORM_FLAGS[1],
                ACQUISITION_FLAG,
                BIN_FLAG,
                WEIGHT_FLAGS[1]
            ]
        );
        assert!(sequencer.log.contains("waveform 7"), "{}", sequencer.log);
        let counts: Vec<u32> = sequencer.bins[&0].iter().map(|bin| bin.avg_cnt).collect();
        assert_eq!(counts, [0, 1]);
    }

    #[test]
    fn a_program_that_stops_in_error_keeps_what_it_acquired_before() {
        let source = "play 0,1,20\nacquire 0,0,180\nwait 2\nacquire 0,1,100\nstop\n";
        let module = get_module(ModuleType::Qrm, get_sequencer(source));

        let results = run(&[module], &mut get_loop());

        let sequencer = &results[&SLOT].sequencers[&0];
        assert_eq!(sequencer.error_flags, [core::ILLEGAL_REAL_TIME_FLAG]);
        assert!(sequencer.log.contains("line 3"), "{}", sequencer.log);
        assert_eq!(sequencer.bins[&0][0].avg_cnt, 1);
        assert_eq!(sequencer.bins[&0][1].avg_cnt, 0);
    }

    /// Noise of a standard deviation at every input, drawn by Box and Muller from a
    /// generator of its own.
    struct Noise(f64, u64);

    impl Link for Noise {
        fn get_arriving(&mut self, _: &dyn Outputs, _: Port, _: i64, _: i64) -> Vec<Tone> {
            Vec::new()
        }

        fn get_noise(&self, _: Port) -> f64 {
            self.0
        }

        fn draw_normal(&mut self) -> Complex64 {
            let mut draw = || {
                self.1 ^= self.1 << 13;
                self.1 ^= self.1 >> 7;
                self.1 ^= self.1 << 17;
                (self.1 >> 11) as f64 / (1_u64 << 53) as f64
            };
            let (first, second) = (1.0 - draw(), draw());
            Complex64::from_polar((-2.0 * first.ln()).sqrt(), TAU * second)
        }
    }

    fn get_deviation(values: impl Iterator<Item = f64> + Clone) -> f64 {
        let count = values.clone().count() as f64;
        let mean = values.clone().sum::<f64>() / count;
        (values.map(|value| (value - mean).powi(2)).sum::<f64>() / count).sqrt()
    }

    #[test]
    fn the_noise_at_an_input_is_drawn_as_the_sum_of_that_on_each_sample() {
        let source = "move 400,R0\nmove 0,R1\nshot: acquire 0,R1,1000\nadd R1,1,R1\n\
                      loop R0,@shot\nstop\n";
        let mut sequencer = get_sequencer(source);
        sequencer.bin_counts = BTreeMap::from([(0, 400)]);
        let mut module = get_module(ModuleType::Qrm, sequencer);
        module.scope.is_averaged = [true, false];

        let results = run(&[module], &mut Noise(0.01, 7));

        // Each bin sums the noise of 100 samples; the averaged scope, that of 400 acquisitions.
        let bins = &results[&SLOT].sequencers[&0].bins[&0];
        let parts = [0, 1].map(|path| {
            let values = bins.iter().map(move |bin| {
                let value = if path == 0 { bin.path0 } else { bin.path1 };
                value as f64 / BIN_SCALE
            });
            get_deviation(values)
        });
        assert!((parts[0] / 0.1 - 1.0).abs() < 0.15, "{parts:?}");
        assert!((parts[1] / 0.1 - 1.0).abs() < 0.15, "{parts:?}");
        let trace = results[&SLOT].scope.as_ref().unwrap();
        let samples = trace.samples.clone().map(|path| {
            get_deviation(
                path.into_iter()
                    .map(|sample| f64::from(sample) / MAX_SAMPLE_VALUE),
            )
        });
        assert!((samples[0] / 0.2 - 1.0).abs() < 0.05, "{samples:?}");
        assert!((samples[1] / 0.01 - 1.0).abs() < 0.05, "{samples:?}");
    }

    #[test]
    fn the_scope_records_the_inputs_from_the_last_acquisition_on() {
        let source =
            "move 2,R0\nshot: wait 10\nacquire 0,0,10\nplay 0,1,980\nloop R0,@shot\nstop\n";
        let module = get_module(ModuleType::Qrm, get_sequencer(source));
        let mut averaged = module.clone();
        averaged.scope.is_averaged = [true, false];

        let last = run(&[module], &mut get_loop());
        let summed = run(&[averaged], &mut get_loop());

        // The waveform starts 10 ns after the acquisition, and lasts 200 ns.
        let trace = last[&SLOT].scope.as_ref().unwrap();
        assert_eq!(trace.samples[0].len(), SCOPE_LENGTH as usize);
        assert_eq!(trace.samples[0][9..11], [0, 1024]);
        assert_eq!(trace.samples[1][209..211], [-512, 0]);
        assert_eq!(trace.trace_counts, [0, 0]);
        // Summed, the trace of the first shot also holds the waveform of the second.
        let trace = summed[&SLOT].scope.as_ref().unwrap();
        assert_eq!(trace.trace_counts, [2, 0]);
        assert_eq!(trace.samples[0][10], 2048);
        assert_eq!(trace.samples[0][1010], 1024);
        assert_eq!(trace.samples[1][10], -512);
        let flags = &last[&SLOT].sequencers[&0].info_flags;
        assert!(flags.contains(&SCOPE_DONE_FLAGS[0]) && flags.contains(&SCOPE_DONE_FLAGS[1]));
    }

    #[test]
    fn a_sample_beyond_full_scale_is_clipped_and_flagged_on_the_scope() {
        let mut sequencer = get_sequencer(PULSE);
        sequencer.offsets = [0.75, 0.0];
        let mut module = get_module(ModuleType::Qrm, sequencer);
        module.input_gains = [6.0, 0.0];

        let results = run(&[module], &mut get_loop());

        let trace = results[&SLOT].scope.as_ref().unwrap();
        assert_eq!(trace.samples[0][0], 2047);
        assert_eq!(trace.is_out_of_range, [true, false]);
        let flags = &results[&SLOT].sequencers[&0].info_flags;
        assert!(flags.contains(&SCOPE_OUT_OF_RANGE_FLAGS[0]));
    }
}
