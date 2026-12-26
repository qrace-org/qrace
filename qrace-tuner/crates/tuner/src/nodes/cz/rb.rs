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
// Modified from tergite_tuner/lib/nodes/coupler/tqg_randomized_benchmarking of tergite-tuner.

//! `cz_rb`: two-qubit randomized benchmarking of a coupler's CZ, its sequences of two-qubit Cliffords with
//! and without the CZ after each.

use num_complex::Complex64;
use serde_json::Value;

use super::super::common::{get_fit_without_error, get_variable};
use super::super::coupler_spectroscopy::get_roles;
use super::super::randomized_benchmarking::{
    SECTORS, check_lengths, get_interleaved, get_known_p, get_lengths_at, get_sectors, get_seeds_at,
};
use super::super::{Element, Node};
use super::{NEEDS, READS_FROM, get_parking_current};
use crate::clifford::{self, Random};
use crate::config::DeviceConfig;
use crate::fit::discriminant::Sectors;
use crate::fit::models::decay;
use crate::fit::{Dataset, Fit};
use crate::state::{Record, get_value};
use crate::two_qubit_clifford::{self, Step};
use crate::{Error, Fits};

/// tergite-tuner's seeds, lengths and shots.
const DEFAULT_SEEDS: f64 = 7.0;
const DEFAULT_LENGTHS: [f64; 10] = [0.0, 1.0, 2.0, 3.0, 4.0, 8.0, 16.0, 32.0, 48.0, 64.0];
const SHOTS: u32 = 500;
/// Where the fit of a decay starts its amplitude and its `p`.
const AMPLITUDE_GUESS: f64 = 0.75;
const P_GUESS: f64 = 0.95;

pub const CZ_RB: Node = Node {
    name: "cz_rb",
    program: include_str!("rb.qasm"),
    sweeps: &["seeds", "interleaved_cliffords", "number_of_cliffords"],
    // A run of each sequence: a program holds the turns of one, not of all.
    outer_sweeps: 3,
    outer_fields: &[],
    reads_from: &READS_FROM,
    depends_on: &["cz_local_phases"],
    needs: &NEEDS,
    repetitions: SHOTS,
    keeps_shots: true,
    element: Element::Coupler {
        get_currents: get_parking_current,
        search: None,
    },
    keeps_fields: &SECTORS,
    get_inputs: Some(get_inputs),
    settings: &["seeds", "number_of_cliffords"],
    get_points: get_sweeps,
    analyse,
    stored: &[("cz_fidelity", "cz_fidelity")],
};

/// The seeds, the sequences without the CZ and with it after each Clifford, and the lengths.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    Ok(vec![
        get_seeds_at(qubit, record, "coupler:seeds", DEFAULT_SEEDS)?,
        vec![-1.0, two_qubit_clifford::get_cz() as f64],
        get_lengths_at(
            qubit,
            record,
            "coupler:number_of_cliffords",
            &DEFAULT_LENGTHS,
        )?,
    ])
}

/// The qubit's part of the run's sequence: its turns, and the steps' kinds and ends. Each qubit of the
/// coupler draws the same sequence, from the run's seed, and plays its own turns of each step.
fn get_inputs(
    qubit: &str,
    record: &Record,
    points: &[Vec<f64>],
) -> Result<Vec<(&'static str, Vec<f64>)>, Error> {
    let is_control = matches!(
        get_value(record, "coupler:control_qubit"),
        Some(Value::String(control)) if control == qubit
    );
    let interleaved = get_interleaved(points[1][0]);
    let lengths = get_lengths_at(
        qubit,
        record,
        "coupler:number_of_cliffords",
        &DEFAULT_LENGTHS,
    )?;
    let mut random = Random::new(points[0][0] as u64);
    let (mut thetas, mut phis, mut ends, mut kinds) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for length in lengths {
        let sequence =
            two_qubit_clifford::get_sequence(length as usize, interleaved, true, &mut random);
        if length != points[2][0] {
            continue;
        }
        for element in sequence {
            for step in two_qubit_clifford::get_steps(element) {
                match *step {
                    Step::Local(first, second) => {
                        let own = if is_control { first } else { second };
                        for (theta, phi) in clifford::get_turns(own) {
                            thetas.push(theta);
                            phis.push(phi);
                        }
                        kinds.push(0.0);
                    }
                    Step::Cz => kinds.push(1.0),
                }
                ends.push(thetas.len() as f64);
            }
        }
    }
    Ok(vec![
        ("rxy_thetas", thetas),
        ("rxy_phis", phis),
        ("step_ends", ends),
        ("step_kinds", kinds),
    ])
}

