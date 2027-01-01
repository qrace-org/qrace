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
// Modified from tergite_twin/sequencer/output.py of tergite-twin,
// (C) Copyright Chalmers Next Labs AB 2026, licensed under the Apache License, Version 2.0.

//! What a sequencer outputs, sample by sample, from its timeline and its settings.
//!
//! The sample of a path is the gain set on the sequencer, times the sum of the gain of the
//! program times the waveform that plays and the offset of the program, plus the offset set on
//! the sequencer. A modulated sequencer turns path 0 plus i times path 1 by its NCO.

use std::collections::HashMap;

use num_complex::Complex64;

use super::setup::SequencerSetup;
use super::timeline::{PHASE_UNITS_PER_TURN, Timeline, Update};
use crate::emulator::qblox::link::{Tone, get_turns};

pub(crate) const QUARTER_HERTZ_PER_HERTZ: f64 = 4.0;
/// The gains and offsets of a program before it sets any, of path 0 then 1.
const INITIAL_GAINS: [f64; 2] = [1.0, 1.0];
const INITIAL_OFFSETS: [f64; 2] = [0.0, 0.0];
/// How many envelopes a run keeps before it forgets them all.
const MAX_CACHED_ENVELOPES: usize = 4096;

/// A stretch of an output in which no parameter changes, in ns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Segment {
    pub(crate) start: i64,
    pub(crate) stop: i64,
    /// Of the NCO, in quarter hertz.
    pub(crate) frequency: i64,
    /// Of the NCO at `start`, in phase units: what it accumulated, and what was set on it.
    pub(crate) accumulated_phase: i64,
    pub(crate) set_phase: i64,
    pub(crate) markers: u32,
}

/// How an output of a module carries a path of a sequencer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Carrier {
    /// Of the local oscillator, in Hz: 0 on a baseband output.
    pub(crate) lo_frequency: f64,
    /// The factor on the amplitude from the sequencer to the connector.
    pub(crate) scale: f64,
    /// What the envelope is turned by: 1, or -i on a baseband output that carries path 1.
    pub(crate) turn: Complex64,
    /// Whether it carries the sideband on the other side of the oscillator, which an uncorrected
    /// mixer would cancel.
    pub(crate) is_mirrored: bool,
    /// The markers of which one must be set for the output to play; none on an output that
    /// always plays.
    pub(crate) marker_mask: Option<u32>,
}

/// The envelopes of segments of a run, by what decides them: none if all their samples are zero.
pub(crate) type EnvelopeCache = HashMap<Vec<u64>, Option<Vec<Complex64>>>;

/// The output of a sequencer over its run.
///
/// The `'a` says it borrows the run's timeline and settings, and is a view of them.
pub(crate) struct SequencerOutput<'a> {
    pub(crate) setup: &'a SequencerSetup,
    pub(crate) timeline: &'a Timeline,
}

