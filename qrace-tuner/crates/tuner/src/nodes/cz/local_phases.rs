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

//! `cz_local_phases`: the turn of each qubit's phase by the CZ, which the CZ undoes.

use super::super::common::get_fit_without_error;
use super::super::coupler_spectroscopy::get_roles;
use super::super::randomized_benchmarking::SECTORS;
use super::super::{Element, Node};
use super::ramsey::{RAMSEY_SHOTS, get_fringe_phase, get_ones, get_phases, get_pulse_inputs};
use super::{NEEDS, READS_FROM, get_coupler_number, get_parking_current};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::state::Record;
use crate::{Error, Fits};

/// tergite-tuner's Ramsey phases of the local phases, in degrees: 31 over one turn.
const LOCAL_PHASES: [f64; 3] = [0.0, 360.0, 31.0];

pub const CZ_LOCAL_PHASES: Node = Node {
    name: "cz_local_phases",
    program: include_str!("local_phases.qasm"),
    sweeps: &["swaps", "gate_modes", "local_phases"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &READS_FROM,
    depends_on: &["cz_calibration"],
    needs: &NEEDS,
    repetitions: RAMSEY_SHOTS,
    keeps_shots: true,
    element: Element::Coupler {
        get_currents: get_parking_current,
        search: None,
    },
    keeps_fields: &SECTORS,
    get_inputs: Some(get_calibrated),
    settings: &["phase_points"],
    get_points: get_local_sweeps,
    analyse: analyse_local_phases,
    stored: &[
        ("cz_dynamic_control", "cz_dynamic_control"),
        ("cz_dynamic_target", "cz_dynamic_target"),
    ],
};

/// How far the CZ's pulse turns each qubit's phase.
pub fn analyse_local_phases(dataset: &Dataset, coupler: &str) -> Result<Fits, Error> {
    let [control, target] = get_roles(dataset, coupler)?;
    let mut fits = Fits::new();
    // The rows of the first swap are the target's Ramsey, of the second the control's.
    for (swap, qubit, field) in [
        (0, &target, "cz_dynamic_target"),
        (1, &control, "cz_dynamic_control"),
    ] {
        let phase = get_local_phase(dataset, qubit, swap)?;
        fits.insert(field.to_string(), get_fit_without_error(get_wrapped(phase)));
    }
    Ok(fits)
}

/// How far the pulse turns one qubit's phase: its fringe around the pulse less around the wait, in the rows of
/// its `swap`.
fn get_local_phase(dataset: &Dataset, qubit: &str, swap: usize) -> Result<f64, Error> {
    let (sweeps, ones) = get_ones(dataset, qubit)?;
    let [currents, swaps, modes, phases] = sweeps.as_slice() else {
        return Err(Error::invalid_input(format!(
            "y{qubit} is not over a current, swaps, gate modes and phases"
        )));
    };
    if currents.len() != 1 || swaps.len() != 2 || modes.len() != 2 || phases.len() < 4 {
        return Err(Error::invalid_input(format!(
            "y{qubit} is over {} currents, {} swaps, {} gate modes and {} phases: give 1, 2, 2 and at \
             least 4",
            currents.len(),
            swaps.len(),
            modes.len(),
            phases.len()
        )));
    }
    let rows = &ones[swap * 2 * phases.len()..(swap + 1) * 2 * phases.len()];
    let (idle, gate) = rows.split_at(phases.len());
    let turned = get_qubit_fringe_phase(qubit, phases, gate)?;
    Ok(turned - get_qubit_fringe_phase(qubit, phases, idle)?)
}

/// The phase of the qubit's fringe, or an error that names it.
fn get_qubit_fringe_phase(qubit: &str, phases: &[f64], ones: &[f64]) -> Result<f64, Error> {
    get_fringe_phase(phases, ones).map_err(|error| Error {
        message: format!("{qubit}: {}", error.message),
        ..error
    })
}

/// The Ramsey of the target and of the control, around the pulse and around a wait, and tergite-tuner's
/// phases.
fn get_local_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    Ok(vec![
        vec![0.0, 1.0],
        vec![0.0, 1.0],
        get_phases(qubit, record, LOCAL_PHASES)?,
    ])
}

/// The coupler's calibrated CZ.
fn get_calibrated(
    qubit: &str,
    record: &Record,
    _sweeps: &[Vec<f64>],
) -> Result<Vec<(&'static str, Vec<f64>)>, Error> {
    let frequency = get_coupler_number(record, qubit, "cz_pulse_frequency")?;
    let duration = get_coupler_number(record, qubit, "cz_pulse_duration")?;
    get_pulse_inputs(qubit, record, frequency, duration)
}

/// An angle in degrees, from -180 to 180.
fn get_wrapped(degrees: f64) -> f64 {
    let wrapped = degrees.rem_euclid(360.0);
    if wrapped > 180.0 {
        wrapped - 360.0
    } else {
        wrapped
    }
}
