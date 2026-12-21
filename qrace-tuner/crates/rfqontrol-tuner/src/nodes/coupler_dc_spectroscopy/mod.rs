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
//! tergite-autocalibration takes each for the resonator's. Each is taken here for whichever of the two the
//! curve fits best.

use serde_json::Value;

use super::coupler_spectroscopy::get_roles;
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::least_squares::{self, Parameter};
use crate::fit::{Dataset, Fit};
use crate::state::Record;
use crate::{Error, Fits};

/// The fit's units, so that its numbers are of a size: GHz and mA.
const GHZ: f64 = 1e9;
const MA: f64 = 1e-3;
/// The grid the fit starts from: tops over three times the crossings' spread, and periods from a quarter of
/// it to 40 times.
const TOPS: usize = 121;
const PERIODS: usize = 80;
/// The most crossings of resonators whose frequency the fit chooses, so that it tries at most 2^8 choices.
const MAX_CHOICES: usize = 8;
/// The most charging energy of a coupler, in GHz: a transmon's is a few hundred MHz.
const MAX_CHARGING: f64 = 0.5;

pub const NODE: Node = Node {
    name: "coupler_dc_spectroscopy",
    program: "",
    sweeps: &[],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    // The resonators' crossings, of the coupler with themselves or their qubits; those of the qubits'
    // spectroscopy too, where it ran: it fails where the coupling pushes a qubit out of its span.
    depends_on: &["resonator_spectroscopy_vs_current"],
    needs: &["clock_freqs:f01", "clock_freqs:readout"],
    repetitions: 1,
    keeps_shots: false,
    element: Element::CouplerFit,
    keeps_fields: &["clock_freqs:f01", "clock_freqs:readout"],
    get_inputs: None,
    settings: &[],
    get_points: get_no_points,
    analyse,
    stored: &[
        ("fmax", "fmax"),
        ("Ic", "Ic"),
        ("I0", "I0"),
        ("offset", "offset"),
    ],
};

fn get_no_points(_: &str, _: &Record, _: &DeviceConfig) -> Result<Vec<Vec<f64>>, Error> {
    Ok(Vec::new())
}

/// A crossing: its current, and the frequencies it may be at, the first the likeliest.
struct Crossing {
    current: f64,
    frequencies: Vec<f64>,
}

/// A qubit and its resonator, which the coupler may cross, and where the resonator's sweep found crossings.
struct Side {
    qubit: f64,
    resonator: f64,
    found: Vec<f64>,
}

/// The coupler's curve, from the crossings its dataset's qubits keep in their attributes.
pub fn analyse(dataset: &Dataset, coupler: &str) -> Result<Fits, Error> {
    let roles = get_roles(dataset, coupler)?;
    let mut crossings = Vec::new();
    let mut sides = Vec::new();
    let mut swept = None;
    for (element, role) in roles.iter().zip(["control", "target"]) {
        let attributes = &dataset.variables[&format!("y{element}")].attributes;
        let get = |field: &str| {
            (attributes.get(field))
                .and_then(Value::as_f64)
                .ok_or_else(|| Error::invalid_input(format!("y{element} keeps no {field}")))
        };
        let (qubit, resonator) = (get("clock_freqs:f01")?, get("clock_freqs:readout")?);
        let get_list = |field: &str| -> Vec<f64> {
            (attributes.get(crate::session::COUPLER_STATE))
                .and_then(|record| record.get(field))
                .and_then(Value::as_array)
                .map(|values| values.iter().filter_map(Value::as_f64).collect())
                .unwrap_or_default()
        };
        for current in get_list(&format!("{role}_qubit_crossing_points")) {
            crossings.push(Crossing {
                current,
                frequencies: vec![qubit],
            });
        }
        let found = get_list(&format!("{role}_resonator_crossing_points"));
        for current in &found {
            crossings.push(Crossing {
                current: *current,
                frequencies: vec![resonator, qubit],
            });
        }
        if let [low, high] = get_list("resonator_sweep_currents")[..] {
            swept = Some([low / MA, high / MA]);
        }
        sides.push(Side {
            qubit: qubit / GHZ,
            resonator: resonator / GHZ,
            found: found.iter().map(|current| current / MA).collect(),
        });
    }
    let curve = fit_curve(&crossings, &sides, swept)?;
    let fit = |name: &str, scale: f64| {
        let fit = curve.parameters[name];
        (
            name.to_string(),
            Fit {
                value: fit.value * scale,
                error: fit.error.map(|error| error * scale),
            },
        )
    };
    Ok([
        fit("fmax", GHZ),
        fit("Ic", MA),
        fit("I0", MA),
        fit("offset", GHZ),
    ]
    .into())
}

