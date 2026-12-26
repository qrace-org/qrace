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

//! What the CZ's Ramsey nodes share: their pulses, their phases and the phase of a fringe.

use super::super::common::{get_linspace, get_points};
use super::leads::get_shares;
use super::{DURATION_STEP, get_amplitudes, get_durations};
use crate::Error;
use crate::fit::Dataset;
use crate::fit::models::oscillation;
use crate::state::Record;

/// tergite-tuner's shots of the calibration and of the local phases.
pub(super) const RAMSEY_SHOTS: u32 = 512;
/// The least amplitude of a Ramsey's fringe, of its share of 1, whose phase is taken: a fifth of a full
/// fringe's 0.5, which readout error and decay shrink.
const MIN_FRINGE: f64 = 0.1;

/// Ramsey phases over `range`: from its first to its second, in degrees, `phase_points` of them or its third.
pub(super) fn get_phases(qubit: &str, record: &Record, range: [f64; 3]) -> Result<Vec<f64>, Error> {
    let [first, last, default] = range;
    let points = get_points(record, qubit, "coupler:phase_points", 4.0, default)?;
    Ok(get_linspace(first, last, points))
}

/// A CZ pulse's inputs: its frequency, amplitude and duration.
pub(super) fn get_pulse_inputs(
    qubit: &str,
    record: &Record,
    frequency: f64,
    duration: f64,
) -> Result<Vec<(&'static str, Vec<f64>)>, Error> {
    let mut inputs = get_amplitudes(qubit, record, &[])?;
    inputs.push(("cz_frequencies", vec![frequency]));
    inputs.push((
        "cz_durations",
        get_durations(qubit, duration, duration, DURATION_STEP)?,
    ));
    Ok(inputs)
}

/// How far, in degrees, a Ramsey's fringe is along its phases: where a cosine of one turn over 360 degrees,
/// fitted to the share of 1 at each phase, peaks. A qubit turned by an angle moves its fringe by as much, so
/// a frame turned by it after undoes it. Fails where the fringe's amplitude is under [`MIN_FRINGE`]: no
/// fringe, whose phase is the noise's.
pub(super) fn get_fringe_phase(phases: &[f64], ones: &[f64]) -> Result<f64, Error> {
    let mut parameters = oscillation::guess_cosine(phases, ones)?;
    parameters[1].value = 1.0 / 360.0;
    parameters[1].vary = false;
    let fitted = oscillation::fit_cosine(phases, ones, &parameters)?;
    let (amplitude, phase) = (
        fitted.parameters["amplitude"].value,
        fitted.parameters["phase"].value,
    );
    if amplitude.is_nan() || amplitude.abs() < MIN_FRINGE {
        return Err(Error::analysis_failed(format!(
            "its Ramsey shows no fringe: the share of 1 swings by {amplitude:.3} about its mean, under \
             {MIN_FRINGE}"
        )));
    }
    // A negative amplitude is a fringe half a turn on.
    let phase = if amplitude < 0.0 {
        phase + std::f64::consts::PI
    } else {
        phase
    };
    Ok(-phase.to_degrees())
}

/// The qubit's sweeps, and its share of 1 at each of their points.
pub(super) fn get_ones(
    dataset: &Dataset,
    element: &str,
) -> Result<(Vec<Vec<f64>>, Vec<f64>), Error> {
    let (sweeps, shares) = get_shares(dataset, element)?;
    let ones = shares.iter().map(|share| share[1]).collect();
    Ok((sweeps, ones))
}
