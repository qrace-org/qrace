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
// Modified from tergite_autocalibration/lib/nodes/coupler/spectroscopy of tergite-autocalibration.

//! `coupler_dc_spectroscopy`: the coupler's SQUID curve, `f = fmax · sqrt(|cos(π (I - Ic) / I0)|) + offset`,
//! tergite-autocalibration's model, fitted through where the coupler crosses its qubits and their
//! resonators, each at the frequency it crosses. tergite-autocalibration measures its own sweep of both; this
//! node fits the crossings the coupler's spectroscopy nodes stored, which its sweep would find.
//!
//! A qubit's crossing is at the qubit's frequency. A crossing the resonator's sweep finds may be the
//! resonator's own, or its qubit's, which moves the resonator through their dispersive shift:
//! tergite-autocalibration takes each for the resonator's. Here each is taken at whichever of the two the
//! curve passes, and the curve is the one that crosses where each sweep found a crossing and nowhere else in
//! it, as tergite-autocalibration's sweep would show. A curve the crossings do not single out, or that leaves
//! a crossing unexplained, is not stored.

mod curve;
mod grid;
mod pull;
mod refine;
#[cfg(test)]
mod tests;

use serde_json::Value;

use super::coupler_spectroscopy::get_roles;
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::{Dataset, Fit};
use crate::state::Record;
use crate::{Error, Fits};

use self::grid::fit_curve;
use self::pull::Pull;

/// The fit's units, so that its numbers are of a size: GHz and mA.
const GHZ: f64 = 1e9;
const MA: f64 = 1e-3;
/// The most a crossing's miss counts, in steps of the sweep squared, so that one crossing does not outweigh
/// the rest; a crossing the curve has within the sweep where the sweep found none counts as much.
const CAP: f64 = 16.0;
/// The offsets the grid tries, in GHz: a coupler's, less its charging energy, which for a transmon is from 0
/// to a few hundred MHz. Where the crossings do not fix it, the curve is fitted at each, and their spread is
/// part of its errors.
const OFFSETS: [f64; 3] = [0.0, -0.15, -0.3];
/// The highest top a coupler has, in GHz: a curve above it is not one.
const MAX_TOP: f64 = 12.0;
/// How well a qubit's peak is known, in GHz, where its record keeps no step: about tergite-tuner's step of
/// its spectroscopy, 6 MHz over 71.
const PULL_STEP: f64 = 1e-4;
/// The most a qubit's peak may be off the fitted pull, in steps of its spectroscopy, to be taken for its own branch: a
/// peak further off, near a crossing, is the coupler's.
const PULL_OUTLIER: f64 = 10.0;
/// The fewest peaks of a qubit for its pull to be fitted, of the qubits for the pulls to count, and the
/// fewest crossings with them.
const MIN_PEAKS: usize = 4;
/// `max_asymmetry` by default: of a SQUID designed of equal junctions, which fabrication leaves within a few
/// percent of each other.
const MAX_ASYMMETRY: f64 = 0.2;

pub const NODE: Node = Node {
    name: "coupler_dc_spectroscopy",
    program: "",
    sweeps: &[],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    // The resonators' crossings, of the coupler with themselves or their qubits, and the qubits' crossings
    // and frequencies over the currents, which the coupler pulls: tergite-autocalibration's measures both.
    depends_on: &["qubit_spectroscopy_vs_current"],
    needs: &["clock_freqs:f01", "clock_freqs:readout"],
    repetitions: 1,
    keeps_shots: false,
    element: Element::CouplerFit,
    keeps_fields: &["clock_freqs:f01", "clock_freqs:readout"],
    get_inputs: None,
    settings: &["max_asymmetry"],
    get_points: get_no_points,
    analyse,
    stored: &[
        ("fmax", "fmax"),
        ("Ic", "Ic"),
        ("I0", "I0"),
        ("offset", "offset"),
        ("asymmetry", "asymmetry"),
    ],
};

