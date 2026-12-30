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

//! What an acquisition measures: what reaches the inputs of its sequencer while it lasts,
//! demodulated and summed with its weights.

use std::f64::consts::TAU;
use std::iter::Peekable;

use num_complex::Complex64;

use super::output::{QUARTER_HERTZ_PER_HERTZ, Segment, SequencerOutput, get_phase_turns};
use super::setup::{ModuleSetup, SequencerSetup};
use super::timeline::Acquisition;
use super::{ACQUISITION_FLAG, BIN_FLAG, Measurement, PATH_COUNT, Played, get_factor};
use crate::emulator::qblox::link::{Link, Port, Tone};

/// How many samples a carrier is turned by a step before its phase is worked out again.
const RESYNC_SAMPLES: i64 = 1024;
const NANOSECONDS_PER_SECOND: f64 = 1e9;
pub(super) const WEIGHT_FLAGS: [&str; PATH_COUNT] = [
    "ACQ_WEIGHT_PLAYBACK_INDEX_INVALID_PATH_0",
    "ACQ_WEIGHT_PLAYBACK_INDEX_INVALID_PATH_1",
];

/// Integrates what reaches the inputs over an acquisition, and thresholds it.
pub(super) fn measure(
    played: &Played<'_>,
    module: &ModuleSetup,
    sequencer: &SequencerSetup,
    link: &mut dyn Link,
    acquisition: &Acquisition,
) -> Measurement {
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
pub(super) fn get_end_time(sequencer: &SequencerSetup, acquisition: &Acquisition) -> Option<i64> {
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
pub(super) fn receive_into(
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
/// The `'a` says it borrows the output whose NCO it is, and the stretches of its frequency:
/// owning the stretches costs more instructions in the `shots` bench.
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

/// What a carrier of a frequency in Hz turns by in a nanosecond.
fn get_rotation(frequency: f64) -> Complex64 {
    Complex64::cis(TAU * frequency / NANOSECONDS_PER_SECOND)
}
