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
    for operation in operations {
        if let OperationKind::Pulse(pulse) = &mut operation.kind {
            correct_pulse(pulse, correction)?;
        }
    }
    Ok(())
}

fn correct_pulse(pulse: &mut Pulse, correction: &SoftwareDistortionCorrection) -> Result<()> {
    // The times of numpy's `arange(0, duration, 1 / sampling_rate)`.
    let step = 1.0 / correction.sampling_rate;
    let count = (pulse.duration_seconds / step).ceil();
    if !(1.0..=MAX_FILTERED_SAMPLES).contains(&count) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "a pulse of {} s sampled at the {} Hz of its distortion correction is {count} \
                 samples; it is 1 to {MAX_FILTERED_SAMPLES}",
                pulse.duration_seconds, correction.sampling_rate
            ),
        ));
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Checked above.
    let times: Vec<f64> = (0..count as usize)
        .map(|index| index as f64 * step)
        .collect();
    let samples = get_samples_at(&pulse.shape, pulse.duration_seconds, &times)?;
    let mut filtered = apply_filter(&samples, &correction.filter)?;
    if let Some([low, high]) = correction.clipping_values {
        for sample in &mut filtered {
            *sample = clip(*sample, low, high);
        }
    }
    // Interpolation takes two.
    if let [only] = filtered[..] {
        filtered.push(only);
    }
    let spacing = pulse.duration_seconds / (filtered.len() - 1) as f64;
    let mut t_samples: Vec<f64> = (0..filtered.len())
        .map(|index| index as f64 * spacing)
        .collect();
    if let Some(last) = t_samples.last_mut() {
        *last = pulse.duration_seconds;
    }
    pulse.name = "NumericalPulse";
    pulse.shape = Shape::Numerical {
        samples: filtered,
        t_samples,
        amplitude: Complex64::new(1.0, 0.0),
        interpolation: Interpolation::Linear,
    };
    Ok(())
}

/// Filters samples, from a filter at rest.
fn apply_filter(samples: &[Complex64], filter: &DistortionFilter) -> Result<Vec<Complex64>> {
    match filter {
        DistortionFilter::Lfilter { b, a } => Ok(filter_section(samples, b, a)),
        DistortionFilter::Sosfilt { sos } => {
            Ok(sos.iter().fold(samples.to_vec(), |samples, section| {
                filter_section(&samples, &section[..3], &section[3..])
            }))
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
    let zero = Complex64::new(0.0, 0.0);
    let order = b.len().max(a.len());
    let get = |coefficients: &[f64], index: usize| {
        coefficients.get(index).copied().unwrap_or_default() / a[0]
    };
    let b: Vec<f64> = (0..order).map(|index| get(b, index)).collect();
    let normalized: Vec<f64> = (0..order).map(|index| get(a, index)).collect();
    let mut state = vec![zero; order];
    samples
        .iter()
        .map(|&input| {
            let output = state[0] + input * b[0];
            for index in 1..order {
                state[index - 1] = state[index] + input * b[index] - output * normalized[index];
            }
            output
        })
        .collect()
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
