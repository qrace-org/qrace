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

//! Pulse shapes as samples, one per nanosecond, and the waveforms a sequencer stores.
//!
//! The formulas are those of qblox-scheduler's `waveforms` module.

use std::collections::BTreeMap;
use std::f64::consts::PI;

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_schedule::Complex64;

use crate::transport::Waveform;

pub(crate) const SAMPLING_RATE: f64 = 1e9;
/// A Gaussian with no width given is this many of its widths long.
const SIGMAS_IN_DURATION: f64 = 8.0;
/// A gain smaller than two steps of the instruction's 16 bits plays nothing.
const SMALLEST_PLAYED_GAIN: f64 = 2.0 / 65536.0;
/// Waveforms equal to this many decimals are stored once.
const UNIQUENESS_SCALE: f64 = 1e12;
/// The most samples a sequencer stores, over all its waveforms.
pub(crate) const MAX_SAMPLE_SIZE_WAVEFORMS: usize = 16384;

/// What a pulse looks like, with all it takes to sample it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Shape {
    Square {
        amplitude: Complex64,
    },
    /// A Gaussian, with its derivative on the other quadrature if `beta` is not zero.
    Drag {
        amplitude: f64,
        beta: f64,
        sigma: Option<f64>,
        phase: f64,
    },
    Ramp {
        amplitude: f64,
    },
    SoftSquare {
        amplitude: f64,
    },
    Numerical {
        samples: Vec<Complex64>,
        t_samples: Vec<f64>,
        amplitude: Complex64,
    },
}

/// A pulse as a sequencer plays it: a waveform per path, each with its largest sample at 1,
/// and the gains that scale them back.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NormalizedPulse {
    pub(crate) gain_i: f64,
    pub(crate) gain_q: f64,
    /// `None` if the path's gain is too small to play.
    pub(crate) waveform_i: Option<Vec<f64>>,
    pub(crate) waveform_q: Option<Vec<f64>>,
}

/// The waveforms or weights of one sequencer, each stored once.
#[derive(Default)]
pub(crate) struct WaveformStore {
    waveforms: Vec<(Vec<u64>, Vec<f64>)>,
}

impl WaveformStore {
    /// Stores a waveform unless an equal one is there, and returns its index.
    pub(crate) fn add(&mut self, data: Vec<f64>) -> u32 {
        let key = get_uniqueness_key(&data);
        let position = self
            .waveforms
            .iter()
            .position(|(stored_key, _)| *stored_key == key)
            .unwrap_or_else(|| {
                self.waveforms.push((key, data));
                self.waveforms.len() - 1
            });
        u32::try_from(position).unwrap_or(u32::MAX)
    }

    pub(crate) fn get_sample_count(&self) -> usize {
        self.waveforms.iter().map(|(_, data)| data.len()).sum()
    }

    /// The waveforms by name. qblox-scheduler names them by a hash that differs from run to
    /// run; here a waveform is named by its index.
    pub(crate) fn get_waveforms(&self) -> BTreeMap<String, Waveform> {
        (0u32..)
            .zip(&self.waveforms)
            .map(|(index, (_, data))| {
                let waveform = Waveform {
                    data: data.clone(),
                    index: Some(index),
                };
                (index.to_string(), waveform)
            })
            .collect()
    }
}

/// Samples a shape once per nanosecond over `sample_count` nanoseconds.
pub(crate) fn get_samples(
    shape: &Shape,
    duration: f64,
    sample_count: usize,
) -> Result<Vec<Complex64>> {
    let times: Vec<f64> = (0..sample_count)
        .map(|index| index as f64 / SAMPLING_RATE)
        .collect();
    match shape {
        Shape::Square { amplitude } => Ok(vec![*amplitude; sample_count]),
        Shape::Drag {
            amplitude,
            beta,
            sigma,
            phase,
        } => Ok(get_drag_samples(
            &times, duration, *amplitude, *beta, *sigma, *phase,
        )),
        Shape::Ramp { amplitude } => Ok(times
            .iter()
            // Adding zero makes the first sample of a ramp down 0 and not -0, which names
            // another waveform, as it does for qblox-scheduler.
            .map(|time| Complex64::new(amplitude / duration * time + 0.0, 0.0))
            .collect()),
        Shape::SoftSquare { amplitude } => Ok(get_soft_square_samples(sample_count)
            .into_iter()
            .map(|sample| Complex64::new(amplitude * sample, 0.0))
            .collect()),
        Shape::Numerical {
            samples,
            t_samples,
            amplitude,
        } => get_numerical_samples(&times, samples, t_samples, *amplitude),
    }
}

