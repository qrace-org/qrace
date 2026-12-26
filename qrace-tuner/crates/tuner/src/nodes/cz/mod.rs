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

//! A coupler's CZ: a pulse on its flux line at the frequency between |11> and |20>, or |02>, of its qubits,
//! which takes the pair there and back, turning the phase of |11> by pi. Each node runs for a coupler at its
//! `parking_current`, its qubits read out in three states.

mod calibration;
mod chevron;
mod leads;
mod local_phases;
mod parametrization;
mod ramsey;
mod rb;

pub use calibration::{CZ_CALIBRATION, analyse_calibration};
pub use chevron::{CZ_CHEVRON, analyse_chevron};
pub use local_phases::{CZ_LOCAL_PHASES, analyse_local_phases};
pub use parametrization::{
    CZ_PARAMETRIZATION, analyse_parametrization, predict_parametrization, refine_parametrization,
};
pub use rb::{CZ_RB, analyse as analyse_rb};

use super::common::get_number_or;
use super::randomized_benchmarking::SECTORS;
use crate::state::{Record, get_number};
use crate::{Error, device_file};

/// The step between a sweep's durations: tergite-tuner's.
const DURATION_STEP: f64 = 8e-9;
/// tergite-tuner's shots.
const SHOTS: u32 = 128;
/// What each qubit of a CZ node needs: its pi pulse, and its three-state readout.
const NEEDS: [&str; 10] = [
    "clock_freqs:f01",
    "rxy:duration",
    "rxy:amp180",
    "extended_clock_freqs:readout_3state_opt",
    "measure_3state_opt:pulse_amp",
    SECTORS[0],
    SECTORS[1],
    SECTORS[2],
    SECTORS[3],
    SECTORS[4],
];
/// A CZ node reads out at the three-state readout.
const READS_FROM: [(&str, &str); 2] = [
    (
        "clock_freqs:readout",
        "extended_clock_freqs:readout_3state_opt",
    ),
    ("measure:pulse_amp", "measure_3state_opt:pulse_amp"),
];

/// A coupler's current: its `parking_current`.
fn get_parking_current(coupler: &str, record: &Record) -> Result<Vec<f64>, Error> {
    Ok(vec![get_number(record, coupler, "parking_current")?])
}

/// A value of the qubit's coupler, which the qubit's record has under `coupler`.
fn get_coupler_number(record: &Record, qubit: &str, field: &str) -> Result<f64, Error> {
    get_number(record, qubit, &format!("coupler:{field}"))
}

/// A value of the qubit's coupler, or `default` if it has none.
fn get_coupler_number_or(
    record: &Record,
    qubit: &str,
    field: &str,
    default: f64,
) -> Result<f64, Error> {
    get_number_or(record, qubit, &format!("coupler:{field}"), default)
}

/// Durations from `start` to at most `stop`, `step` apart, each whole nanoseconds and at least a CZ's rise and
/// fall.
fn get_durations(qubit: &str, start: f64, stop: f64, step: f64) -> Result<Vec<f64>, Error> {
    let nanoseconds = [start, stop, step].map(|seconds| seconds * 1e9);
    let is_whole = |value: f64| value.is_finite() && (value - value.round()).abs() < 1e-6;
    let least = device_file::MIN_CZ;
    if !nanoseconds.iter().all(|value| is_whole(*value))
        || nanoseconds[0] < least
        || nanoseconds[2] <= 0.0
        || nanoseconds[1] < nanoseconds[0]
    {
        return Err(Error::invalid_input(format!(
            "{qubit}'s coupler sweeps durations from {start} s to {stop} s, {step} s apart: give whole \
             nanoseconds, a start of at least {least} ns, the CZ pulse's rise and fall, and a step above 0"
        )));
    }
    let [start, stop, step] = nanoseconds.map(f64::round);
    let count = ((stop - start) / step).floor() as usize + 1;
    if count as f64 > super::MAX_POINTS {
        return Err(Error::invalid_input(format!(
            "{qubit}'s coupler sweeps {count} durations, more than {}",
            super::MAX_POINTS
        )));
    }
    Ok((0..count)
        .map(|index| (start + step * index as f64) * 1e-9)
        .collect())
}

/// Each qubit's input: its coupler's `cz_pulse_amplitude`.
fn get_amplitudes(
    qubit: &str,
    record: &Record,
    _sweeps: &[Vec<f64>],
) -> Result<Vec<(&'static str, Vec<f64>)>, Error> {
    let amplitude = get_coupler_number(record, qubit, "cz_pulse_amplitude")?;
    if !(amplitude > 0.0 && amplitude <= 1.0) {
        return Err(Error::invalid_input(format!(
            "{qubit}'s coupler cz_pulse_amplitude is {amplitude}: give one above 0 and at most full scale, 1"
        )));
    }
    Ok(vec![("cz_amplitudes", vec![amplitude])])
}
