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
pub(crate) mod output;
pub(crate) mod setup;
pub(crate) mod timeline;

use std::collections::BTreeMap;
use std::f64::consts::TAU;

use num_complex::Complex64;

use self::core::{RunError, run_program};
use self::output::{Carrier, SequencerOutput, get_phase_turns};
use self::setup::{ModuleSetup, SequencerSetup};
use self::timeline::{Acquisition, Timeline};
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
struct Played<'a> {
    modules: &'a [ModuleSetup],
    /// By the slot of the module and the index of the sequencer.
    timelines: BTreeMap<(u32, usize), Timeline>,
}

/// Runs the sequencers of every module together, and gives what each module did, by its slot.
pub(crate) fn run(modules: &[ModuleSetup], link: &mut dyn Link) -> BTreeMap<u32, ModuleResult> {
    let mut results: BTreeMap<u32, ModuleResult> = BTreeMap::new();
    let mut timelines = BTreeMap::new();
    for module in modules {
        for sequencer in &module.sequencers {
            let (timeline, error) = run_program(&sequencer.program, sequencer.nco_frequency);
            let mut result = SequencerResult::default();
            if let Some(RunError { flag, message }) = error {
                result.error_flags.push(flag);
                result.log = message;
            }
            flag_missing_waveforms(sequencer, &timeline, &mut result);
            timelines.insert((module.slot, sequencer.index), timeline);
            let sequencers = &mut results.entry(module.slot).or_default().sequencers;
            sequencers.insert(sequencer.index, result);
        }
    }
    let played = Played { modules, timelines };
    for module in modules.iter().filter(|module| is_acquiring(module)) {
        let result = results.entry(module.slot).or_default();
        for sequencer in &module.sequencers {
            let acquired = result.sequencers.entry(sequencer.index).or_default();
            acquire(&played, module, sequencer, link, acquired);
        }
        result.scope = record_scope(&played, module, link);
        let triggering = result.sequencers.get_mut(&module.scope.sequencer);
        if let (Some(scope), Some(triggering)) = (&result.scope, triggering) {
            for path in 0..PATH_COUNT {
                triggering.info_flags.push(SCOPE_DONE_FLAGS[path]);
                if scope.is_out_of_range[path] {
                    triggering.info_flags.push(SCOPE_OUT_OF_RANGE_FLAGS[path]);
                }
            }
        }
    }
    results
}

impl Played<'_> {
    fn get_output<'a>(&'a self, slot: u32, sequencer: &'a SequencerSetup) -> SequencerOutput<'a> {
        SequencerOutput {
            setup: sequencer,
            timeline: &self.timelines[&(slot, sequencer.index)],
        }
    }
}

impl Outputs for Played<'_> {
    fn get_tones(&self, output: Port, start: i64, stop: i64) -> Vec<Tone> {
        let Some(module) = self
            .modules
            .iter()
            .find(|module| module.slot == output.slot)
        else {
            return Vec::new();
        };
        let mut tones = Vec::new();
        for sequencer in &module.sequencers {
            for carrier in get_carriers(module, sequencer, output.index) {
                let played = self.get_output(module.slot, sequencer);
                tones.extend(played.get_tones(start, stop, &carrier));
            }
        }
        tones
    }
}

