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

//! A run of the started sequencers of a cluster, all from one start: what they send out of the
//! outputs, and what they acquire of what comes back to the inputs.

pub(crate) mod core;
mod measure;
pub(crate) mod network;
pub(crate) mod output;
mod scope;
pub(crate) mod setup;
pub(crate) mod timeline;
mod triggers;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use num_complex::Complex64;

use self::core::{Core, Progress, RunError};
use self::measure::{get_end_time, measure};
use self::network::{Network, Trigger};
use self::output::{Carrier, EnvelopeCache, SequencerOutput};
use self::scope::{add_scope_flags, record_scope};
pub(crate) use self::setup::get_module_id;
use self::setup::{ModuleSetup, SequencerSetup, get_cluster};
use self::timeline::{Acquisition, Timeline};
use self::triggers::{get_count_windows, get_rising_edges, send_counted_triggers, send_triggers};
use super::link::{Link, Outputs, Port, Tone};
use super::module::{ModuleType, RawBin};

/// An input is sampled as a signed number of 12 bits.
const MAX_SAMPLE_VALUE: f64 = 2048.0;
/// A bin holds a sum of products of two samples.
const BIN_SCALE: f64 = MAX_SAMPLE_VALUE * MAX_SAMPLE_VALUE;
const DECIBELS_PER_DECADE: f64 = 20.0;
const PATH_COUNT: usize = 2;
/// The RF output a marker switches on: of a QCM-RF the marker of its number, and of a QRM-RF
/// the second marker.
const READOUT_OUTPUT_MARKER: u32 = 0b10;

const WAVEFORM_FLAGS: [&str; PATH_COUNT] = [
    "AWG_WAVE_PLAYBACK_INDEX_INVALID_PATH_0",
    "AWG_WAVE_PLAYBACK_INDEX_INVALID_PATH_1",
];
const ACQUISITION_FLAG: &str = "ACQ_INDEX_INVALID";
const BIN_FLAG: &str = "ACQ_BIN_INDEX_INVALID";
const BINNING_DONE_FLAG: &str = "ACQ_BINNING_DONE";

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
    let envelopes = RefCell::new(EnvelopeCache::new());
    link.start_run(&Played {
        modules,
        timelines: get_timelines(&cores),
        envelopes: &envelopes,
    });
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
    let timeline = played.timelines[&(module.get_id(), sequencer.index)];
    for (index, acquisition) in timeline.acquisitions.iter().enumerate() {
        let measured = measurements.remove(&(module.get_id(), sequencer.index, index));
        let measurement = match measured {
            Some(measurement) => measurement,
            None => measure(played, module, sequencer, link, acquisition),
        };
        match measurement {
            Ok(measured) => add_integration(&mut sums, sequencer, acquisition, measured),
            Err(flag) => add_flag(flags, flag),
        }
    }
    add_trigger_counts(played, module, sequencer, link, &mut sums, flags);
    if !sums.is_empty() {
        result.info_flags.push(BINNING_DONE_FLAG);
    }
    for (index, bins) in sums {
        let raw_bins = bins.into_iter().map(get_raw_bin).collect();
        result.bins.insert(index, raw_bins);
    }
}

/// Adds what an acquisition measured to its bin.
fn add_integration(
    sums: &mut BinSums,
    sequencer: &SequencerSetup,
    acquisition: &Acquisition,
    (value, is_above): (Complex64, bool),
) {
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

    fn get_offset(&self, output: Port) -> f64 {
        let module = self.get_module(output);
        let offset = module.and_then(|module| module.output_offsets.get(output.index as usize));
        offset.copied().unwrap_or_default()
    }
}

/// How an output of a module carries a sequencer: once for an RF output, which carries both
/// paths, and again if its mixer correction lets the other sideband through. A baseband output
/// carries it once for each path that plays on it.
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
    let carrier = Carrier {
        lo_frequency: module.output_frequencies[index],
        scale: get_factor(-module.output_attenuations[index]),
        turn: Complex64::ONE,
        is_mirrored: false,
        marker_mask: Some(marker_mask),
    };
    let Some(correction) = sequencer.correction else {
        return vec![carrier];
    };
    // The mixer adds the paths as path 0 + i * path 1, where path 0 is half a signal and half its
    // conjugate, and path 1 half their difference. Equal paths leave nothing of the conjugate.
    let sent = Carrier {
        turn: (1.0 + correction) / 2.0,
        ..carrier
    };
    let mirrored = Carrier {
        turn: (1.0 - correction.conj()) / 2.0,
        is_mirrored: true,
        ..carrier
    };
    vec![sent, mirrored]
}

