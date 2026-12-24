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

//! `ro_amplitude_three_state_optimization`: the readout amplitude whose single shots tell 0, 1 and 2 apart
//! best, and the boundaries that tell them apart there.

use num_complex::Complex64;

use super::common::{get_linspace, get_number_or, get_points, get_variable};
use super::three_state_discrimination::{check_states, get_discriminant, get_fits};
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::discriminant::ThreeStates;
use crate::fit::{Dataset, Fit};
use crate::state::{Record, get_number};
use crate::{Error, Fits};

/// tergite-tuner's sweep: 30 amplitudes from 0.4 to 1.4 times the readout's.
const DEFAULT_LOWEST: f64 = 0.4;
const DEFAULT_HIGHEST: f64 = 1.4;
const DEFAULT_POINTS: f64 = 30.0;
/// tergite-tuner's shots of each state at each amplitude.
const SHOTS: u32 = 1000;

pub const NODE: Node = Node {
    name: "ro_amplitude_three_state_optimization",
    program: include_str!("program.qasm"),
    sweeps: &["ro_amplitudes", "qubit_states"],
    outer_sweeps: 1,
    outer_fields: &[("ro_amplitudes", "measure:pulse_amp")],
    reads_from: &[(
        "clock_freqs:readout",
        "extended_clock_freqs:readout_3state_opt",
    )],
    depends_on: &["ro_frequency_three_state_optimization"],
    needs: &[
        "clock_freqs:f01",
        "rxy:duration",
        "rxy:amp180",
        "clock_freqs:f12",
        "r12:ef_duration",
        "r12:ef_amp180",
        "extended_clock_freqs:readout_3state_opt",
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
        ("pulse_amp", "measure_3state_opt:pulse_amp"),
        ("centroid_I", "centroid_I"),
        ("centroid_Q", "centroid_Q"),
        ("omega_01", "omega_01"),
        ("omega_12", "omega_12"),
        ("omega_20", "omega_20"),
        ("inv_cm_opt", "inv_cm_opt"),
    ],
};

/// `amplitude_points` amplitudes from `amplitude_lowest` to `amplitude_highest` times the readout's,
/// `measure:pulse_amp`; and states 0, 1 and 2.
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
    Ok(vec![
        get_linspace(readout * lowest, readout * highest, points),
        vec![0.0, 1.0, 2.0],
    ])
}

/// What [`get_discriminants`] finds.
type Discriminants = (Vec<Option<(ThreeStates, f64)>>, Option<Error>);

/// At each amplitude, the discriminant of the three states' shots and its assignment fidelity, as
/// tergite-tuner's; `pulse_amp` is the lowest amplitude of the highest. Its boundaries are
/// `three_state_discrimination`'s.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    let (values, axes) = get_variable(dataset, qubit)?;
    let [amplitudes, states, shots] = axes.as_slice() else {
        return Err(Error::invalid_input(format!(
            "y{qubit} is not over amplitudes, states and shots"
        )));
    };
    check_states(states, qubit)?;
    let count = shots.len();
    let (fitted, failure) = get_discriminants(values, count)?;
    let Some(index) = find_first_best(&fitted) else {
        return Err(
            failure.unwrap_or_else(|| Error::invalid_input(format!("y{qubit} has no amplitudes")))
        );
    };
    let Some((found, fidelity)) = &fitted[index] else {
        unreachable!("the best amplitude has a discriminant");
    };
    let mut fits = get_fits(found, *fidelity)?;
    // tergite-tuner stores 0 for the inverse of the confusion matrix, which its export reads.
    fits.insert(
        "inv_cm_opt".to_string(),
        Fit {
            value: 0.0,
            error: None,
        },
    );
    fits.insert(
        "pulse_amp".to_string(),
        Fit {
            value: amplitudes[index],
            error: None,
        },
    );
    Ok(fits)
}

/// Each amplitude's discriminant and its fidelity, and why the last of those with none has none. An amplitude
/// whose shots are told apart no better than chance is passed over; too few shots are not.
fn get_discriminants(values: &[Complex64], count: usize) -> Result<Discriminants, Error> {
    let mut fitted = Vec::new();
    let mut failure = None;
    for shots in values.chunks(3 * count) {
        match get_discriminant(shots, count) {
            Ok(found) => fitted.push(Some(found)),
            Err(error) if error.kind == crate::ErrorKind::AnalysisFailed => {
                fitted.push(None);
                failure = Some(error);
            }
            Err(error) => return Err(error),
        }
    }
    Ok((fitted, failure))
}

/// The first amplitude of the highest fidelity.
fn find_first_best(fitted: &[Option<(ThreeStates, f64)>]) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (index, found) in fitted.iter().enumerate() {
        if let Some((_, fidelity)) = found
            && best.is_none_or(|(_, highest)| *fidelity > highest)
        {
            best = Some((index, *fidelity));
        }
    }
    best.map(|(index, _)| index)
}
