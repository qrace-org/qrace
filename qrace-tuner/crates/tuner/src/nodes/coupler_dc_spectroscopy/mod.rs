// This code is part of qrace.
//
// (C) Copyright Eleftherios Moschandreou 2023, 2024, 2025, 2026
// (C) Copyright Michele Faucci Giannelli 2024, 2025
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

use super::common::{
    get_attribute_number, get_attributes, get_coupler_attribute, get_coupler_attribute_number,
};
use super::coupler_spectroscopy::get_roles;
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::{Attributes, Dataset, Fit};
use crate::state::Record;
use crate::{Error, Fits};

use self::grid::fit_curve;
use self::pull::Pull;
use self::refine::Found;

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
    let elements = get_roles(dataset, coupler)?;
    let mut evidence = Evidence::default();
    for (element, role) in elements.iter().zip(["control", "target"]) {
        let attributes = get_attributes(dataset, element);
        add_qubit(&mut evidence, attributes, element, role)?;
    }
    let max_asymmetry = get_max_asymmetry(get_attributes(dataset, &elements[0]), coupler)?;
    let found = fit_curve(
        &evidence.crossings,
        &evidence.sweeps,
        &evidence.pulls,
        max_asymmetry,
    )?;
    Ok(get_curve_fits(&found))
}

/// What the coupler's spectroscopies found of its two qubits, which the curve is fitted through.
#[derive(Debug, Default)]
struct Evidence {
    crossings: Vec<Crossing>,
    sweeps: Vec<Sweep>,
    pulls: Vec<Pull>,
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

/// No points: the node does not measure.
fn get_no_points(_: &str, _: &Record, _: &DeviceConfig) -> Result<Vec<Vec<f64>>, Error> {
    Ok(Vec::new())
}

/// Adds what the attributes of one qubit of the coupler keep: its crossings, its resonator's, its pull and
/// its resonator's sweep.
fn add_qubit(
    evidence: &mut Evidence,
    attributes: &Attributes,
    element: &str,
    role: &str,
) -> Result<(), Error> {
    let qubit = get_kept_frequency(attributes, element, "clock_freqs:f01")?;
    let resonator = get_kept_frequency(attributes, element, "clock_freqs:readout")?;
    for current in get_currents(attributes, &format!("{role}_qubit_crossing_points")) {
        evidence.crossings.push(Crossing {
            current,
            levels: vec![qubit],
        });
    }
    let found = get_currents(attributes, &format!("{role}_resonator_crossing_points"));
    for current in &found {
        evidence.crossings.push(Crossing {
            current: *current,
            levels: vec![resonator, qubit],
        });
    }
    if let Some(pull) = get_pull(attributes, role) {
        evidence.pulls.push(pull);
    }
    if let [first, last, step] = get_list(attributes, "resonator_sweep_currents")[..] {
        evidence.sweeps.push(Sweep {
            levels: [resonator, qubit],
            found,
            range: [first / MA, last / MA],
            step: step / MA,
        });
    }
    Ok(())
}

/// A frequency of the qubit's, in GHz, which its dataset keeps.
fn get_kept_frequency(attributes: &Attributes, element: &str, field: &str) -> Result<f64, Error> {
    match get_attribute_number(attributes, field) {
        Some(frequency) => Ok(frequency / GHZ),
        None => Err(Error::invalid_input(format!("y{element} keeps no {field}"))),
    }
}

/// A list of currents of the coupler's record, in mA.
fn get_currents(attributes: &Attributes, field: &str) -> Vec<f64> {
    (get_list(attributes, field).iter())
        .map(|current| current / MA)
        .collect()
}

/// The qubit's frequencies over the currents, if the coupler's record has them.
fn get_pull(attributes: &Attributes, role: &str) -> Option<Pull> {
    let currents = get_list(attributes, &format!("{role}_qubit_currents"));
    let frequencies = get_list(attributes, &format!("{role}_qubit_frequencies"));
    let field = format!("{role}_qubit_frequency_step");
    let step = match get_coupler_attribute_number(attributes, &field) {
        Some(step) if step / GHZ > 0.0 => step / GHZ,
        _ => PULL_STEP,
    };
    let mut pull = Pull {
        currents: Vec::new(),
        frequencies: Vec::new(),
        step,
    };
    for (current, frequency) in currents.iter().zip(&frequencies) {
        pull.currents.push(current / MA);
        pull.frequencies.push(frequency / GHZ);
    }
    if pull.currents.is_empty() {
        return None;
    }
    Some(pull)
}

/// A list of numbers of the coupler's record, empty if it has none.
fn get_list(attributes: &Attributes, field: &str) -> Vec<f64> {
    let Some(Value::Array(values)) = get_coupler_attribute(attributes, field) else {
        return Vec::new();
    };
    values.iter().filter_map(Value::as_f64).collect()
}

/// The coupler's `max_asymmetry`, or [`MAX_ASYMMETRY`].
fn get_max_asymmetry(attributes: &Attributes, coupler: &str) -> Result<f64, Error> {
    let Some(value) = get_coupler_attribute(attributes, "max_asymmetry") else {
        return Ok(MAX_ASYMMETRY);
    };
    match value.as_f64() {
        Some(asymmetry) if (0.0..1.0).contains(&asymmetry) => Ok(asymmetry),
        _ => Err(Error::invalid_input(format!(
            "{coupler} max_asymmetry is {value}: give one from 0 to below 1"
        ))),
    }
}

/// The curve's fits, back in hertz and amperes.
fn get_curve_fits(found: &Found) -> Fits {
    let (curve, errors) = (found.curve, found.errors);
    let fit = |value: f64, error: f64, scale: f64| Fit {
        value: value * scale,
        error: Some(error * scale),
    };
    let fmax = fit(
        curve.top - curve.offset,
        errors.top.hypot(errors.offset),
        GHZ,
    );
    [
        ("fmax".to_string(), fmax),
        ("Ic".to_string(), fit(curve.centre, errors.centre, MA)),
        ("I0".to_string(), fit(curve.period, errors.period, MA)),
        ("offset".to_string(), fit(curve.offset, errors.offset, GHZ)),
        (
            "asymmetry".to_string(),
            fit(curve.asymmetry, errors.asymmetry, 1.0),
        ),
    ]
    .into()
}