/// The coupler's curve, from the crossings its dataset's qubits keep in their attributes.
pub fn analyse(dataset: &Dataset, coupler: &str) -> Result<Fits, Error> {
    let roles = get_roles(dataset, coupler)?;
    let mut crossings = Vec::new();
    let mut sweeps = Vec::new();
    let mut pulls = Vec::new();
    for (element, role) in roles.iter().zip(["control", "target"]) {
        let attributes = &dataset.variables[&format!("y{element}")].attributes;
        let get = |field: &str| {
            (attributes.get(field))
                .and_then(Value::as_f64)
                .ok_or_else(|| Error::invalid_input(format!("y{element} keeps no {field}")))
        };
        let (qubit, resonator) = (
            get("clock_freqs:f01")? / GHZ,
            get("clock_freqs:readout")? / GHZ,
        );
        let get_list = |field: &str| -> Vec<f64> {
            (attributes.get(crate::session::COUPLER_STATE))
                .and_then(|record| record.get(field))
                .and_then(Value::as_array)
                .map(|values| values.iter().filter_map(Value::as_f64).collect())
                .unwrap_or_default()
        };
        for current in get_list(&format!("{role}_qubit_crossing_points")) {
            crossings.push(Crossing {
                current: current / MA,
                levels: vec![qubit],
            });
        }
        let found: Vec<f64> = get_list(&format!("{role}_resonator_crossing_points"))
            .iter()
            .map(|current| current / MA)
            .collect();
        for current in &found {
            crossings.push(Crossing {
                current: *current,
                levels: vec![resonator, qubit],
            });
        }
        let pulled = (get_list(&format!("{role}_qubit_currents")).iter())
            .zip(get_list(&format!("{role}_qubit_frequencies")))
            .map(|(current, frequency)| (current / MA, frequency / GHZ))
            .collect::<Vec<(f64, f64)>>();
        if !pulled.is_empty() {
            let (currents, frequencies) = pulled.into_iter().unzip();
            let step = (attributes.get(crate::session::COUPLER_STATE))
                .and_then(|record| record.get(format!("{role}_qubit_frequency_step")))
                .and_then(Value::as_f64)
                .map(|step| step / GHZ)
                .filter(|step| *step > 0.0)
                .unwrap_or(PULL_STEP);
            pulls.push(Pull {
                currents,
                frequencies,
                step,
            });
        }
        if let [first, last, step] = get_list("resonator_sweep_currents")[..] {
            sweeps.push(Sweep {
                levels: [resonator, qubit],
                found,
                range: [first / MA, last / MA],
                step: step / MA,
            });
        }
    }
    let attributes = &dataset.variables[&format!("y{}", roles[0])].attributes;
    let max_asymmetry = (attributes.get(crate::session::COUPLER_STATE))
        .and_then(|record| record.get("max_asymmetry"))
        .map(|value| {
            value
                .as_f64()
                .filter(|value| (0.0..1.0).contains(value))
                .ok_or_else(|| {
                    Error::invalid_input(format!(
                        "{coupler} max_asymmetry is {value}: give one from 0 to below 1"
                    ))
                })
        })
        .transpose()?
        .unwrap_or(MAX_ASYMMETRY);
    let found = fit_curve(&crossings, &sweeps, &pulls, max_asymmetry)?;
    let (curve, errors) = (found.curve, found.errors);
    let fit = |value: f64, error: f64, scale: f64| Fit {
        value: value * scale,
        error: Some(error * scale),
    };
    Ok([
        (
            "fmax".to_string(),
            fit(
                curve.top - curve.offset,
                errors.top.hypot(errors.offset),
                GHZ,
            ),
        ),
        ("Ic".to_string(), fit(curve.centre, errors.centre, MA)),
        ("I0".to_string(), fit(curve.period, errors.period, MA)),
        ("offset".to_string(), fit(curve.offset, errors.offset, GHZ)),
        (
            "asymmetry".to_string(),
            fit(curve.asymmetry, errors.asymmetry, 1.0),
        ),
    ]
    .into())
}

fn get_no_points(_: &str, _: &Record, _: &DeviceConfig) -> Result<Vec<Vec<f64>>, Error> {
    Ok(Vec::new())
}

/// A crossing: its current, in mA, and the levels it may be at, in GHz.
#[derive(Debug, Clone)]
struct Crossing {
    current: f64,
    levels: Vec<f64>,
}

/// A resonator's sweep: the levels whose crossings move the resonator, its own and its qubit's, in GHz; the
/// crossings it found; and its currents and step, in mA.
#[derive(Debug, Clone)]
struct Sweep {
    levels: [f64; 2],
    found: Vec<f64>,
    range: [f64; 2],
    step: f64,
}