/// `cz_fidelity`, from how much faster the sequences decay with the CZ interleaved; `p` and `interleaved_p`,
/// their decays.
pub fn analyse(dataset: &Dataset, coupler: &str) -> Result<Fits, Error> {
    let [control, target] = get_roles(dataset, coupler)?;
    let (control_values, axes) = get_variable(dataset, &control)?;
    let (target_values, target_axes) = get_variable(dataset, &target)?;
    let [currents, seeds, interleaved, lengths, shots] = axes.as_slice() else {
        return Err(Error::invalid_input(format!(
            "y{control} is not over a current, seeds, sequences, lengths and shots"
        )));
    };
    if axes != target_axes {
        return Err(Error::invalid_input(format!(
            "y{control} and y{target} are not over the same points"
        )));
    }
    if currents.len() != 1 || interleaved.len() != 2 || interleaved[0] != -1.0 {
        return Err(Error::invalid_input(format!(
            "y{control} is over {} currents and sequences {interleaved:?}: give one current, and -1, for none \
             interleaved, then the CZ",
            currents.len()
        )));
    }
    check_lengths(lengths, &control)?;
    let mut values = control_values.iter().chain(target_values.iter());
    if !values.all(|value| value.is_finite()) {
        return Err(Error::analysis_failed(format!(
            "{coupler}'s qubits have a shot that is not finite"
        )));
    }
    let sectors = [
        get_sectors(dataset, &control)?,
        get_sectors(dataset, &target)?,
    ];
    let (count, points) = (shots.len(), lengths.len());
    // The shares of both in 0 at each length, without the CZ and then with it, over the seeds.
    let mut shares = vec![0.0; 2 * points];
    for (index, (control, target)) in (control_values.chunks(count))
        .zip(target_values.chunks(count))
        .enumerate()
    {
        let both = count_both_ground(control, target, &sectors);
        shares[index % (2 * points)] += both as f64 / (count * seeds.len()) as f64;
    }
    let p = fit_decay(lengths, &shares[..points], coupler, &control)?;
    let interleaved_p = fit_decay(lengths, &shares[points..], coupler, &control)?;
    let fidelity = 0.25 + 0.75 * interleaved_p.value / p.value;
    Ok([
        ("p".to_string(), p),
        ("interleaved_p".to_string(), interleaved_p),
        ("cz_fidelity".to_string(), get_fit_without_error(fidelity)),
    ]
    .into())
}

/// How many shots read both qubits in 0, each by its own boundaries.
fn count_both_ground(control: &[Complex64], target: &[Complex64], sectors: &[Sectors; 2]) -> usize {
    (control.iter().zip(target))
        .filter(|(control, target)| {
            sectors[0].get_state(**control) == 0 && sectors[1].get_state(**target) == 0
        })
        .count()
}

/// The `p` of a decay `A p^m + B` fitted to the shares over the lengths, if it is well enough known.
fn fit_decay(lengths: &[f64], shares: &[f64], coupler: &str, control: &str) -> Result<Fit, Error> {
    let fitted = decay::fit_power_decay_from(lengths, shares, AMPLITUDE_GUESS, P_GUESS, None)
        .map_err(|error| Error::analysis_failed(format!("{coupler}: {}", error.message)))?;
    get_known_p(&fitted, lengths, control)
}

#[cfg(test)]
mod tests {
    //! What `cz_rb` sweeps.

    use serde_json::json;

    use super::*;

    #[test]
    fn the_seeds_and_lengths_are_the_coupler_s() {
        let record = |coupler: serde_json::Value| {
            json!({"coupler": coupler, "seeds": 3, "number_of_cliffords": [0, 1, 2, 3, 5]})
                .as_object()
                .unwrap()
                .clone()
        };
        let device = DeviceConfig::default();

        let set = record(json!({"seeds": 1, "number_of_cliffords": [0, 1, 2, 4]}));
        let sweeps = get_sweeps("q0", &set, &device).unwrap();
        assert_eq!(sweeps[0], [0.0]);
        assert_eq!(sweeps[2], [0.0, 1.0, 2.0, 4.0]);

        // The qubit's own settings are another node's: the coupler's defaults are tergite-tuner's.
        let unset = record(json!({}));
        let sweeps = get_sweeps("q0", &unset, &device).unwrap();
        assert_eq!(sweeps[0].len(), 7);
        assert_eq!(sweeps[2], DEFAULT_LENGTHS);
    }
}
