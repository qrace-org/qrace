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

//! What joins the outputs of a cluster to its inputs.
//!
//! A sequencer that acquires asks what arrives at its input. The answer is a [`Link`]'s: given
//! what every output played in the run, the tones that reach an input. [`Silence`] and
//! [`Cables`] are the two here; a chip behind the cluster is another.

use std::f64::consts::TAU;

use num_complex::Complex64;

const NANOSECONDS_PER_SECOND: f64 = 1e9;
const WHOLE_TURN_STEPS: i128 = 1_000_000_000;

/// An output or an input on the front of a module.
///
/// On an RF module `index` is that of the RF connector, which carries both paths of a
/// sequencer. On a baseband module it is that of the channel, which carries one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Port {
    /// Which of the clusters that share a [`Link`] it is on, from 0, in the order they were
    /// started in: 0 for a cluster of its own.
    pub cluster: usize,
    pub slot: u32,
    pub index: u32,
}

/// A stretch of a signal on one carrier.
///
/// The signal at a time `t`, in ns from the start of the run, is the real part of
/// `envelope[t - start] * exp(2πi * (phase + frequency * (t - start) * 1e-9))`. A full-scale
/// sample of a sequencer is an envelope of 1.
#[derive(Debug, Clone, PartialEq)]
pub struct Tone {
    /// When it starts, in ns from the start of the run.
    pub start: i64,
    /// A sample each nanosecond.
    pub envelope: Vec<Complex64>,
    /// Of the carrier, in Hz: 0 on a baseband output that is not modulated.
    pub frequency: f64,
    /// Of the carrier at `start`, in turns.
    pub phase: f64,
    /// The part of `phase` that a program set on its NCO, in turns; the rest is what the
    /// carrier accumulated. A chip may take a set phase with the other sign.
    pub set_phase: f64,
}

/// What every output of a cluster played in a run.
pub trait Outputs {
    /// The tones an output sent from `start` until `stop`, in ns from the start of the run,
    /// with the amplitudes they leave the module with. The offset of the output is not one.
    fn get_tones(&self, output: Port, start: i64, stop: i64) -> Vec<Tone>;

    /// The constant an output holds through the whole run, as a fraction of full scale.
    fn get_offset(&self, _output: Port) -> f64 {
        0.0
    }

    /// Whether a sequencer plays anything to an output from `start` until `stop`: a waveform,
    /// even one of zeros, or an offset of its own. It is cheaper than asking for the tones.
    fn is_played(&self, output: Port, start: i64, stop: i64) -> bool {
        !self.get_tones(output, start, stop).is_empty()
    }
}

/// What stands between the outputs of a cluster and its inputs.
// `Send`: a link is handed to the threads that serve the clients.
pub trait Link: Send {
    /// Called as a run starts, before anything reaches an input. The outputs have not played
    /// yet, and hold their offsets.
    fn start_run(&mut self, _outputs: &dyn Outputs) {}

    /// What the link could not do in the run that was played, each said once. The cluster puts
    /// them in its error queue.
    fn take_errors(&mut self) -> Vec<String> {
        Vec::new()
    }

    /// The tones that reach an input from `start` until `stop`, in ns from the start of the
    /// run, with the amplitudes they arrive with.
    fn get_arriving(
        &mut self,
        outputs: &dyn Outputs,
        input: Port,
        start: i64,
        stop: i64,
    ) -> Vec<Tone>;

    /// The white noise at an input on top of what arrives: of each sample, the standard
    /// deviation of its real part and of its imaginary part, which are independent of each other
    /// and of every other sample. None at an input by default.
    fn get_noise(&self, _input: Port) -> f64 {
        0.0
    }

    /// Two independent values of the standard normal distribution, as the real and imaginary
    /// parts, from the link's own random numbers: what the noise at its inputs is drawn from.
    fn draw_normal(&mut self) -> Complex64 {
        Complex64::ZERO
    }
}

/// Nothing is connected: every input hears silence.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Silence;

/// A cable from an output to an input.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cable {
    pub output: Port,
    pub input: Port,
    /// The factor on the amplitude: 1 gives the input what the output sent.
    pub gain: f64,
    /// The time from the output to the input, in ns.
    pub delay: i64,
}

/// Cables, each from an output to an input. An input with several hears their sum.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cables(pub Vec<Cable>);

impl Tone {
    /// When it stops, in ns from the start of the run.
    pub fn get_stop(&self) -> i64 {
        self.start + self.envelope.len() as i64
    }

    /// The carrier at a time in ns from the start of the run, lowered by a frequency in Hz: a
    /// number of length 1. With a frequency of 0 it is the carrier itself.
    pub fn get_carrier(&self, time: i64, lowered_by: f64) -> Complex64 {
        let elapsed = (time - self.start) as f64 / NANOSECONDS_PER_SECOND;
        let turns = self.phase - get_turns(lowered_by, self.start)
            + (self.frequency - lowered_by) * elapsed;
        Complex64::cis(TAU * turns)
    }
}

