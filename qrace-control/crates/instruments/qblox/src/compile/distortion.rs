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

//! `distortion_corrections` run in software: a pulse is sampled, filtered and played as the
//! samples that come out, as qblox-scheduler does.

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_schedule::{Complex64, Interpolation};

use super::operations::{Operation, OperationKind, Pulse};
use super::waveforms::{Shape, get_samples_at};
use crate::config::{DistortionFilter, SoftwareDistortionCorrection};

/// The most samples a pulse is filtered as.
const MAX_FILTERED_SAMPLES: f64 = 1_048_576.0;

/// Replaces every pulse of a sequencer by its corrected one. What is held as an offset is
/// not a pulse, and is left as it is.
pub(crate) fn correct_distortion(
    operations: &mut [Operation],
    correction: &SoftwareDistortionCorrection,
) -> Result<()> {
    check_can_be_corrected(operations)?;
    for operation in operations {
        if let OperationKind::Pulse(pulse) = &mut operation.kind {
            correct_pulse(pulse, correction)?;
        }
    }
    Ok(())
}

/// Refuses what a distortion correction is not implemented for.
fn check_can_be_corrected(operations: &[Operation]) -> Result<()> {
    // qblox-scheduler compiles no correction for a ramp that it splits into parts.
    if operations
        .iter()
        .any(|operation| matches!(operation.kind, OperationKind::VariableOffset { .. }))
    {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "a distortion correction of a ramp that is played in parts, which one longer than \
             2000 ns is"
                .to_owned(),
        ));
    }
    if operations.iter().any(
        |operation| matches!(&operation.kind, OperationKind::Pulse(pulse) if pulse.step.is_some()),
    ) {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "a distortion correction of a pulse whose amplitude steps in a loop".to_owned(),
        ));
    }
    Ok(())
}

fn correct_pulse(pulse: &mut Pulse, correction: &SoftwareDistortionCorrection) -> Result<()> {
    let times = get_sample_times(pulse.duration_seconds, correction.sampling_rate)?;
    let samples = get_samples_at(&pulse.shape, pulse.duration_seconds, &times)?;
    let mut filtered = apply_filter(&samples, &correction.filter)?;
    if let Some([low, high]) = correction.clipping_values {
        for sample in &mut filtered {
            *sample = clip(*sample, low, high);
        }
    }
    set_samples(pulse, filtered);
    Ok(())
}

/// The times a pulse is sampled at: those of numpy's `arange(0, duration, 1 / sampling_rate)`.
fn get_sample_times(duration_seconds: f64, sampling_rate: f64) -> Result<Vec<f64>> {
    let step = 1.0 / sampling_rate;
    let count = (duration_seconds / step).ceil();
    if !(1.0..=MAX_FILTERED_SAMPLES).contains(&count) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "a pulse of {duration_seconds} s sampled at the {sampling_rate} Hz of its \
                 distortion correction is {count} samples; it is 1 to {MAX_FILTERED_SAMPLES}"
            ),
        ));
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Checked above.
    let times = (0..count as usize)
        .map(|index| index as f64 * step)
        .collect();
    Ok(times)
}

/// Makes a pulse play samples, spread evenly over its duration.
fn set_samples(pulse: &mut Pulse, mut samples: Vec<Complex64>) {
    // Interpolation takes two.
    if let [only] = samples[..] {
        samples.push(only);
    }
    let spacing = pulse.duration_seconds / (samples.len() - 1) as f64;
    let mut t_samples: Vec<f64> = (0..samples.len())
        .map(|index| index as f64 * spacing)
        .collect();
    // The last is at the end exactly, however the multiplications round.
    if let Some(last) = t_samples.last_mut() {
        *last = pulse.duration_seconds;
    }
    pulse.name = "NumericalPulse";
    pulse.shape = Shape::Numerical {
        samples,
        t_samples,
        amplitude: Complex64::new(1.0, 0.0),
        interpolation: Interpolation::Linear,
    };
}

/// Filters samples, from a filter at rest.
fn apply_filter(samples: &[Complex64], filter: &DistortionFilter) -> Result<Vec<Complex64>> {
    match filter {
        DistortionFilter::Lfilter { b, a } => Ok(filter_section(samples, b, a)),
        DistortionFilter::Sosfilt { sos } => {
            // Each section filters what the one before it gave.
            let mut filtered = samples.to_vec();
            for section in sos {
                filtered = filter_section(&filtered, &section[..3], &section[3..]);
            }
            Ok(filtered)
        }
        DistortionFilter::Other { filter_func, .. } => Err(get_unsupported_filter(filter_func)),
    }
}

pub(crate) fn get_unsupported_filter(filter_func: &str) -> Error {
    Error::new(
        ErrorKind::Unsupported,
        format!(
            "the distortion filter '{filter_func}'; only 'scipy.signal.lfilter' and \
             'scipy.signal.sosfilt' are supported"
        ),
    )
}

/// A linear filter in direct form II transposed, as `scipy.signal.lfilter` runs it.
fn filter_section(samples: &[Complex64], b: &[f64], a: &[f64]) -> Vec<Complex64> {
    let order = b.len().max(a.len());
    // A closure: the coefficients divided by `a[0]`, and padded with zeros to the order.
    let normalize = |coefficients: &[f64]| -> Vec<f64> {
        (0..order)
            .map(|index| coefficients.get(index).copied().unwrap_or_default() / a[0])
            .collect()
    };
    let numerator = normalize(b);
    let denominator = normalize(a);
    let mut state = vec![Complex64::new(0.0, 0.0); order];
    let mut filtered = Vec::with_capacity(samples.len());
    for &input in samples {
        let output = state[0] + input * numerator[0];
        for index in 1..order {
            state[index - 1] =
                state[index] + input * numerator[index] - output * denominator[index];
        }
        filtered.push(output);
    }
    filtered
}

/// numpy's `clip`, which orders complex numbers by their real part and then their imaginary.
fn clip(sample: Complex64, low: f64, high: f64) -> Complex64 {
    let is_below = |left: Complex64, right: Complex64| {
        left.re < right.re || (left.re == right.re && left.im < right.im)
    };
    let low = Complex64::new(low, 0.0);
    let high = Complex64::new(high, 0.0);
    let raised = if is_below(sample, low) { low } else { sample };
    if is_below(high, raised) { high } else { raised }
}