impl SequencerOutput<'_> {
    /// Splits a stretch at the times its parameters change.
    pub(crate) fn get_segments(&self, start: i64, stop: i64) -> Vec<Segment> {
        let updates = &self.timeline.updates;
        let first = updates.partition_point(|update| update.time <= start);
        let last = updates.partition_point(|update| update.time < stop);
        let mut bounds = vec![start];
        for update in &updates[first..last.max(first)] {
            bounds.push(update.time);
        }
        bounds.push(stop);
        let mut segments = Vec::new();
        for pair in bounds.windows(2) {
            // Two updates at one time leave nothing between them.
            if pair[0] < pair[1] {
                segments.push(self.get_segment(pair[0], pair[1]));
            }
        }
        segments
    }

    /// The phase of the NCO at a time, in phase units within a turn: what it accumulated plus
    /// what was set on it.
    pub(crate) fn get_nco_phase(&self, time: i64) -> i64 {
        let segment = self.get_segment(time, time + 1);
        (segment.accumulated_phase + segment.set_phase).rem_euclid(PHASE_UNITS_PER_TURN)
    }

    /// Path 0 plus i times path 1, before the NCO, a sample each nanosecond of a stretch.
    /// Nothing is played before the run starts or after it stops.
    pub(crate) fn get_baseband(&self, start: i64, stop: i64) -> Vec<Complex64> {
        let (updates, plays) = (&self.timeline.updates, &self.timeline.plays);
        let mut samples = vec![Complex64::ZERO; (stop - start).max(0) as usize];
        let first = start.max(0);
        // How many updates and plays have taken effect: the latest is the one before.
        let mut update_count = updates.partition_point(|update| update.time <= first);
        let mut play_count = plays.partition_point(|play| play.time <= first);
        let mut waves = self.get_waves(play_count);
        for time in first..stop.min(self.timeline.duration) {
            while updates
                .get(update_count)
                .is_some_and(|update| update.time <= time)
            {
                update_count += 1;
            }
            let previous_count = play_count;
            while plays.get(play_count).is_some_and(|play| play.time <= time) {
                play_count += 1;
            }
            if play_count != previous_count {
                waves = self.get_waves(play_count);
            }
            let elapsed = match play_count.checked_sub(1) {
                Some(index) => (time - plays[index].time) as usize,
                None => 0,
            };
            samples[(time - start) as usize] = self.get_sample(update_count, waves, elapsed);
        }
        samples
    }

    /// Path 0 plus i times path 1, `elapsed` ns into the waveforms, with the gains and offsets
    /// of the latest of `update_count` updates.
    fn get_sample(&self, update_count: usize, waves: [&[f64]; 2], elapsed: usize) -> Complex64 {
        let (gains, offsets) = match update_count.checked_sub(1) {
            Some(index) => {
                let update = &self.timeline.updates[index];
                (update.gains, update.offsets)
            }
            None => (INITIAL_GAINS, INITIAL_OFFSETS),
        };
        let get_path = |path: usize| {
            // A waveform that has ended plays zeros.
            let wave = waves[path].get(elapsed).copied().unwrap_or_default();
            self.setup.gains[path] * (gains[path] * wave + offsets[path]) + self.setup.offsets[path]
        };
        Complex64::new(get_path(0), get_path(1))
    }

    /// The tones as [`SequencerOutput::get_cached_tones`] gives them, worked out without a
    /// cache.
    #[cfg(test)]
    pub(crate) fn get_tones(&self, start: i64, stop: i64, carrier: &Carrier) -> Vec<Tone> {
        self.get_tones_with(start, stop, carrier, |segment| {
            self.get_envelope(segment, carrier)
        })
    }

    /// The tones an output sends of this sequencer over a stretch: one for each segment in
    /// which anything is played.
    ///
    /// Each envelope is taken from a cache of those worked out before, by what decides it: the
    /// repetitions of a program play the same waveforms at other times, and an envelope does
    /// not depend on when it plays.
    pub(crate) fn get_cached_tones(
        &self,
        (slot, index): (u32, usize),
        start: i64,
        stop: i64,
        carrier: &Carrier,
        cache: &mut EnvelopeCache,
    ) -> Vec<Tone> {
        self.get_tones_with(start, stop, carrier, |segment| {
            let mut key = vec![slot.into(), index as u64];
            self.add_envelope_key(&mut key, segment, carrier);
            if let Some(envelope) = cache.get(&key) {
                return envelope.clone();
            }
            let envelope = self.get_envelope(segment, carrier);
            if cache.len() >= MAX_CACHED_ENVELOPES {
                cache.clear();
            }
            cache.insert(key, envelope.clone());
            envelope
        })
    }

    /// The tones over a stretch, with the envelope of each segment as a function gives it.
    fn get_tones_with(
        &self,
        start: i64,
        stop: i64,
        carrier: &Carrier,
        // `FnMut`: the function may change what it holds on to, such as a cache.
        mut get_envelope: impl FnMut(&Segment) -> Option<Vec<Complex64>>,
    ) -> Vec<Tone> {
        let mut tones = Vec::new();
        for (active_start, active_stop) in self.get_active(start, stop) {
            for segment in self.get_segments(active_start, active_stop) {
                let markers = self.setup.marker_override.unwrap_or(segment.markers);
                if carrier.marker_mask.is_some_and(|mask| markers & mask == 0) {
                    continue;
                }
                let Some(envelope) = get_envelope(&segment) else {
                    continue;
                };
                tones.push(self.get_tone(&segment, carrier, envelope));
            }
        }
        tones
    }

    /// The tone of a segment on a carrier: the carrier of the oscillator and of the NCO.
    fn get_tone(&self, segment: &Segment, carrier: &Carrier, envelope: Vec<Complex64>) -> Tone {
        let (frequency, accumulated_turns, set_turns) = if self.setup.is_modulated {
            (
                segment.frequency as f64 / QUARTER_HERTZ_PER_HERTZ,
                get_phase_turns(segment.accumulated_phase),
                get_phase_turns(segment.set_phase),
            )
        } else {
            (0.0, 0.0, 0.0)
        };
        let side = if carrier.is_mirrored { -1.0 } else { 1.0 };
        let lo_phase = get_turns(carrier.lo_frequency, segment.start);
        Tone {
            start: segment.start,
            envelope,
            frequency: carrier.lo_frequency + side * frequency,
            phase: (lo_phase + side * (accumulated_turns + set_turns)).rem_euclid(1.0),
            set_phase: side * set_turns,
        }
    }

    /// The samples of a segment on a carrier, which are not all zero: `None` if they are.
    fn get_envelope(&self, segment: &Segment, carrier: &Carrier) -> Option<Vec<Complex64>> {
        let factor = carrier.turn * carrier.scale;
        let envelope: Vec<Complex64> = self
            .get_baseband(segment.start, segment.stop)
            .iter()
            .map(|sample| {
                if carrier.is_mirrored {
                    sample.conj()
                } else {
                    *sample
                }
            })
            .map(|sample| sample * factor)
            .collect();
        let is_silent = envelope.iter().all(|sample| *sample == Complex64::ZERO);
        if is_silent { None } else { Some(envelope) }
    }

    /// Adds to a key what decides the samples of a segment on a carrier, other than what is
    /// the same all through a run: the carrier, the length, the parameters and waveform from
    /// which it starts, and each change of them in it, from its start.
    fn add_envelope_key(&self, key: &mut Vec<u64>, segment: &Segment, carrier: &Carrier) {
        let (updates, plays) = (&self.timeline.updates, &self.timeline.plays);
        let first = segment.start.max(0);
        let last = segment.stop.min(self.timeline.duration);
        key.extend([
            carrier.turn.re.to_bits(),
            carrier.turn.im.to_bits(),
            carrier.scale.to_bits(),
            carrier.is_mirrored.into(),
            (segment.stop - segment.start) as u64,
            (first - segment.start) as u64,
            (last - segment.start) as u64,
        ]);
        let update_count = updates.partition_point(|update| update.time <= first);
        match update_count.checked_sub(1) {
            Some(index) => {
                let update = &updates[index];
                key.extend(get_parameter_bits(update.gains, update.offsets));
            }
            None => key.extend(get_parameter_bits(INITIAL_GAINS, INITIAL_OFFSETS)),
        }
        // The numbers 0 to 3 mark what follows, so that keys of different shapes differ.
        let play_count = plays.partition_point(|play| play.time <= first);
        match play_count.checked_sub(1) {
            Some(index) => {
                let play = plays[index];
                key.extend([
                    1,
                    (first - play.time) as u64,
                    play.waveforms[0].into(),
                    play.waveforms[1].into(),
                ]);
            }
            None => key.push(0),
        }
        for update in &updates[update_count..] {
            if update.time >= last {
                break;
            }
            key.push(2);
            key.push((update.time - first) as u64);
            key.extend(get_parameter_bits(update.gains, update.offsets));
        }
        for play in &plays[play_count..] {
            if play.time >= last {
                break;
            }
            key.extend([
                3,
                (play.time - first) as u64,
                play.waveforms[0].into(),
                play.waveforms[1].into(),
            ]);
        }
    }

    /// Whether it plays anything from `start` until `stop`.
    pub(crate) fn is_active(&self, start: i64, stop: i64) -> bool {
        !self.get_active(start, stop).is_empty()
    }

    /// The stretches of one in which the sequencer may play anything, in order: where an offset
    /// is set, all of it if the sequencer's own is, and where a waveform plays.
    fn get_active(&self, start: i64, stop: i64) -> Vec<(i64, i64)> {
        let (start, stop) = (start.max(0), stop.min(self.timeline.duration));
        if stop <= start {
            return Vec::new();
        }
        if self.setup.offsets.iter().any(|offset| *offset != 0.0) {
            return vec![(start, stop)];
        }
        let mut active: Vec<(i64, i64)> = Vec::new();
        self.add_offset_stretches(&mut active, start, stop);
        self.add_play_stretches(&mut active, start, stop);
        merge_stretches(active)
    }

    /// Adds where an offset of the program is set, within a stretch.
    fn add_offset_stretches(&self, active: &mut Vec<(i64, i64)>, start: i64, stop: i64) {
        let updates = &self.timeline.updates;
        // From the last update before the stretch, which still applies in it.
        let from = updates
            .partition_point(|update| update.time <= start)
            .saturating_sub(1);
        for (index, update) in updates.iter().enumerate().skip(from) {
            if update.time >= stop {
                break;
            }
            if update.offsets.iter().any(|offset| *offset != 0.0) {
                let next = updates.get(index + 1).map_or(i64::MAX, |next| next.time);
                active.push((update.time.max(start), next.min(stop)));
            }
        }
    }

    /// Adds where a waveform plays, within a stretch.
    fn add_play_stretches(&self, active: &mut Vec<(i64, i64)>, start: i64, stop: i64) {
        let plays = &self.timeline.plays;
        // From the last play before the stretch, which may still go on in it.
        let from = plays
            .partition_point(|play| play.time <= start)
            .saturating_sub(1);
        for (index, play) in plays.iter().enumerate().skip(from) {
            if play.time >= stop {
                break;
            }
            let [first, second] = self.get_waves(index + 1);
            let length = first.len().max(second.len());
            let next = plays.get(index + 1).map_or(i64::MAX, |next| next.time);
            let end = (play.time + length as i64).min(next).min(stop);
            active.push((play.time.max(start), end));
        }
    }

    /// The segment of a stretch in which no parameter changes, with what applies from its start.
    fn get_segment(&self, start: i64, stop: i64) -> Segment {
        let updates = &self.timeline.updates;
        let count = updates.partition_point(|update| update.time <= start);
        let update = match count.checked_sub(1) {
            Some(index) => updates[index],
            None => Update {
                time: 0,
                gains: INITIAL_GAINS,
                offsets: INITIAL_OFFSETS,
                nco_frequency: self.setup.nco_frequency,
                nco_phase: 0,
                nco_offset: 0,
                markers: 0,
            },
        };
        // In 128 bits: a frequency times the time of a long run overflows 64.
        let turned = i128::from(update.nco_frequency) * i128::from(start - update.time);
        let accumulated = i128::from(update.nco_phase) + turned;
        Segment {
            start,
            stop,
            frequency: update.nco_frequency,
            accumulated_phase: accumulated.rem_euclid(i128::from(PHASE_UNITS_PER_TURN)) as i64,
            set_phase: (update.nco_offset + self.setup.nco_offset).rem_euclid(PHASE_UNITS_PER_TURN),
            markers: update.markers,
        }
    }

    /// The samples of the waveforms of the latest play, path 0 then 1: none for a waveform
    /// that was not uploaded.
    fn get_waves(&self, play_count: usize) -> [&[f64]; 2] {
        let Some(index) = play_count.checked_sub(1) else {
            return [&[], &[]];
        };
        self.timeline.plays[index].waveforms.map(|waveform| {
            match self.setup.waveforms.get(&waveform) {
                Some(samples) => samples.as_slice(),
                None => &[],
            }
        })
    }
}