impl Link for Silence {
    fn get_arriving(&mut self, _: &dyn Outputs, _: Port, _: i64, _: i64) -> Vec<Tone> {
        Vec::new()
    }
}

impl Link for Cables {
    fn get_arriving(
        &mut self,
        outputs: &dyn Outputs,
        input: Port,
        start: i64,
        stop: i64,
    ) -> Vec<Tone> {
        let mut arriving = Vec::new();
        for cable in &self.0 {
            if cable.input != input {
                continue;
            }
            // What arrives now was sent the delay of the cable earlier.
            let sent = outputs.get_tones(cable.output, start - cable.delay, stop - cable.delay);
            for tone in sent {
                arriving.push(carry_tone(tone, cable));
            }
            let offset = outputs.get_offset(cable.output);
            if offset != 0.0 {
                arriving.push(get_constant(offset * cable.gain, start, stop));
            }
        }
        arriving
    }
}

/// The turns a carrier of a frequency in Hz has made by a time in ns, within one turn.
///
/// The whole hertz are counted exactly: over a long run the rounding of a product of floats
/// grows to more than the phases of two shots may differ by.
pub fn get_turns(frequency: f64, time: i64) -> f64 {
    let whole = frequency.trunc();
    // Whole hertz times nanoseconds is a whole number of billionths of a turn.
    let billionths = (whole as i128 * i128::from(time)).rem_euclid(WHOLE_TURN_STEPS);
    let rest = (frequency - whole) * time as f64 / NANOSECONDS_PER_SECOND;
    (billionths as f64 / WHOLE_TURN_STEPS as f64 + rest).rem_euclid(1.0)
}

/// A constant from `start` until `stop`, as a tone.
fn get_constant(value: f64, start: i64, stop: i64) -> Tone {
    Tone {
        start,
        envelope: vec![value.into(); (stop - start).max(0) as usize],
        frequency: 0.0,
        phase: 0.0,
        set_phase: 0.0,
    }
}

/// A tone as it comes out of a cable: later, and scaled.
fn carry_tone(tone: Tone, cable: &Cable) -> Tone {
    let envelope = tone
        .envelope
        .iter()
        .map(|sample| sample * cable.gain)
        .collect();
    Tone {
        start: tone.start + cable.delay,
        envelope,
        ..tone
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct OneTone(Tone);

    impl Outputs for OneTone {
        fn get_tones(&self, output: Port, start: i64, stop: i64) -> Vec<Tone> {
            let is_sent = output.index == 0 && self.0.start < stop && start < self.0.get_stop();
            if is_sent {
                vec![self.0.clone()]
            } else {
                Vec::new()
            }
        }
    }

    fn get_port(index: u32) -> Port {
        Port {
            cluster: 0,
            slot: 4,
            index,
        }
    }

    fn get_tone() -> Tone {
        Tone {
            start: 100,
            envelope: vec![Complex64::new(0.5, 0.0); 20],
            frequency: 5e9,
            phase: 0.25,
            set_phase: 0.0,
        }
    }

    #[test]
    fn a_cable_delays_and_scales_what_its_output_sent() {
        let cable = Cable {
            output: get_port(0),
            input: get_port(1),
            gain: 0.5,
            delay: 30,
        };
        let mut cables = Cables(vec![cable]);
        let outputs = OneTone(get_tone());

        let arriving = cables.get_arriving(&outputs, get_port(1), 130, 150);

        assert_eq!(arriving.len(), 1);
        assert_eq!(arriving[0].start, 130);
        assert_eq!(arriving[0].envelope[0], Complex64::new(0.25, 0.0));
        assert_eq!(arriving[0].phase, 0.25);
        assert!(
            cables
                .get_arriving(&outputs, get_port(1), 0, 130)
                .is_empty()
        );
        assert!(
            cables
                .get_arriving(&outputs, get_port(0), 130, 150)
                .is_empty()
        );
        assert!(
            Silence
                .get_arriving(&outputs, get_port(1), 130, 150)
                .is_empty()
        );
    }

    #[test]
    fn turns_are_exact_over_a_long_run() {
        // 7.123456789 GHz over 10 s is a whole number of turns.
        assert_eq!(get_turns(7_123_456_789.0, 10_000_000_000), 0.0);
        assert_eq!(get_turns(250e6, 1), 0.25);
        assert_eq!(get_turns(0.5, 1_000_000_000), 0.5);
        assert_eq!(get_turns(-250e6, 1), 0.75);
    }

    #[test]
    fn a_carrier_lowered_by_its_own_frequency_keeps_its_phase() {
        let tone = get_tone();

        let lowered = tone.get_carrier(117, 5e9);
        let expected = Complex64::cis(TAU * (0.25 - get_turns(5e9, 100)));

        assert!((lowered - expected).norm() < 1e-9);
        assert!((tone.get_carrier(100, 0.0) - Complex64::i()).norm() < 1e-9);
    }
}
