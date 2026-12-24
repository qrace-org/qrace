// This code is part of rfqontrol-tuner.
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

//! `ro_amplitude_two_state_optimization`: the readout amplitude whose single shots tell state 0 from state 1
//! best, and the rotation and threshold that read a shot as a bit.

use std::f64::consts::{PI, TAU};

use num_complex::Complex64;

use super::common::{get_linspace, get_number_or, get_points, get_variable};
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::discriminant::{self, Discriminant};
use crate::fit::{Dataset, Fit};
use crate::state::{Record, get_number};
use crate::{Error, Fits};

/// tergite-tuner's sweep: 45 amplitudes from a quarter of the readout's to 1.2 times it.
const DEFAULT_LOWEST: f64 = 0.25;
const DEFAULT_HIGHEST: f64 = 1.2;
const DEFAULT_POINTS: f64 = 45.0;
/// tergite-tuner's shots of each state at each amplitude.
const SHOTS: u32 = 1000;

pub const NODE: Node = Node {
    name: "ro_amplitude_two_state_optimization",
    program: include_str!("program.qasm"),
    sweeps: &["ro_amplitudes", "qubit_states", "ro_frequencies"],
    outer_sweeps: 1,
    outer_fields: &[("ro_amplitudes", "measure:pulse_amp")],
    reads_from: &[],
    depends_on: &["ro_frequency_two_state_optimization"],
    needs: &[
        "clock_freqs:f01",
        "rxy:duration",
        "rxy:amp180",
        "extended_clock_freqs:readout_2state_opt",
    ],
    repetitions: SHOTS,
    keeps_shots: true,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["amplitude_lowest", "amplitude_highest", "amplitude_points"],
    get_points: get_sweeps,
    analyse,
    stored: &[
        ("pulse_amp", "measure_2state_opt:pulse_amp"),
        ("acq_rotation", "measure_2state_opt:acq_rotation"),
        ("acq_threshold", "measure_2state_opt:acq_threshold"),
        ("lda_coef_0", "lda_coef_0"),
        ("lda_coef_1", "lda_coef_1"),
        ("lda_intercept", "lda_intercept"),
    ],
};

/// `amplitude_points` amplitudes from `amplitude_lowest` to `amplitude_highest` times the readout's,
/// `measure:pulse_amp`, which `punchout` finds; states 0 and 1; and the frequency that tells them apart
/// best.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let readout = get_number(record, qubit, "measure:pulse_amp")?;
    let lowest = get_number_or(record, qubit, "amplitude_lowest", DEFAULT_LOWEST)?;
    let highest = get_number_or(record, qubit, "amplitude_highest", DEFAULT_HIGHEST)?;
    let points = get_points(record, qubit, "amplitude_points", 1.0, DEFAULT_POINTS)?;
    if lowest.is_nan() || lowest <= 0.0 || highest < lowest || readout * highest > 1.0 {
        return Err(Error::invalid_input(format!(
            "{qubit} sweeps from {lowest} to {highest} times measure:pulse_amp, {readout}: give a lowest \
             above 0, a highest not below it, and amplitudes within full scale"
        )));
    }
    let frequency = get_number(record, qubit, "extended_clock_freqs:readout_2state_opt")?;
    Ok(vec![
        get_linspace(readout * lowest, readout * highest, points),
        vec![0.0, 1.0],
        vec![frequency],
    ])
}

/// At each amplitude, the discriminant of the two states' shots and its assignment fidelity, as
/// tergite-tuner's; `pulse_amp` is the amplitude of the highest. Its discriminant gives `lda_coef_0`,
/// `lda_coef_1` and `lda_intercept`, and `acq_rotation`, in degrees, and `acq_threshold`: the rotation
/// that turns the discriminant's normal onto I, so that a shot turned by it is read as 1 above the
/// threshold, as qblox-scheduler's thresholded acquisition. `fidelity` is the highest fidelity.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    let (values, axes) = get_variable(dataset, qubit)?;
    let [amplitudes, states, frequencies, shots] = axes.as_slice() else {
        return Err(Error::invalid_input(format!(
            "y{qubit} is not over amplitudes, states, a frequency and shots"
        )));
    };
    if *states != [0.0, 1.0] || frequencies.len() != 1 {
        return Err(Error::invalid_input(format!(
            "y{qubit} is over states {states:?} and {} frequencies: give states 0 and 1 at one frequency",
            frequencies.len()
        )));
    }
    let count = shots.len();
    let labels: Vec<u8> = [0, 1]
        .iter()
        .flat_map(|state| vec![*state; count])
        .collect();
    let mut fitted = Vec::new();
    for shots in values.chunks(2 * count) {
        fitted.push(get_discriminant(shots, &labels)?);
    }
    // The first of the highest, as numpy's argmax in tergite-tuner: the lowest amplitude where the fidelity
    // has stopped rising.
    let mut best_index = None;
    for (index, (_, fidelity)) in fitted.iter().enumerate() {
        if best_index.is_none_or(|best: usize| *fidelity > fitted[best].1) {
            best_index = Some(index);
        }
    }
    let Some(index) = best_index else {
        return Err(Error::invalid_input(format!("y{qubit} has no amplitudes")));
    };
    let (best, fidelity) = &fitted[index];
    let [a, b] = best.coefficients;
    let norm = a.hypot(b);
    let rotation = (-b.atan2(a)).rem_euclid(TAU);
    let threshold = -best.intercept / norm;
    let fit = |value| Fit { value, error: None };
    Ok([
        ("pulse_amp".to_string(), fit(amplitudes[index])),
        ("acq_rotation".to_string(), fit(rotation * 180.0 / PI)),
        ("acq_threshold".to_string(), fit(threshold)),
        ("lda_coef_0".to_string(), fit(a)),
        ("lda_coef_1".to_string(), fit(b)),
        ("lda_intercept".to_string(), fit(best.intercept)),
        ("fidelity".to_string(), fit(*fidelity)),
    ]
    .into())
}

/// The discriminant of one amplitude's shots, of the states `labels` say, and its fidelity.
fn get_discriminant(shots: &[Complex64], labels: &[u8]) -> Result<(Discriminant, f64), Error> {
    let failed = |error: crate::fit::Error| Error::analysis_failed(error.message);
    let found = discriminant::fit(shots, labels).map_err(failed)?;
    let fidelity = found.get_fidelity(shots, labels).map_err(failed)?;
    Ok((found, fidelity))
}