/// Samples values given at `t_samples` once per nanosecond, on straight lines between them.
pub(crate) fn interpolate(times: &[f64], t_samples: &[f64], samples: &[f64]) -> Vec<f64> {
    times
        .iter()
        .map(|time| {
            // The first sample at or after the time, kept off both ends so that times
            // outside the samples continue the nearest line.
            let upper = t_samples
                .partition_point(|t_sample| t_sample < time)
                .clamp(1, t_samples.len() - 1);
            let lower = upper - 1;
            let slope = (samples[upper] - samples[lower]) / (t_samples[upper] - t_samples[lower]);
            slope * (time - t_samples[lower]) + samples[lower]
        })
        .collect()
}

/// Checks that samples and their times can be interpolated.
pub(crate) fn check_is_interpolable(
    t_samples: &[f64],
    sample_count: usize,
    what: &str,
) -> Result<()> {
    let is_increasing = t_samples.windows(2).all(|pair| pair[0] < pair[1]);
    if t_samples.len() < 2 || t_samples.len() != sample_count || !is_increasing {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "{what} has {sample_count} samples at {} times; it takes two or more samples, \
                 each with its time, in increasing order",
                t_samples.len()
            ),
        ));
    }
    Ok(())
}

/// Splits samples into a waveform per path with its largest sample at 1, and gains.
pub(crate) fn normalize(samples: &[Complex64]) -> Option<NormalizedPulse> {
    let real: Vec<f64> = samples.iter().map(|sample| sample.re).collect();
    let imaginary: Vec<f64> = samples.iter().map(|sample| sample.im).collect();
    let (gain_i, waveform_i) = normalize_path(&real);
    let (gain_q, waveform_q) = normalize_path(&imaginary);
    let is_too_large = gain_i.abs() > 1.0
        || gain_q.abs() > 1.0
        || waveform_i
            .iter()
            .chain(&waveform_q)
            .any(|sample| sample.abs() > 1.0);
    if is_too_large {
        return None;
    }
    Some(NormalizedPulse {
        gain_i,
        gain_q,
        waveform_i: (gain_i.abs() >= SMALLEST_PLAYED_GAIN).then_some(waveform_i),
        waveform_q: (gain_q.abs() >= SMALLEST_PLAYED_GAIN).then_some(waveform_q),
    })
}

/// The sample furthest from zero, with its sign, and the samples divided by it.
fn normalize_path(samples: &[f64]) -> (f64, Vec<f64>) {
    let mut extremum = 0.0_f64;
    for sample in samples {
        if sample.abs() > extremum.abs() {
            extremum = *sample;
        }
    }
    if extremum == 0.0 {
        return (0.0, vec![0.0; samples.len()]);
    }
    (
        extremum,
        samples.iter().map(|sample| sample / extremum).collect(),
    )
}

fn get_uniqueness_key(data: &[f64]) -> Vec<u64> {
    data.iter()
        .map(|sample| ((sample * UNIQUENESS_SCALE).round_ties_even() / UNIQUENESS_SCALE).to_bits())
        .collect()
}

fn get_drag_samples(
    times: &[f64],
    duration: f64,
    amplitude: f64,
    beta: f64,
    sigma: Option<f64>,
    phase: f64,
) -> Vec<Complex64> {
    let Some(first_time) = times.first() else {
        return Vec::new();
    };
    let center = first_time + duration / 2.0;
    let sigma = sigma.unwrap_or(duration / SIGMAS_IN_DURATION);
    let mut gaussian: Vec<f64> = times
        .iter()
        .map(|time| amplitude * (-0.5 * (time - center).powi(2) / sigma.powi(2)).exp())
        .collect();
    let mut derivative: Vec<f64> = times
        .iter()
        .zip(&gaussian)
        .map(|(time, value)| -beta * (time - center) / sigma.powi(2) * value)
        .collect();
    // Both are moved so that their ends average to zero; the derivative was taken first.
    subtract_end_average(&mut gaussian);
    subtract_end_average(&mut derivative);
    let rotation = Complex64::from_polar(1.0, phase * PI / 180.0);
    gaussian
        .iter()
        .zip(&derivative)
        .map(|(in_phase, quadrature)| Complex64::new(*in_phase, *quadrature) * rotation)
        .collect()
}