/// A phase in phase units, as turns.
pub(crate) fn get_phase_turns(units: i64) -> f64 {
    units as f64 / PHASE_UNITS_PER_TURN as f64
}

/// The gains and offsets of both paths, as the bits a key holds.
fn get_parameter_bits(gains: [f64; 2], offsets: [f64; 2]) -> [u64; 4] {
    [
        gains[0].to_bits(),
        gains[1].to_bits(),
        offsets[0].to_bits(),
        offsets[1].to_bits(),
    ]
}

/// Sorts the stretches that are not empty, and joins those that overlap or meet.
fn merge_stretches(mut stretches: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    stretches.retain(|(begin, end)| begin < end);
    stretches.sort_unstable();
    let mut merged: Vec<(i64, i64)> = Vec::new();
    for (begin, end) in stretches {
        match merged.last_mut() {
            Some((_, previous)) if *previous >= begin => *previous = (*previous).max(end),
            _ => merged.push((begin, end)),
        }
    }
    merged
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::emulator::qblox::q1asm::{MAX_INSTRUCTION_COUNT, assemble};
    use crate::emulator::qblox::run::core::run_program;

    fn get_setup(source: &str) -> SequencerSetup {
        SequencerSetup {
            program: assemble(source, MAX_INSTRUCTION_COUNT).unwrap(),
            waveforms: BTreeMap::from([(0, vec![0.5; 8]), (1, vec![-0.25; 4])]),
            gains: [1.0, 1.0],
            ..SequencerSetup::default()
        }
    }

    fn get_carrier() -> Carrier {
        Carrier {
            lo_frequency: 0.0,
            scale: 1.0,
            turn: Complex64::ONE,
            is_mirrored: false,
            marker_mask: None,
        }
    }

    #[test]
    fn a_waveform_plays_until_it_ends_or_another_starts() {
        let setup = get_setup("wait 4\nplay 0,1,12\nplay 1,0,4\nwait 8\nstop\n");
        let timeline = run_program(&setup.program, 0).0;
        let output = SequencerOutput {
            setup: &setup,
            timeline: &timeline,
        };

        let baseband = output.get_baseband(0, 28);

        let path0: Vec<f64> = baseband.iter().map(|sample| sample.re).collect();
        let path1: Vec<f64> = baseband.iter().map(|sample| sample.im).collect();
        assert_eq!(path0[..4], [0.0; 4]);
        assert_eq!(path0[4..12], [0.5; 8]);
        assert_eq!(path0[12..16], [0.0; 4]);
        assert_eq!(path0[16..20], [-0.25; 4]);
        assert_eq!(path0[20..], [0.0; 8]);
        assert_eq!(path1[4..8], [-0.25; 4]);
        assert_eq!(path1[8..16], [0.0; 8]);
        assert_eq!(path1[16..24], [0.5; 8]);
    }

    #[test]
    fn gains_and_offsets_of_the_program_and_of_the_sequencer_both_count() {
        let mut setup = get_setup("set_awg_gain 16384,0\nset_awg_offs 0,8192\nplay 0,0,8\nstop\n");
        setup.gains = [0.5, 1.0];
        setup.offsets = [0.125, 0.0];
        let timeline = run_program(&setup.program, 0).0;
        let output = SequencerOutput {
            setup: &setup,
            timeline: &timeline,
        };

        let baseband = output.get_baseband(-2, 10);

        assert_eq!(baseband[0], Complex64::ZERO);
        assert_eq!(baseband[2], Complex64::new(0.5 * 0.5 * 0.5 + 0.125, 0.25));
        assert_eq!(baseband[11], Complex64::ZERO);
    }

    #[test]
    fn an_offset_plays_from_where_it_is_set_until_it_is_cleared() {
        let setup = get_setup(
            "wait 100\nset_awg_offs 8192,0\nupd_param 20\nset_awg_offs 0,0\nupd_param 4\n\
             wait 1000\nplay 1,1,4\nwait 100\nstop\n",
        );
        let timeline = run_program(&setup.program, 0).0;
        let output = SequencerOutput {
            setup: &setup,
            timeline: &timeline,
        };

        let tones = output.get_tones(0, 1300, &get_carrier());

        let stretches: Vec<(i64, i64)> = tones
            .iter()
            .map(|tone| (tone.start, tone.get_stop()))
            .collect();
        assert_eq!(stretches, [(100, 120), (1124, 1128)]);
    }

    #[test]
    fn a_tone_is_a_segment_on_the_carrier_of_its_nco() {
        let mut setup = get_setup(
            "set_freq 400000000\nplay 0,0,4\nset_ph_delta 500000000\nupd_param 4\nwait 4\nstop\n",
        );
        setup.is_modulated = true;
        let timeline = run_program(&setup.program, 0).0;
        let output = SequencerOutput {
            setup: &setup,
            timeline: &timeline,
        };

        let tones = output.get_tones(0, 12, &get_carrier());

        assert_eq!(tones.len(), 2);
        assert_eq!((tones[0].start, tones[0].envelope.len()), (0, 4));
        assert_eq!((tones[0].frequency, tones[0].phase), (100e6, 0.0));
        // 100 MHz over 4 ns is 0.4 of a turn, and half a turn was set. The waveform ends at 8 ns.
        assert_eq!((tones[1].start, tones[1].envelope.len()), (4, 4));
        assert!((tones[1].phase - 0.9).abs() < 1e-12);
        assert_eq!(tones[1].set_phase, 0.5);
        assert_eq!(output.get_nco_phase(4), PHASE_UNITS_PER_TURN / 10 * 9);
    }

    #[test]
    fn an_output_whose_marker_is_not_set_plays_nothing() {
        let setup = get_setup("play 0,0,8\nset_mrk 2\nplay 0,0,8\nstop\n");
        let timeline = run_program(&setup.program, 0).0;
        let output = SequencerOutput {
            setup: &setup,
            timeline: &timeline,
        };
        let carrier = Carrier {
            marker_mask: Some(0b10),
            ..get_carrier()
        };

        let tones = output.get_tones(0, 16, &carrier);

        assert_eq!(tones.len(), 1);
        assert_eq!(tones[0].start, 8);
    }

    #[test]
    fn cached_tones_are_those_played_whenever_a_waveform_repeats() {
        let source = "play 0,1,8\nwait 100\nset_awg_gain 16384,8192\nupd_param 4\nplay 0,1,8\n\
                      wait 100\nplay 1,0,4\nplay 0,0,8\nwait 100\nstop\n";
        let mut setup = get_setup(source);
        setup.is_modulated = true;
        let timeline = run_program(&setup.program, 0).0;
        let output = SequencerOutput {
            setup: &setup,
            timeline: &timeline,
        };
        let carrier = get_carrier();
        let mut cache = EnvelopeCache::new();

        for _ in 0..2 {
            for (start, stop) in [(0, 400), (0, 60), (50, 130), (120, 400), (-30, 3)] {
                let cached = output.get_cached_tones((2, 0), start, stop, &carrier, &mut cache);
                assert_eq!(cached, output.get_tones(start, stop, &carrier));
            }
        }

        // The envelope of the first play repeats in the second, which the gain changes: apart.
        assert!(cache.len() >= 3);
        let first = output.get_tones(0, 20, &carrier);
        let second = output.get_tones(100, 140, &carrier);
        assert_ne!(first[0].envelope, second[0].envelope);
    }
}