/// The shape of the curve at `current`, its top 1, in mA.
fn get_shape(current: f64, top: f64, period: f64) -> f64 {
    (std::f64::consts::PI * (current - top) / period)
        .cos()
        .abs()
        .sqrt()
}

/// The curve through `points`, in mA and GHz, of a top and a period, with no offset: its scale by linear
/// least squares, and the sum of the squared residuals. None where the scale is not positive.
fn fit_scale(points: &[(f64, f64)], top: f64, period: f64) -> Option<(f64, f64)> {
    let shapes: Vec<f64> = (points.iter())
        .map(|(current, _)| get_shape(*current, top, period))
        .collect();
    let sum_ss = shapes.iter().map(|s| s * s).sum::<f64>();
    let sum_sf = (shapes.iter().zip(points))
        .map(|(s, (_, f))| s * f)
        .sum::<f64>();
    let scale = sum_sf / sum_ss;
    if scale.is_nan() || scale <= 0.0 {
        return None;
    }
    let total = (shapes.iter().zip(points))
        .map(|(s, (_, f))| (scale * s - f).powi(2))
        .sum();
    Some((scale, total))
}

/// Where the curve, `[scale, top, period]` in GHz and mA, crosses `level` within `swept`.
fn get_crossings_within(curve: [f64; 3], level: f64, swept: [f64; 2]) -> Vec<f64> {
    let [scale, top, period] = curve;
    let cosine = (level / scale).powi(2);
    if cosine > 1.0 {
        return Vec::new();
    }
    // |cos(π (I - top) / period)| is the cosine half a period apart on either side of each top.
    let distance = cosine.acos() / std::f64::consts::PI * period;
    let first = ((swept[0] - top) / period).floor() as i64 - 1;
    let last = ((swept[1] - top) / period).ceil() as i64 + 1;
    (first..=last)
        .flat_map(|turn| {
            let centre = top + turn as f64 * period;
            [centre - distance, centre + distance]
        })
        .filter(|current| (swept[0]..=swept[1]).contains(current))
        .collect()
}

/// How many crossings the curve has, of each qubit and resonator within the resonators' sweep, that the
/// resonator's sweep did not find within a 20th of a period: a resonator jumps where the coupler crosses it
/// and where it crosses its qubit.
fn count_unseen(sides: &[Side], swept: Option<[f64; 2]>, curve: [f64; 3]) -> usize {
    let Some(swept) = swept else {
        return 0;
    };
    let tolerance = curve[2] / 20.0;
    (sides.iter())
        .flat_map(|side| {
            [side.qubit, side.resonator]
                .into_iter()
                .flat_map(move |level| get_crossings_within(curve, level, swept))
                .filter(|crossing| {
                    !(side.found.iter()).any(|found| (found - crossing).abs() <= tolerance)
                })
        })
        .count()
}

