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

//! `randomized_benchmarking`: the fidelity of a qubit's Cliffords, and of one gate interleaved with them.

use num_complex::Complex64;
use serde_json::Value;

use super::common::{get_number_or, get_numbers_or, get_variable};
use super::{Element, Node};
use crate::clifford::{self, Random};
use crate::config::DeviceConfig;
use crate::fit::discriminant::Sectors;
use crate::fit::least_squares::Fitted;
use crate::fit::models::decay;
use crate::fit::{Dataset, Fit};
use crate::state::{Record, get_value};
use crate::{Error, Fits};

/// tergite-tuner's seeds, lengths and shots.
const DEFAULT_SEEDS: f64 = 6.0;
const DEFAULT_LENGTHS: [f64; 5] = [0.0, 8.0, 32.0, 512.0, 1200.0];
const SHOTS: u32 = 500;
/// tergite-tuner's interleaved gate.
const DEFAULT_GATE: &str = "Y90";
/// tergite-tuner's name for a run with no gate interleaved.
const STANDARD: &str = "Standard";
/// The most seeds a node runs, each a run.
const MAX_SEEDS: f64 = 100.0;
/// The values of the three-state readout the analysis reads its shots with.
pub(super) const SECTORS: [&str; 5] = [
    "centroid_I",
    "centroid_Q",
    "omega_01",
    "omega_12",
    "omega_20",
];

pub const NODE: Node = Node {
    name: "randomized_benchmarking",
    program: include_str!("program.qasm"),
    sweeps: &["seeds", "interleaved_cliffords", "number_of_cliffords"],
    // A run of each length: a program holds the turns of one sequence, not of all.
    outer_sweeps: 3,
    outer_fields: &[],
    reads_from: &[
        (
            "clock_freqs:readout",
            "extended_clock_freqs:readout_3state_opt",
        ),
        ("measure:pulse_amp", "measure_3state_opt:pulse_amp"),
    ],
    depends_on: &["ro_amplitude_three_state_optimization"],
    needs: &[
        "clock_freqs:f01",
        "rxy:duration",
        "rxy:amp180",
        "extended_clock_freqs:readout_3state_opt",
        "measure_3state_opt:pulse_amp",
        "centroid_I",
        "centroid_Q",
        "omega_01",
        "omega_12",
        "omega_20",
    ],
    repetitions: SHOTS,
    keeps_shots: true,
    element: Element::Qubit,
    keeps_fields: &SECTORS,
    get_inputs: Some(get_inputs),
    settings: &["seeds", "number_of_cliffords", "interleave_gate"],
    get_points: get_sweeps,
    analyse,
    stored: &[("fidelity", "fidelity"), ("leakage", "leakage")],
};

/// `seeds` seeds from 0; -1, for no gate, and the Clifford of `interleave_gate`, unless it is `Standard`; and
/// the lengths `number_of_cliffords`.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let seeds = get_seeds(qubit, record, DEFAULT_SEEDS)?;
    let lengths = get_lengths(qubit, record, &DEFAULT_LENGTHS)?;
    let gate = match get_value(record, "interleave_gate") {
        None => DEFAULT_GATE,
        Some(Value::String(gate)) => gate.as_str(),
        Some(value) => {
            return Err(Error::invalid_input(format!(
                "{qubit} interleave_gate is {value}, not a gate's name"
            )));
        }
    };
    let mut interleaved = vec![-1.0];
    if gate != STANDARD {
        let Some((_, clifford)) = clifford::GATES.iter().find(|(name, _)| *name == gate) else {
            return Err(Error::invalid_input(format!(
                "{qubit} interleave_gate is {gate:?}: give {STANDARD} or one of {}",
                clifford::GATES.map(|(name, _)| name).join(", ")
            )));
        };
        interleaved.push(*clifford as f64);
    }
    Ok(vec![seeds, interleaved, lengths])
}

/// `seeds` seeds from 0, a whole number from 1 to 100, or `default`.
pub(super) fn get_seeds(qubit: &str, record: &Record, default: f64) -> Result<Vec<f64>, Error> {
    get_seeds_at(qubit, record, "seeds", default)
}

/// The seeds of a setting at a path: `seeds` of the qubit's, or `coupler:seeds` of its coupler's.
pub(super) fn get_seeds_at(
    qubit: &str,
    record: &Record,
    path: &str,
    default: f64,
) -> Result<Vec<f64>, Error> {
    let seeds = get_number_or(record, qubit, path, default)?;
    if !(1.0..=MAX_SEEDS).contains(&seeds) || seeds.fract() != 0.0 {
        return Err(Error::invalid_input(format!(
            "{qubit} {path} is {seeds}: give a whole number from 1 to {MAX_SEEDS}"
        )));
    }
    Ok((0..seeds as u32).map(f64::from).collect())
}

/// The lengths `number_of_cliffords`, at least 4 different whole numbers from 0, in rising order.
pub(super) fn get_lengths(
    qubit: &str,
    record: &Record,
    default: &[f64],
) -> Result<Vec<f64>, Error> {
    get_lengths_at(qubit, record, "number_of_cliffords", default)
}

