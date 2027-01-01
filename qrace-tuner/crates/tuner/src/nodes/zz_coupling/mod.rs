// This code is part of qrace.
//
// (C) Copyright Eleftherios Moschandreou 2026
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.
//
// Modified from tergite_autocalibration/lib/nodes/coupler/zz_coupling of tergite-autocalibration.

//! `zz_coupling`: how far the control qubit's frequency moves when the target is in 1, at currents around the
//! coupler's parking current, as tergite-autocalibration's: a Ramsey of the control with the target in 0
//! and in 1, at each current.

use num_complex::Complex64;

use super::common::{
    get_attributes, get_coupler_attribute_number, get_current_window, get_fit_without_error,
    get_number_or, get_points, get_steps, get_variable,
};
use super::coupler_spectroscopy::get_roles;
use super::ramsey_correction::{get_frequency, get_ramsey_sweeps};
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::{Dataset, Fit};
use crate::state::{Record, get_number};
use crate::{Error, Fits};

/// tergite-autocalibration's fine sweep: 6 currents over 10 µA around the parking current.
const CURRENT_SPAN: f64 = 10e-6;
const CURRENT_POINTS: f64 = 6.0;
/// tergite-autocalibration's delays: from 4 ns to 2 µs, every 96 ns.
const FIRST_DELAY: f64 = 4e-9;
const DELAY_STEP: f64 = 96e-9;
const DELAYS: usize = 22;

pub const NODE: Node = Node {
    name: "zz_coupling",
    program: include_str!("program.qasm"),
    sweeps: &["spectator_states", "ramsey_frequencies", "ramsey_delays"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["n_rabi_oscillations"],
    needs: &["clock_freqs:f01", "rxy:duration", "rxy:amp180"],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Coupler {
        get_currents,
        search: None,
    },
    keeps_fields: &[],
    get_inputs: None,
    settings: &["current_span", "current_points", "detunings", "delays"],
    get_points: get_sweeps,
    analyse,
    stored: &[("zz_coupling", "zz_coupling")],
};

/// `current_points` currents over `current_span` around the parking current: tergite-autocalibration's fine
/// sweep unless the configuration says.
fn get_currents(coupler: &str, record: &Record) -> Result<Vec<f64>, Error> {
    let centre = get_number(record, coupler, "parking_current")?;
    let points = get_points(record, coupler, "current_points", 1.0, CURRENT_POINTS)?;
    let span = get_number_or(record, coupler, "current_span", CURRENT_SPAN)?;
    if points == 1 {
        return Ok(vec![centre]);
    }
    get_current_window(coupler, centre, span, points)
}

/// The target in 0 and in 1, then the Ramsey's drive frequencies and delays, as `ramsey_correction`'s.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let delays = get_steps(FIRST_DELAY, DELAY_STEP, DELAYS);
    let mut sweeps = vec![vec![0.0, 1.0]];
    sweeps.extend(get_ramsey_sweeps(
        qubit,
        record,
        "clock_freqs:f01",
        &delays,
    )?);
    Ok(sweeps)
}

/// `zz_coupling`, the ZZ at the parking current, and `zz_couplings`, that at each current.
pub fn analyse(dataset: &Dataset, coupler: &str) -> Result<Fits, Error> {
    let [control, _] = get_roles(dataset, coupler)?;
    let (currents, couplings) = get_couplings(dataset, &control)?;
    let attributes = get_attributes(dataset, &control);
    let parking = get_coupler_attribute_number(attributes, "parking_current")
        .unwrap_or(currents[currents.len() / 2]);
    Ok(get_coupling_fits(&currents, &couplings, parking))
}

/// The currents of the control's variable, and the ZZ at each.
fn get_couplings(dataset: &Dataset, control: &str) -> Result<(Vec<f64>, Vec<Fit>), Error> {
    let (values, axes) = get_variable(dataset, control)?;
    let [currents, states, frequencies, delays] = axes.as_slice() else {
        return Err(Error::invalid_input(format!(
            "y{control} is not over currents, the target's states, frequencies and delays"
        )));
    };
    if states != &[0.0, 1.0] {
        return Err(Error::invalid_input(format!(
            "y{control} is over the target's states {states:?}: give 0 and 1"
        )));
    }
    let size = frequencies.len() * delays.len();
    let mut couplings = Vec::new();
    for current in values.chunks(2 * size) {
        couplings.push(get_coupling(frequencies, delays, current)?);
    }
    Ok((currents.to_vec(), couplings))
}

/// The fits: the ZZ at the `parking` current, and the list of them over the currents.
fn get_coupling_fits(currents: &[f64], couplings: &[Fit], parking: f64) -> Fits {
    let mut fits = Fits::new();
    fits.insert("zz_coupling".into(), get_at(currents, couplings, parking));
    fits.insert(
        "zz_couplings[]".into(),
        get_fit_without_error(couplings.len() as f64),
    );
    for (index, coupling) in couplings.iter().enumerate() {
        fits.insert(format!("zz_couplings[{index}]"), *coupling);
    }
    fits
}

/// The ZZ at one current, from the control's Ramsey with the target in 0, then in 1.
fn get_coupling(frequencies: &[f64], delays: &[f64], values: &[Complex64]) -> Result<Fit, Error> {
    let size = frequencies.len() * delays.len();
    let zero = get_frequency(frequencies, delays, &values[..size]);
    let one = get_frequency(frequencies, delays, &values[size..]);
    // The target in 1 moves the control by the ZZ: beyond the detunings, its fringes do not show it.
    let span = frequencies[frequencies.len() - 1] - frequencies[0];
    let zero = zero.map_err(|error| get_ramsey_error(0, error, span))?;
    let one = one.map_err(|error| get_ramsey_error(1, error, span))?;
    let error = match (zero.error, one.error) {
        (Some(zero), Some(one)) => Some(zero.hypot(one)),
        _ => None,
    };
    Ok(Fit {
        value: one.value - zero.value,
        error,
    })
}

/// Why the control's Ramsey with the target in `state` failed, over detunings of `span`.
fn get_ramsey_error(state: u8, error: Error, span: f64) -> Error {
    Error::analysis_failed(format!(
        "the control's Ramsey with the target in {state}: {}; a ZZ near half the detunings' span, \
         {:.2} MHz, or more needs wider detunings",
        error.message,
        span / 2e6
    ))
}

/// The fit at `current`, between the two currents around it, or at the nearest end.
fn get_at(currents: &[f64], fits: &[Fit], current: f64) -> Fit {
    let last = currents.len() - 1;
    let after = currents
        .partition_point(|value| *value < current)
        .clamp(1, last.max(1));
    if last == 0 {
        return fits[0];
    }
    let before = after - 1;
    let share =
        ((current - currents[before]) / (currents[after] - currents[before])).clamp(0.0, 1.0);
    let error = match (fits[before].error, fits[after].error) {
        (Some(before), Some(after)) => Some(before.max(after)),
        _ => None,
    };
    Fit {
        value: fits[before].value + share * (fits[after].value - fits[before].value),
        error,
    }
}