/// How an output of a module carries a sequencer: once for an RF output, which carries both
/// paths, and once for each path that plays on a baseband one.
fn get_carriers(module: &ModuleSetup, sequencer: &SequencerSetup, output: u32) -> Vec<Carrier> {
    if module.is_rf() {
        let is_played = sequencer
            .outputs
            .iter()
            .flatten()
            .any(|channel| channel / PATH_COUNT as u32 == output);
        let Some(index) = Some(output as usize).filter(|index| is_played && *index < PATH_COUNT)
        else {
            return Vec::new();
        };
        let marker_mask = match module.module_type {
            ModuleType::QrmRf => READOUT_OUTPUT_MARKER,
            _ => 1 << output,
        };
        return vec![Carrier {
            lo_frequency: module.output_frequencies[index],
            scale: get_factor(-module.output_attenuations[index]),
            turn: Complex64::ONE,
            marker_mask: Some(marker_mask),
        }];
    }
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

/// Integrates each acquisition of a sequencer into its bins.
fn acquire(
    played: &Played<'_>,
    module: &ModuleSetup,
    sequencer: &SequencerSetup,
    link: &mut dyn Link,
    result: &mut SequencerResult,
) {
    let output = played.get_output(module.slot, sequencer);
    let mut sums: BTreeMap<u32, Vec<(Complex64, u32, u32)>> = BTreeMap::new();
    for acquisition in &output.timeline.acquisitions {
        let weights = match get_weights(sequencer, acquisition) {
            Ok(weights) => weights,
            Err(path) => {
                add_flag(&mut result.error_flags, WEIGHT_FLAGS[path]);
                continue;
            }
        };
        let Some(bin_count) = sequencer.bin_counts.get(&acquisition.acquisition) else {
            add_flag(&mut result.error_flags, ACQUISITION_FLAG);
            continue;
        };
        if acquisition.bin as usize >= *bin_count {
            add_flag(&mut result.error_flags, BIN_FLAG);
            continue;
        }
        let length = weights[0].len().max(weights[1].len()) as i64;
        let stop = acquisition.time + length;
        let received = receive(played, module, sequencer, link, acquisition.time, stop);
        let value = integrate(&output, &received, acquisition.time, &weights);
        let rotated = sequencer.rotation[0] * value.re + sequencer.rotation[1] * value.im;
        let bins = sums
            .entry(acquisition.acquisition)
            .or_insert_with(|| vec![(Complex64::ZERO, 0, 0); *bin_count]);
        let bin = &mut bins[acquisition.bin as usize];
        bin.0 += value;
        bin.1 += u32::from(rotated > sequencer.threshold);
        bin.2 += 1;
    }
    if !sums.is_empty() {
        result.info_flags.push(BINNING_DONE_FLAG);
    }
    result.bins = sums
        .into_iter()
        .map(|(index, bins)| (index, bins.into_iter().map(get_raw_bin).collect()))
        .collect();
}

fn get_raw_bin((value, threshold, count): (Complex64, u32, u32)) -> RawBin {
    RawBin {
        is_valid: count > 0,
        path0: (value.re * BIN_SCALE).round() as i64,
        path1: (value.im * BIN_SCALE).round() as i64,
        threshold,
        avg_cnt: count,
    }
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

/// What reaches the inputs of a sequencer over a stretch, a sample each nanosecond: path 0
/// plus i times path 1, before demodulation.
fn receive(
    played: &Played<'_>,
    module: &ModuleSetup,
    sequencer: &SequencerSetup,
    link: &mut dyn Link,
    start: i64,
    stop: i64,
) -> Vec<Complex64> {
    let mut received = vec![Complex64::ZERO; (stop - start).max(0) as usize];
    if module.is_rf() {
        let is_acquired = sequencer.inputs.iter().any(|channels| !channels.is_empty());
        if !is_acquired {
            return received;
        }
        let input = Port {
            slot: module.slot,
            index: 0,
        };
        let scale = get_factor(-module.input_attenuation);
        for tone in link.get_arriving(played, input, start, stop) {
            for time in tone.start.max(start)..tone.get_stop().min(stop) {
                let sample = tone.envelope[(time - tone.start) as usize]
                    * tone.get_carrier(time, module.input_frequency);
                received[(time - start) as usize] += sample * scale;
            }
        }
        return received;
    }
    let paths = [Complex64::ONE, Complex64::i()];
    for path in 0..PATH_COUNT {
        for channel in &sequencer.inputs[path] {
            let input = Port {
                slot: module.slot,
                index: *channel,
            };
            let gain = module.input_gains.get(*channel as usize).copied();
            let scale = get_factor(gain.unwrap_or_default());
            for tone in link.get_arriving(played, input, start, stop) {
                for time in tone.start.max(start)..tone.get_stop().min(stop) {
                    let sample =
                        tone.envelope[(time - tone.start) as usize] * tone.get_carrier(time, 0.0);
                    received[(time - start) as usize] += paths[path] * sample.re * scale;
                }
            }
        }
    }
    received
}

/// The weighted sum of what was received, demodulated by the NCO if the sequencer does so: of
/// its real part with the weights of path 0, and of its imaginary part with those of path 1.
fn integrate(
    output: &SequencerOutput<'_>,
    received: &[Complex64],
    start: i64,
    weights: &[Vec<f64>; PATH_COUNT],
) -> Complex64 {
    let setup = output.setup;
    let mut sum = Complex64::ZERO;
    for (index, sample) in received.iter().enumerate() {
        let mut sample = *sample;
        if setup.is_demodulated && sample != Complex64::ZERO {
            let time = start + index as i64 - setup.demodulation_delay;
            let phase = get_phase_turns(output.get_nco_phase(time));
            sample *= Complex64::cis(-TAU * phase);
        }
        let weight = |path: usize| weights[path].get(index).copied().unwrap_or_default();
        sum += Complex64::new(weight(0) * sample.re, weight(1) * sample.im);
    }
    sum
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
    let acquisitions = &played.timelines[&(module.slot, sequencer.index)].acquisitions;
    let last = acquisitions.last()?;
    let is_averaged = module.scope.is_averaged;
    let traced: &[Acquisition] = if is_averaged.contains(&true) {
        acquisitions
    } else {
        std::slice::from_ref(last)
    };
    let mut sums = [
        vec![0.0; SCOPE_LENGTH as usize],
        vec![0.0; SCOPE_LENGTH as usize],
    ];
    for acquisition in traced {
        let is_last = acquisition == last;
        let stop = acquisition.time + SCOPE_LENGTH;
        let received = receive(played, module, sequencer, link, acquisition.time, stop);
        for (index, sample) in received.iter().enumerate() {
            for (path, part) in [sample.re, sample.im].into_iter().enumerate() {
                if is_averaged[path] {
                    sums[path][index] += part;
                } else if is_last {
                    sums[path][index] = part;
                }
            }
        }
    }
    let mut trace = ScopeTrace::default();
    for path in 0..PATH_COUNT {
        let count = if is_averaged[path] {
            traced.len() as u32
        } else {
            0
        };
        let limit = MAX_SAMPLE_VALUE * f64::from(count.max(1));
        trace.trace_counts[path] = count;
        trace.samples[path] = sums[path]
            .iter()
            .map(|sum| {
                let sample = (sum * MAX_SAMPLE_VALUE).round();
                trace.is_out_of_range[path] |= sample >= limit || sample < -limit;
                sample.clamp(-limit, limit - 1.0) as i32
            })
            .collect();
    }
    Some(trace)
}

fn is_acquiring(module: &ModuleSetup) -> bool {
    matches!(module.module_type, ModuleType::Qrm | ModuleType::QrmRf)
}

/// The factor on an amplitude of a gain in dB.
fn get_factor(decibels: f64) -> f64 {
    10.0_f64.powf(decibels / DECIBELS_PER_DECADE)
}

fn add_flag(flags: &mut Vec<&'static str>, flag: &'static str) {
    if !flags.contains(&flag) {
        flags.push(flag);
    }
}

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
        let port = Port { slot: SLOT, index };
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