/// The lengths of a setting at a path: `number_of_cliffords` of the qubit's, or
/// `coupler:number_of_cliffords` of its coupler's.
pub(super) fn get_lengths_at(
    qubit: &str,
    record: &Record,
    path: &str,
    default: &[f64],
) -> Result<Vec<f64>, Error> {
    let lengths = get_numbers_or(record, qubit, path, default)?;
    let is_whole = |length: &f64| *length >= 0.0 && length.fract() == 0.0 && *length <= 1e5;
    let is_rising = lengths.windows(2).all(|pair| pair[0] < pair[1]);
    if lengths.len() < 4 || !lengths.iter().all(is_whole) || !is_rising {
        return Err(Error::invalid_input(format!(
            "{qubit} {path} is {lengths:?}: give at least 4 whole numbers from 0 to 100,000, \
             rising"
        )));
    }
    Ok(lengths)
}

/// The turns of a run's sequence: of its length, of those drawn one after another from the run's seed, one
/// of each length, as tergite-tuner's.
fn get_inputs(
    qubit: &str,
    record: &Record,
    points: &[Vec<f64>],
) -> Result<Vec<(&'static str, Vec<f64>)>, Error> {
    let interleaved = (points[1][0] >= 0.0).then_some(points[1][0] as usize);
    let lengths = get_lengths(qubit, record, &DEFAULT_LENGTHS)?;
    Ok(get_sequence_inputs(
        points[0][0],
        interleaved,
        true,
        &lengths,
        &points[2],
    ))
}

/// The turns of the sequences of the lengths `played`, of those drawn one after another from `seed`, one of
/// each of `lengths`, and where each played length's begin and end: `rxy_thetas`, `rxy_phis`, `rxy_starts` and
/// `rxy_ends`.
pub(super) fn get_sequence_inputs(
    seed: f64,
    interleaved: Option<usize>,
    inverted: bool,
    lengths: &[f64],
    played: &[f64],
) -> Vec<(&'static str, Vec<f64>)> {
    let mut random = Random::new(seed as u64);
    let (mut thetas, mut phis, mut starts, mut ends) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for length in lengths {
        let sequence = clifford::get_sequence(*length as usize, interleaved, inverted, &mut random);
        if !played.contains(length) {
            continue;
        }
        starts.push(thetas.len() as f64);
        for (theta, phi) in sequence.into_iter().flat_map(clifford::get_turns) {
            thetas.push(theta);
            phis.push(phi);
        }
        ends.push(thetas.len() as f64);
    }
    vec![
        ("rxy_thetas", thetas),
        ("rxy_phis", phis),
        ("rxy_starts", starts),
        ("rxy_ends", ends),
    ]
}

pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    let (values, axes) = get_variable(dataset, qubit)?;
    let [seeds, interleaved, lengths, shots] = axes.as_slice() else {
        return Err(Error::invalid_input(format!(
            "y{qubit} is not over seeds, interleaved Cliffords, lengths and shots"
        )));
    };
    check_interleaved(interleaved, qubit)?;
    check_lengths(lengths, qubit)?;
    if (values.iter()).any(|value| !value.re.is_finite() || !value.im.is_finite()) {
        return Err(Error::analysis_failed(format!(
            "y{qubit} has a shot that is not finite"
        )));
    }
    let sectors = get_sectors(dataset, qubit)?;
    let (count, points) = (shots.len(), lengths.len());
    let shares = count_shares(values, &sectors, count, interleaved.len() * points);
    let total = (seeds.len() * count) as f64;
    let get_shares = |gate: usize, state: usize| -> Vec<f64> {
        (0..points)
            .map(|point| shares[gate * points + point][state] / total)
            .collect()
    };
    let found = fit_p(lengths, &get_shares(0, 0), qubit)?;
    let p = found.value;
    let fit = |value| Fit { value, error: None };
    let mut fits: Fits = [("p".to_string(), found)].into();
    let fidelity = if interleaved.len() == 2 {
        let found = fit_p(lengths, &get_shares(1, 0), qubit)?;
        let interleaved_p = found.value;
        fits.insert("interleaved_p".to_string(), found);
        1.0 - 0.5 * (1.0 - interleaved_p / p)
    } else {
        (1.0 + p) / 2.0
    };
    fits.insert("fidelity".to_string(), fit(fidelity));
    if let Some(leakage) = find_leakage(lengths, &get_shares(0, 1), total) {
        fits.insert("leakage".to_string(), fit(leakage));
    }
    Ok(fits)
}

/// Whether a dataset's lengths are at least 4 whole numbers from 0, rising: what a fit of the decay needs.
pub(super) fn check_lengths(lengths: &[f64], qubit: &str) -> Result<(), Error> {
    let is_whole = |length: &f64| *length >= 0.0 && length.fract() == 0.0;
    if lengths.len() < 4
        || !lengths.iter().all(is_whole)
        || !lengths.windows(2).all(|pair| pair[0] < pair[1])
    {
        return Err(Error::invalid_input(format!(
            "y{qubit} is over lengths {lengths:?}: a decay is fitted over at least 4 whole numbers from 0, rising"
        )));
    }
    Ok(())
}

