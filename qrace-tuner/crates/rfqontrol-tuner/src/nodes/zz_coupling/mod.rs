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
//
// Modified from tergite_autocalibration/lib/nodes/coupler/zz_coupling of tergite-autocalibration.

//! `zz_coupling`: how far the control qubit's frequency moves when the target is in 1, at currents around the
//! coupler's parking current, as tergite-autocalibration's: a Ramsey of the control with the target in 0
//! and in 1, at each current.

use serde_json::Value;

use super::common::{get_linspace, get_number_or, get_points, get_variable};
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
    if span.is_nan() || span <= 0.0 {
        return Err(Error::invalid_input(format!(
            "{coupler} current_span is {span}: give one above 0 for {points} currents"
        )));
    }
    Ok(get_linspace(
        centre - span / 2.0,
        centre + span / 2.0,
        points,
    ))
}

/// The target in 0 and in 1, then the Ramsey's drive frequencies and delays, as `ramsey_correction`'s.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let delays: Vec<f64> = (0..DELAYS)
        .map(|index| FIRST_DELAY + DELAY_STEP * index as f64)
        .collect();
    let ramsey = get_ramsey_sweeps(qubit, record, "clock_freqs:f01", &delays)?;
    Ok([vec![vec![0.0, 1.0]], ramsey].concat())
}

/// The ZZ at each current: the control's frequency with the target in 1 less with the target in 0. The ZZ
/// stored is at the parking current, between the two currents around it. tergite-autocalibration stores the
/// last current's.
pub fn analyse(dataset: &Dataset, coupler: &str) -> Result<Fits, Error> {
    let [control, _] = get_roles(dataset, coupler)?;
    let (values, axes) = get_variable(dataset, &control)?;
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
        let [zero, one] = [&current[..size], &current[size..]]
            .map(|values| get_frequency(frequencies, delays, values));
        // The target in 1 moves the control by the ZZ: beyond the detunings, its fringes do not show it.
        let span = frequencies[frequencies.len() - 1] - frequencies[0];
        let explain = |state: u8| {
            move |error: Error| {
                Error::analysis_failed(format!(
                    "the control's Ramsey with the target in {state}: {}; a ZZ near half the detunings' span, \
                     {:.2} MHz, or more needs wider detunings",
                    error.message,
                    span / 2e6
                ))
            }
        };
        let (zero, one) = (zero.map_err(explain(0))?, one.map_err(explain(1))?);
        let error = zero.error.zip(one.error).map(|(a, b)| a.hypot(b));
        couplings.push(Fit {
            value: one.value - zero.value,
            error,
        });
    }
    let attributes = &dataset.variables[&format!("y{control}")].attributes;
    let parking = (attributes.get(crate::session::COUPLER_STATE))
        .and_then(|record| record.get("parking_current"))
        .and_then(Value::as_f64)
        .unwrap_or(currents[currents.len() / 2]);
    let mut fits = Fits::new();
    fits.insert("zz_coupling".into(), get_at(currents, &couplings, parking));
    fits.insert(
        "zz_couplings[]".into(),
        Fit {
            value: couplings.len() as f64,
            error: None,
        },
    );
    for (index, coupling) in couplings.into_iter().enumerate() {
        fits.insert(format!("zz_couplings[{index}]"), coupling);
    }
    Ok(fits)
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
    Fit {
        value: fits[before].value + share * (fits[after].value - fits[before].value),
        error: fits[before]
            .error
            .zip(fits[after].error)
            .map(|(a, b)| a.max(b)),
    }
}
