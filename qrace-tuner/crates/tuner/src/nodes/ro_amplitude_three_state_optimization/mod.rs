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

use super::common::{
    find_first_highest, get_fit_without_error, get_readout_amplitudes, get_variable,
};
use super::three_state_discrimination::{check_states, get_discriminant, get_fits};
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::fit::discriminant::ThreeStates;
use crate::state::Record;
use crate::{Error, ErrorKind, Fits};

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

/// The amplitudes around the readout's, and states 0, 1 and 2.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let amplitudes = get_readout_amplitudes(
        qubit,
        record,
        DEFAULT_LOWEST,
        DEFAULT_HIGHEST,
        DEFAULT_POINTS,
    )?;
    Ok(vec![amplitudes, vec![0.0, 1.0, 2.0]])
}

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
    let (discriminants, failure) = get_discriminants(values, shots.len())?;
    let fidelities: Vec<f64> = discriminants.iter().map(|found| found.fidelity).collect();
    let Some(index) = find_first_highest(&fidelities) else {
        return Err(
            failure.unwrap_or_else(|| Error::invalid_input(format!("y{qubit} has no amplitudes")))
        );
    };
    let best = &discriminants[index];
    let mut fits = get_fits(&best.states, best.fidelity)?;
    // tergite-tuner stores 0 for the inverse of the confusion matrix, which its export reads.
    fits.insert("inv_cm_opt".to_string(), get_fit_without_error(0.0));
    fits.insert(
        "pulse_amp".to_string(),
        get_fit_without_error(amplitudes[best.amplitude]),
    );
    Ok(fits)
}

/// The discriminant of one amplitude's shots.
struct AmplitudeDiscriminant {
    /// The amplitude's place in the sweep.
    amplitude: usize,
    states: ThreeStates,
    fidelity: f64,
}

/// The discriminant of each amplitude that has one, and why the last of those with none has none. An
/// amplitude whose shots are told apart no better than chance is passed over; too few shots are not.
fn get_discriminants(
    values: &[Complex64],
    count: usize,
) -> Result<(Vec<AmplitudeDiscriminant>, Option<Error>), Error> {
    let mut discriminants = Vec::new();
    let mut failure = None;
    for (amplitude, shots) in values.chunks(3 * count).enumerate() {
        match get_discriminant(shots, count) {
            Ok((states, fidelity)) => discriminants.push(AmplitudeDiscriminant {
                amplitude,
                states,
                fidelity,
            }),
            Err(error) if error.kind == ErrorKind::AnalysisFailed => failure = Some(error),
            Err(error) => return Err(error),
        }
    }
    Ok((discriminants, failure))
}