/// A decay's `p`, if it is known to within `1 - p`: sequences that end before the decay does cannot tell its
/// end, the offset, from its rate, and a decay that is not one exponential, as a leaking qubit's, fits it
/// loosely.
pub(super) fn get_known_p(fitted: &Fitted, lengths: &[f64], qubit: &str) -> Result<Fit, Error> {
    let p = fitted.parameters["p"];
    let is_known = p.error.is_some_and(|error| error < 1.0 - p.value);
    if !is_known {
        let longest = lengths.iter().copied().fold(0.0, f64::max);
        let error = match p.error {
            Some(error) => format!("{error:.2e}"),
            None => "an unknown error".to_string(),
        };
        return Err(Error::analysis_failed(format!(
            "y{qubit} decays by p = {} ± {error}, not known to within 1 - p: sequences of up to {longest} \
             Cliffords may be too short, where about 2 / (1 - p), {:.0}, reach its end, or the decay not \
             one exponential",
            p.value,
            2.0 / (1.0 - p.value).max(1e-9)
        )));
    }
    Ok(p)
}

/// The three-state readout's boundaries the dataset keeps for `qubit`.
pub(super) fn get_sectors(dataset: &Dataset, qubit: &str) -> Result<Sectors, Error> {
    let attributes = &dataset.variables[&format!("y{qubit}")].attributes;
    let mut values = Vec::new();
    for field in SECTORS.iter() {
        let value = attributes.get(*field).and_then(Value::as_f64);
        let Some(value) = value.filter(|value| value.is_finite()) else {
            return Err(Error::invalid_input(format!(
                "y{qubit} keeps no {field}, which its shots are read with"
            )));
        };
        values.push(value);
    }
    if values[2] == values[3] || values[3] == values[4] || values[4] == values[2] {
        return Err(Error::invalid_input(format!(
            "y{qubit} keeps boundaries omega_01, omega_12 and omega_20 of {:?}: three states need three \
             different ones",
            &values[2..]
        )));
    }
    Ok(Sectors {
        centroid: Complex64::new(values[0], values[1]),
        omegas: [values[2], values[3], values[4]],
    })
}

/// That the interleaved Cliffords are -1, for none, then at most one gate's.
fn check_interleaved(interleaved: &[f64], qubit: &str) -> Result<(), Error> {
    let is_gate =
        |element: &f64| (clifford::GATES.iter()).any(|(_, gate)| *gate as f64 == *element);
    if interleaved.first() != Some(&-1.0)
        || interleaved.len() > 2
        || !interleaved[1..].iter().all(is_gate)
    {
        return Err(Error::invalid_input(format!(
            "y{qubit} is over interleaved Cliffords {interleaved:?}: give -1, for none, then at most one of \
             the gates' {:?}",
            clifford::GATES.map(|(_, element)| element)
        )));
    }
    Ok(())
}

/// How many shots read as 0 and as 2 at each of the `sequences`, a gate and a length, summed over the seeds;
/// `values` holds `count` shots of each sequence of each seed in turn.
fn count_shares(
    values: &[Complex64],
    sectors: &Sectors,
    count: usize,
    sequences: usize,
) -> Vec<[f64; 2]> {
    let mut shares = vec![[0.0; 2]; sequences];
    for (index, chunk) in values.chunks(count).enumerate() {
        let share = &mut shares[index % sequences];
        for shot in chunk {
            match sectors.get_state(*shot) {
                0 => share[0] += 1.0,
                2 => share[1] += 1.0,
                _ => {}
            }
        }
    }
    shares
}

/// A decay `A p^m + B` fitted to the shares over the lengths, from a guess of `A` and `p`.
fn fit_decay(lengths: &[f64], shares: &[f64], amplitude: f64, p: f64) -> Result<Fitted, Error> {
    decay::fit_power_decay_from(lengths, shares, amplitude, p, None)
        .map_err(|error| Error::analysis_failed(error.message))
}

/// The `p` of the decay of the share in 0, if it is well enough known.
fn fit_p(lengths: &[f64], shares: &[f64], qubit: &str) -> Result<Fit, Error> {
    get_known_p(&fit_decay(lengths, shares, 0.5, 0.95)?, lengths, qubit)
}

/// `1 - p` of the share in 2, fitted as a rise. Leakage is fitted only where that share rises by more than
/// three times its shot noise, of `total` shots: a qubit that does not leak has none to fit, and a decay
/// fitted to noise is any.
fn find_leakage(lengths: &[f64], leaked: &[f64], total: f64) -> Option<f64> {
    let (first, last) = (leaked[0], leaked[leaked.len() - 1]);
    let noise = (last * (1.0 - last) / total).sqrt();
    if last - first <= 3.0 * noise {
        return None;
    }
    let leaking = fit_decay(lengths, leaked, -0.5, 0.998).ok()?;
    let is_rising = leaking.parameters["amplitude"].value < 0.0;
    is_rising.then(|| 1.0 - leaking.parameters["p"].value)
}