fn subtract_end_average(samples: &mut [f64]) {
    let (Some(first), Some(last)) = (samples.first(), samples.last()) else {
        return;
    };
    let average = (first + last) / 2.0;
    for sample in samples {
        *sample -= average;
    }
}

/// A square of ones smoothed by a Hann window half its length, scaled to peak at 1.
fn get_soft_square_samples(sample_count: usize) -> Vec<f64> {
    if sample_count <= 1 {
        return vec![1.0; sample_count];
    }
    let window = get_hann_window(sample_count / 2);
    // The middle `sample_count` samples of the square convolved with the window.
    let offset = (window.len() - 1) / 2;
    let smoothed: Vec<f64> = (0..sample_count)
        .map(|index| {
            let position = index + offset;
            window
                .iter()
                .enumerate()
                .filter(|(window_index, _)| {
                    *window_index <= position && position - window_index < sample_count
                })
                .map(|(_, weight)| weight)
                .sum()
        })
        .collect();
    let peak = smoothed.iter().copied().fold(f64::MIN, f64::max);
    smoothed.iter().map(|sample| sample / peak).collect()
}

/// A symmetric Hann window.
fn get_hann_window(length: usize) -> Vec<f64> {
    if length == 1 {
        return vec![1.0];
    }
    (0..length)
        .map(|index| 0.5 - 0.5 * (2.0 * PI * index as f64 / (length - 1) as f64).cos())
        .collect()
}