/// [`get_carriers`] for a baseband output: one for each path that plays on it.
fn get_baseband_carriers(sequencer: &SequencerSetup, output: u32) -> Vec<Carrier> {
    let correction = sequencer.correction.unwrap_or(Complex64::ONE);
    let turns = [Complex64::ONE, -Complex64::i() * correction];
    (0..PATH_COUNT)
        .filter(|path| sequencer.outputs[*path].contains(&output))
        .map(|path| Carrier {
            lo_frequency: 0.0,
            scale: 1.0,
            turn: turns[path],
            is_mirrored: false,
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
    use std::f64::consts::TAU;

    use super::core::run_program;
    use super::measure::WEIGHT_FLAGS;
    use super::output::QUARTER_HERTZ_PER_HERTZ;
    use super::scope::{SCOPE_DONE_FLAGS, SCOPE_LENGTH, SCOPE_OUT_OF_RANGE_FLAGS};
    use super::setup::ScopeSetup;
    use super::*;
    use crate::emulator::qblox::link::{Cable, Cables, Silence};
    use crate::emulator::qblox::q1asm::{MAX_INSTRUCTION_COUNT, assemble};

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
            output_offsets: [0.0; 4],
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
        fn start_run(&mut self, _: &dyn Outputs) {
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
    fn a_mixer_correction_scales_and_turns_path_1() {
        // Path 0 plays 0.5 and path 1 -0.25. A quarter of a turn gives path 1 what path 0 plays.
        let quarter_turn = Complex64::i();
        for (correction, path1) in [(0.5.into(), -0.125), (quarter_turn, 0.5)] {
            for module_type in [ModuleType::Qrm, ModuleType::QrmRf] {
                let mut sequencer = get_sequencer(PULSE);
                sequencer.correction = Some(correction);

                let results = run(&[get_module(module_type, sequencer)], &mut get_loop());

                let expected = Complex64::new(0.5, path1) * LENGTH as f64;
                assert_close(get_bin(&results), expected);
            }
        }
    }

    #[test]
    fn a_mixer_correction_lets_the_other_sideband_through() {
        let mut sequencer = get_sequencer(PULSE);
        sequencer.nco_frequency = NCO_FREQUENCY;
        sequencer.is_modulated = true;
        sequencer.correction = Some(0.5.into());
        let module = get_module(ModuleType::QrmRf, sequencer);

        let carriers = get_carriers(&module, &module.sequencers[0], 0);
        let timeline = run_program(&module.sequencers[0].program, NCO_FREQUENCY).0;
        let output = SequencerOutput {
            setup: &module.sequencers[0],
            timeline: &timeline,
        };
        let sent = output.get_tones(0, 20, &carriers[0]);
        let mirrored = output.get_tones(0, 20, &carriers[1]);

        let offset = NCO_FREQUENCY as f64 / QUARTER_HERTZ_PER_HERTZ;
        assert_eq!(sent[0].frequency, LO_FREQUENCY + offset);
        assert_eq!(mirrored[0].frequency, LO_FREQUENCY - offset);
        assert_eq!(sent[0].envelope[0], Complex64::new(0.5, -0.25) * 0.75);
        assert_eq!(mirrored[0].envelope[0], Complex64::new(0.5, 0.25) * 0.25);
    }

    #[test]
    fn a_baseband_output_holds_its_offset() {
        let source = "wait 20\nacquire 0,0,180\nstop\n";
        let mut module = get_module(ModuleType::Qrm, get_sequencer(source));
        module.output_offsets[1] = 0.25;

        let results = run(&[module], &mut get_loop());

        assert_close(get_bin(&results), Complex64::i() * 0.25 * LENGTH as f64);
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