/// The best curve through the crossings, each at whichever of its frequencies fits best: of a grid of tops
/// and periods, the curve with the fewest crossings the resonators' sweep would have found and did not, and
/// of those the least squares; then fitted in full. The offset is a transmon's, less its charging energy:
/// from [`MAX_CHARGING`] below 0 to 0. With crossings at fewer than three frequencies, it is not known from
/// the scale and the period, and is taken as 0, tergite-autocalibration's first guess.
fn fit_curve(
    crossings: &[Crossing],
    sides: &[Side],
    swept: Option<[f64; 2]>,
) -> Result<least_squares::Fitted, Error> {
    let choices: Vec<usize> = (0..crossings.len())
        .filter(|index| crossings[*index].frequencies.len() > 1)
        .collect();
    if choices.len() > MAX_CHOICES {
        return Err(Error::analysis_failed(format!(
            "{} crossings of resonators: at most {MAX_CHOICES} are fitted",
            choices.len()
        )));
    }
    let currents: Vec<f64> = (crossings.iter())
        .map(|crossing| crossing.current / MA)
        .collect();
    let (lowest, highest) = (currents.iter()).fold(
        (f64::INFINITY, f64::NEG_INFINITY),
        |(low, high), current| (low.min(*current), high.max(*current)),
    );
    let spread = highest - lowest;
    if crossings.len() < 4 || spread <= 0.0 {
        return Err(Error::analysis_failed(format!(
            "{} crossings found: the coupler's curve needs at least 4, at two currents or more",
            crossings.len()
        )));
    }
    // The best choice's key, its points, and its curve's scale, top and period.
    type Choice = ((usize, f64), Vec<(f64, f64)>, [f64; 3]);
    let mut best: Option<Choice> = None;
    for choice in 0..1usize << choices.len() {
        let points: Vec<(f64, f64)> = (crossings.iter().enumerate())
            .map(|(index, crossing)| {
                let picked = match choices.iter().position(|chosen| *chosen == index) {
                    Some(bit) => (choice >> bit) & 1,
                    None => 0,
                };
                (crossing.current / MA, crossing.frequencies[picked] / GHZ)
            })
            .collect();
        let mut least: Option<(f64, [f64; 3])> = None;
        for top in 0..TOPS {
            let top = lowest - spread + 3.0 * spread * top as f64 / (TOPS - 1) as f64;
            for period in 0..PERIODS {
                let period = spread / 4.0 * 160f64.powf(period as f64 / (PERIODS - 1) as f64);
                let Some((scale, total)) = fit_scale(&points, top, period) else {
                    continue;
                };
                if least.is_none_or(|(smallest, _)| total < smallest) {
                    least = Some((total, [scale, top, period]));
                }
            }
        }
        let Some((total, curve)) = least else {
            continue;
        };
        let key = (count_unseen(sides, swept, curve), total);
        if best.as_ref().is_none_or(|(smallest, ..)| key < *smallest) {
            best = Some((key, points, curve));
        }
    }
    let Some((_, points, [scale, top, period])) = best else {
        return Err(Error::analysis_failed(
            "the coupler's curve does not fit its crossings",
        ));
    };
    let mut levels: Vec<f64> = points.iter().map(|(_, frequency)| *frequency).collect();
    levels.sort_by(f64::total_cmp);
    levels.dedup();
    let mut parameters = vec![
        Parameter::bounded("fmax", scale, 0.0, f64::INFINITY),
        Parameter::new("Ic", top),
        Parameter::bounded("I0", period, 0.0, f64::INFINITY),
        Parameter::bounded("offset", 0.0, -MAX_CHARGING, 0.0),
    ];
    parameters[3].vary = levels.len() >= 3 && points.len() >= 5;
    let mut fitted = least_squares::fit(&parameters, |values| {
        (points.iter())
            .map(|(current, frequency)| {
                values[0] * get_shape(*current, values[1], values[2]) + values[3] - frequency
            })
            .collect()
    })
    .map_err(|error| Error::analysis_failed(error.message))?;
    // A top is one of many, a period apart: the one nearest the crossings' middle.
    let period = fitted.parameters["I0"].value;
    let top = &mut fitted
        .parameters
        .get_mut("Ic")
        .expect("a fitted parameter")
        .value;
    let middle = (lowest + highest) / 2.0;
    *top -= ((*top - middle) / period).round() * period;
    Ok(fitted)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The crossings of a curve with levels, each a 4000th of the range apart.
    fn get_crossings_of(curve: [f64; 4], levels: &[f64], range: [f64; 2]) -> Vec<f64> {
        let [fmax, top, period, offset] = curve;
        let at = |current: f64| fmax * get_shape(current, top, period) + offset;
        let mut crossings = Vec::new();
        for level in levels {
            for step in 0..4000 {
                let current = range[0] + (range[1] - range[0]) * step as f64 / 4000.0;
                let next = current + (range[1] - range[0]) / 4000.0;
                if (at(current) > *level) != (at(next) > *level) {
                    crossings.push((current + next) / 2.0);
                }
            }
        }
        crossings
    }

    /// A coupler that crosses two qubits and two resonators, each on both sides of its top, as tergite_v8a's,
    /// gives its curve back.
    #[test]
    fn the_crossings_of_qubits_and_resonators_give_the_curve() {
        let curve = [7.375, -0.833, 3.333, -0.075];
        let (qubits, resonators) = ([5.0655, 4.6362], [7.0805, 6.8323]);
        let mut crossings = Vec::new();
        for (qubit, resonator) in qubits.iter().zip(&resonators) {
            for current in get_crossings_of(curve, &[*qubit], [-2.5, 0.8]) {
                crossings.push(Crossing {
                    current: current * MA,
                    frequencies: vec![qubit * GHZ],
                });
            }
            for current in get_crossings_of(curve, &[*resonator], [-2.5, 0.8]) {
                crossings.push(Crossing {
                    current: current * MA,
                    frequencies: vec![resonator * GHZ, qubit * GHZ],
                });
            }
        }

        let fitted = fit_curve(&crossings, &[], None).unwrap();

        // Crossings fix the top, fmax + offset, the current at it and the period; fmax and the offset apart
        // only within their errors.
        let get = |name: &str| fitted.parameters[name];
        let top = get("fmax").value + get("offset").value;
        assert!((top - (curve[0] + curve[3])).abs() < 0.01, "top {top}");
        assert!((get("Ic").value - curve[1]).abs() < 0.01, "{:?}", get("Ic"));
        assert!((get("I0").value - curve[2]).abs() < 0.05, "{:?}", get("I0"));
        for (name, truth) in [("fmax", curve[0]), ("offset", curve[3])] {
            let fit = get(name);
            let error = fit.error.expect("an error");
            assert!(
                (fit.value - truth).abs() < 2.0 * error,
                "{name} {fit:?} against {truth}"
            );
        }
    }

    /// A resonator's crossings where its qubit is crossed, as a coupler below its resonators gives, are taken
    /// for the qubit's.
    #[test]
    fn a_resonator_crossing_where_its_qubit_is_crossed_is_the_qubit_s() {
        let curve = [6.31, -0.667, 6.667, -0.11];
        let qubits = [5.1, 4.8];
        let mut crossings = Vec::new();
        for qubit in qubits {
            for current in get_crossings_of(curve, &[qubit], [-3.0, 1.5]) {
                crossings.push(Crossing {
                    current: current * MA,
                    frequencies: vec![qubit * GHZ],
                });
                crossings.push(Crossing {
                    current: (current + 0.02) * MA,
                    frequencies: vec![6.8 * GHZ, qubit * GHZ],
                });
            }
        }

        let fitted = fit_curve(&crossings, &[], None).unwrap();

        let top = fitted.parameters["Ic"].value;
        assert!((top - curve[1]).abs() < 0.02, "Ic {top}");
        let highest = fitted.parameters["fmax"].value + fitted.parameters["offset"].value;
        assert!(
            highest < 6.8,
            "the curve reaches the resonators: {highest} GHz"
        );
    }

    /// two_transmons' resonators jump where its coupler crosses their qubits, a pair on either side of its
    /// top. Taken for the resonators' own crossings, they fit as well, but the curve then crosses q07 within
    /// the sweep where its resonator did not jump: they are the qubits'.
    #[test]
    fn crossings_that_fit_either_way_are_those_the_sweep_agrees_with() {
        let found = [(5.1, 6.81, [-2.4, 1.1]), (4.8, 6.5, [-2.6, 1.3])];
        let mut crossings = Vec::new();
        let mut sides = Vec::new();
        for (qubit, resonator, currents) in found {
            for current in currents {
                crossings.push(Crossing {
                    current: current * MA,
                    frequencies: vec![resonator * GHZ, qubit * GHZ],
                });
            }
            sides.push(Side {
                qubit,
                resonator,
                found: currents.to_vec(),
            });
        }

        let fitted = fit_curve(&crossings, &sides, Some([-2.8, 2.0])).unwrap();

        let top = fitted.parameters["fmax"].value + fitted.parameters["offset"].value;
        assert!((top - 6.2).abs() < 0.2, "top {top} GHz");
        assert!((fitted.parameters["Ic"].value + 0.65).abs() < 0.05);
    }

    #[test]
    fn too_few_crossings_fail() {
        let crossings: Vec<Crossing> = (0..3)
            .map(|index| Crossing {
                current: index as f64 * MA,
                frequencies: vec![5.0 * GHZ],
            })
            .collect();
        assert!(fit_curve(&crossings, &[], None).is_err());
    }
}