fn get_numerical_samples(
    times: &[f64],
    samples: &[Complex64],
    t_samples: &[f64],
    amplitude: Complex64,
) -> Result<Vec<Complex64>> {
    check_is_interpolable(t_samples, samples.len(), "a numerical pulse")?;
    let spacing = t_samples[1] - t_samples[0];
    let starts_late = times
        .first()
        .is_some_and(|first| *first < t_samples[0] - spacing);
    let ends_early = times
        .last()
        .is_some_and(|last| *last > t_samples[t_samples.len() - 1] + spacing);
    if starts_late || ends_early {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "a numerical pulse's samples do not cover it: the first is at time zero".to_owned(),
        ));
    }
    let real: Vec<f64> = samples.iter().map(|sample| sample.re).collect();
    let real = interpolate(times, t_samples, &real);
    let is_real = samples.iter().all(|sample| sample.im == 0.0) && amplitude.im == 0.0;
    if is_real {
        return Ok(real
            .iter()
            .map(|value| Complex64::new(value * amplitude.re, 0.0))
            .collect());
    }
    let imaginary: Vec<f64> = samples.iter().map(|sample| sample.im).collect();
    let imaginary = interpolate(times, t_samples, &imaginary);
    Ok(real
        .iter()
        .zip(&imaginary)
        .map(|(in_phase, quadrature)| {
            if amplitude.im == 0.0 {
                Complex64::new(*in_phase, *quadrature) * amplitude.re
            } else {
                // As qblox-scheduler does: each part is scaled by its part of the amplitude.
                Complex64::new(in_phase * amplitude.re, quadrature * amplitude.im)
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(left: f64, right: f64) {
        assert!((left - right).abs() < 1e-9, "{left} is not {right}");
    }

    #[test]
    fn a_square_is_its_amplitude_throughout() {
        let amplitude = Complex64::new(0.3, 0.4);

        let samples = get_samples(&Shape::Square { amplitude }, 4e-9, 4).unwrap();

        assert_eq!(samples, vec![amplitude; 4]);
    }

    #[test]
    fn a_ramp_starts_at_zero_and_stops_a_step_short_of_its_amplitude() {
        let samples = get_samples(&Shape::Ramp { amplitude: 0.6 }, 60e-9, 60).unwrap();

        assert_eq!(samples[0].re, 0.0);
        assert_close(samples[1].re, 0.01);
        assert_close(samples[59].re, 0.59);
    }

    #[test]
    fn a_gaussian_peaks_near_its_amplitude_and_ends_near_zero() {
        let shape = Shape::Drag {
            amplitude: 0.8,
            beta: 0.0,
            sigma: None,
            phase: 0.0,
        };

        let samples = get_samples(&shape, 40e-9, 40).unwrap();

        let peak = samples
            .iter()
            .map(|sample| sample.re)
            .fold(f64::MIN, f64::max);
        assert_close(peak, 0.799_573_093_981_286_8);
        assert_close(samples[0].re, -samples[39].re);
        assert!(samples.iter().all(|sample| sample.im == 0.0));
    }

    #[test]
    fn a_phase_turns_a_gaussian_onto_the_other_path() {
        let shape = Shape::Drag {
            amplitude: 0.5,
            beta: 0.0,
            sigma: None,
            phase: 90.0,
        };

        let samples = get_samples(&shape, 20e-9, 20).unwrap();

        let peak = samples
            .iter()
            .map(|sample| sample.im)
            .fold(f64::MIN, f64::max);
        assert!(peak > 0.49);
        assert!(samples.iter().all(|sample| sample.re.abs() < 1e-12));
    }

    #[test]
    fn a_soft_square_rises_from_half_to_one_and_is_symmetric() {
        let samples = get_soft_square_samples(80);

        assert_close(samples[0], 0.5);
        assert_close(samples[1], 0.551_198_905_336_774_6);
        assert_close(samples[40], 1.0);
        assert_close(samples[2], samples[78]);
    }

    #[test]
    fn values_between_samples_lie_on_the_line_between_them() {
        let times = [0.0, 1e-9, 2e-9, 3e-9, 4e-9, 5e-9];

        let values = interpolate(&times, &[0.0, 4e-9], &[0.0, 0.4]);

        for (value, expected) in values.iter().zip([0.0, 0.1, 0.2, 0.3, 0.4, 0.5]) {
            assert_close(*value, expected);
        }
    }

    #[test]
    fn samples_without_a_time_each_are_invalid_input() {
        for t_samples in [vec![0.0], vec![0.0, 1e-9, 2e-9], vec![1e-9, 0.0]] {
            assert_eq!(
                check_is_interpolable(&t_samples, 2, "a pulse")
                    .unwrap_err()
                    .kind,
                ErrorKind::InvalidInput
            );
        }
    }

    #[test]
    fn a_pulse_is_normalised_by_its_signed_extremum() {
        let samples = vec![Complex64::new(-0.1, 0.0), Complex64::new(-0.3, 0.0)];

        let pulse = normalize(&samples).unwrap();

        assert_eq!(pulse.gain_i, -0.3);
        assert_eq!(pulse.gain_q, 0.0);
        let waveform = pulse.waveform_i.unwrap();
        assert_close(waveform[0], 1.0 / 3.0);
        assert_eq!(waveform[1], 1.0);
        assert_eq!(pulse.waveform_q, None);
    }

    #[test]
    fn a_sample_beyond_full_scale_cannot_be_normalised() {
        assert_eq!(normalize(&[Complex64::new(1.5, 0.0)]), None);
        assert_eq!(normalize(&[Complex64::new(0.0, -1.01)]), None);
    }

    #[test]
    fn equal_waveforms_are_stored_once() {
        let mut store = WaveformStore::default();

        let indices = [
            store.add(vec![1.0; 4]),
            store.add(vec![0.5; 4]),
            store.add(vec![1.0 + 1e-14; 4]),
            store.add(vec![1.0; 5]),
        ];

        assert_eq!(indices, [0, 1, 0, 2]);
        assert_eq!(store.get_sample_count(), 13);
        let waveforms = store.get_waveforms();
        assert_eq!(waveforms["2"].index, Some(2));
        assert_eq!(waveforms["2"].data.len(), 5);
    }
}
