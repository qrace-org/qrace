// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! `cz_parametrization`: the frequency and amplitude of a coupler's CZ, and the current it holds best at.

use serde_json::Value;

use super::super::common::{
    get_analysis_error, get_attributes, get_coupler_attribute_number, get_current_window,
    get_fit_without_error, get_linspace, get_numbers, get_points, get_squid_shape, is_rising,
};
use super::super::coupler_spectroscopy::get_roles;
use super::super::randomized_benchmarking::SECTORS;
use super::super::{Element, Node, Search, SearchAxis, Strategy};
use super::leads::get_leads;
use super::{
    DURATION_STEP, NEEDS, READS_FROM, SHOTS, get_coupler_number, get_coupler_number_or,
    get_durations,
};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::fit::least_squares::{self, Parameter};
use crate::state::{Record, get_number, get_value};
use crate::{Error, Fits};

/// The parametrization's frequencies: 41 from 10 MHz below the transition's to 10 MHz above. tergite-tuner's 28
/// go from 10 MHz below to 4 MHz above, as the pulse moves the transition down on its chips; it moves it up
/// where the coupler is on the qubits' other side.
const PARAMETRIZATION_FREQUENCIES: [f64; 3] = [-10e6, 10e6, 41.0];
/// A score of the smoothed grid above this, of 2 at most, finds the CZ: tergite-tuner's.
const MIN_SCORE: f64 = 1.0;
/// Each point's weight in the smoothing of its neighbours': tergite-tuner's, made symmetric.
const NEIGHBOUR_WEIGHT: f64 = 0.05;
/// The eight points around one of the grid, as steps down and across.
const NEIGHBOURS: [(isize, isize); 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];
/// The lead of both qubits left in 1, where no frequency takes |11> anywhere.
const IDLE_LEAD: f64 = -2.0;
/// The lead smoothing takes beyond the grid: tergite-tuner's.
const OUTSIDE_LEAD: f64 = -1.0;
/// The parametrization's search measures every 4th frequency first.
const PARAMETRIZATION_STRIDE: usize = 4;
/// The search measures every frequency next to one whose best lead over the amplitudes, above that of both
/// qubits left in 1, is at least this part of the best frequency's.
const NEAR_BEST: f64 = 0.5;

pub const CZ_PARAMETRIZATION: Node = Node {
    name: "cz_parametrization",
    program: include_str!("parametrization.qasm"),
    sweeps: &["cz_frequencies", "cz_amplitudes"],
    outer_sweeps: 1,
    outer_fields: &[],
    reads_from: &READS_FROM,
    depends_on: &["three_state_discrimination"],
    needs: &NEEDS,
    repetitions: SHOTS,
    keeps_shots: true,
    element: Element::Coupler {
        get_currents: get_parametrization_currents,
        search: Some(Search {
            axis: SearchAxis::Outer,
            stride: PARAMETRIZATION_STRIDE,
            strategy: Strategy::Coarse,
            refine: refine_parametrization,
            predict: predict_parametrization,
            get_levels: |_, _| Ok(Vec::new()),
            find_current: Some(find_parametrization_current),
            follows: None,
        }),
    },
    keeps_fields: &SECTORS,
    get_inputs: Some(get_half_duration),
    settings: &[
        "frequency_start",
        "frequency_stop",
        "frequency_points",
        "cz_amplitudes",
        "current_span",
        "current_points",
        "coarse_stride",
        "search",
    ],
    get_points: get_parametrization_sweeps,
    analyse: analyse_parametrization,
    stored: &[
        ("cz_pulse_frequency", "cz_pulse_frequency"),
        ("cz_pulse_amplitude", "cz_pulse_amplitude"),
        ("parking_current", "parking_current"),
        ("coupler_frequency", "coupler_frequency"),
    ],
};

/// The frequency, amplitude and current whose smoothed lead is highest, and the coupler's frequency at that
/// current.
pub fn analyse_parametrization(dataset: &Dataset, coupler: &str) -> Result<Fits, Error> {
    let grid = get_lead_grid(dataset, coupler)?;
    check_positive(&grid, coupler)?;
    let (current, best) = find_held_best(&grid);
    if best.score <= MIN_SCORE {
        return Err(Error::analysis_failed(format!(
            "{coupler}: the best smoothed score is {:.2}, not above {MIN_SCORE} of 2: no frequency and \
             amplitude take |11> far enough",
            best.score
        )));
    }
    let mut fits: Fits = [
        (
            "cz_pulse_frequency".to_string(),
            get_fit_without_error(grid.frequencies[best.row]),
        ),
        (
            "cz_pulse_amplitude".to_string(),
            get_fit_without_error(grid.amplitudes[best.column]),
        ),
        (
            "parking_current".to_string(),
            get_fit_without_error(current),
        ),
        ("score".to_string(), get_fit_without_error(best.score)),
    ]
    .into();
    if let Some(frequency) = get_coupler_frequency(dataset, coupler, current)? {
        fits.insert("coupler_frequency".into(), get_fit_without_error(frequency));
    }
    Ok(fits)
}

/// The intervals of frequency `cz_parametrization`'s search measures in full, at each current: those next to
/// each frequency whose best lead over the currents and the amplitudes, from the -2 of both qubits left in 1,
/// is at least [`NEAR_BEST`] of the best frequency's. A pulse takes |11> furthest at its resonance, and less
/// the farther its frequency is from it, so the best point is next to those.
pub fn refine_parametrization(
    dataset: &Dataset,
    coupler: &str,
    _step: f64,
) -> Result<Vec<[f64; 2]>, Error> {
    let grid = get_lead_grid(dataset, coupler)?;
    let best = get_best_leads(&grid);
    let mut top = f64::NEG_INFINITY;
    for lead in &best {
        top = top.max(*lead);
    }
    let frequencies = &grid.frequencies;
    let mut intervals = Vec::new();
    for (row, lead) in best.iter().enumerate() {
        if lead - IDLE_LEAD >= NEAR_BEST * (top - IDLE_LEAD) {
            if row > 0 {
                intervals.push([frequencies[row - 1], frequencies[row]]);
            }
            if row + 1 < frequencies.len() {
                intervals.push([frequencies[row], frequencies[row + 1]]);
            }
        }
    }
    Ok(intervals)
}

/// The frequency of the resonance, a Lorentzian fitted through each frequency's best lead over the amplitudes.
pub fn predict_parametrization(dataset: &Dataset, coupler: &str) -> Result<Vec<f64>, Error> {
    let grid = get_lead_grid(dataset, coupler)?;
    let best = get_best_leads(&grid);
    let frequencies = &grid.frequencies;
    let (first, last) = (frequencies[0], frequencies[frequencies.len() - 1]);
    let span = last - first;
    let mut peak = first;
    if let Some((row, _)) = (best.iter().enumerate()).max_by(|a, b| a.1.total_cmp(b.1)) {
        peak = frequencies[row];
    }
    let parameters = [
        Parameter::bounded("floor", IDLE_LEAD, -3.0, 2.0),
        Parameter::bounded("height", 2.0, 0.0, 5.0),
        Parameter::bounded("centre", peak, first, last),
        Parameter::bounded("width", span / 8.0, span / 1000.0, span),
    ];
    let fitted = least_squares::fit(&parameters, |values| {
        (frequencies.iter().zip(&best))
            .map(|(frequency, lead)| {
                let detuning = (frequency - values[2]) / values[3];
                values[0] + values[1] / (1.0 + detuning * detuning) - lead
            })
            .collect()
    })
    .map_err(get_analysis_error)?;
    Ok(vec![fitted.parameters["centre"].value])
}

/// The current whose lead holds best over its neighbours, which the analysis keeps.
fn find_parametrization_current(dataset: &Dataset, coupler: &str) -> Result<f64, Error> {
    let grid = get_lead_grid(dataset, coupler)?;
    let (current, _) = find_held_best(&grid);
    Ok(current)
}

/// `cz_parametrization`'s currents: `current_points` over `current_span` around `parking_current`, or the
/// parking current alone, as tergite-autocalibration's by default. Its fine sweep is 6 currents over 10 µA,
/// its broad 14 over about 90 µA.
fn get_parametrization_currents(coupler: &str, record: &Record) -> Result<Vec<f64>, Error> {
    let centre = get_number(record, coupler, "parking_current")?;
    let points = get_points(record, coupler, "current_points", 1.0, 1.0)?;
    if points == 1 {
        return Ok(vec![centre]);
    }
    let span = get_number(record, coupler, "current_span")?;
    get_current_window(coupler, centre, span, points)
}

/// tergite-tuner's frequencies around the transition the CZ is through, and the amplitudes.
fn get_parametrization_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let transition = get_transition(qubit, record)?;
    let [start, stop, default] = PARAMETRIZATION_FREQUENCIES;
    let start = transition + get_coupler_number_or(record, qubit, "frequency_start", start)?;
    let stop = transition + get_coupler_number_or(record, qubit, "frequency_stop", stop)?;
    let points = get_points(record, qubit, "coupler:frequency_points", 2.0, default)?;
    if !(start > 0.0 && stop > start) {
        return Err(Error::invalid_input(format!(
            "{qubit}'s coupler sweeps from {start} Hz to {stop} Hz: give a start above 0 and below the stop"
        )));
    }
    let amplitudes = get_amplitude_sweep(qubit, record)?;
    Ok(vec![get_linspace(start, stop, points), amplitudes])
}

/// The frequency between |11> and the state the coupler's `cz_phase_path` names: `via_20`, tergite-tuner's
/// default, |20> of the control and target, or `via_02`, |02>.
fn get_transition(qubit: &str, record: &Record) -> Result<f64, Error> {
    let get = |path: &str| get_number(record, qubit, path);
    let path = match get_value(record, "coupler:cz_phase_path") {
        None => "via_20",
        Some(Value::String(path)) => path.as_str(),
        Some(value) => {
            return Err(Error::invalid_input(format!(
                "{qubit}'s coupler cz_phase_path is {value}: give via_20 or via_02"
            )));
        }
    };
    let (driven, other) = match path {
        "via_20" => ("control", "target"),
        "via_02" => ("target", "control"),
        _ => {
            return Err(Error::invalid_input(format!(
                "{qubit}'s coupler cz_phase_path is {path}: give via_20 or via_02"
            )));
        }
    };
    Ok(
        (get(&format!("{other}:clock_freqs:f01"))? - get(&format!("{driven}:clock_freqs:f12"))?)
            .abs(),
    )
}

/// The node configuration's `cz_amplitudes`, which are of one chip's flux line, each above 0 and within full
/// scale, rising.
fn get_amplitude_sweep(qubit: &str, record: &Record) -> Result<Vec<f64>, Error> {
    let amplitudes = get_numbers(record, qubit, "coupler:cz_amplitudes")?;
    if amplitudes.is_empty()
        || !is_rising(&amplitudes)
        || amplitudes[0] <= 0.0
        || amplitudes[amplitudes.len() - 1] > 1.0
    {
        return Err(Error::invalid_input(format!(
            "{qubit}'s coupler cz_amplitudes are {amplitudes:?}: give at least one, each above 0 and within \
             full scale, rising"
        )));
    }
    Ok(amplitudes)
}

/// Each qubit's input: its coupler's `cz_half_duration`, the time to take |11> to the other state.
fn get_half_duration(
    qubit: &str,
    record: &Record,
    _sweeps: &[Vec<f64>],
) -> Result<Vec<(&'static str, Vec<f64>)>, Error> {
    let half = get_coupler_number(record, qubit, "cz_half_duration")?;
    let durations = get_durations(qubit, half, half, DURATION_STEP)?;
    Ok(vec![("cz_durations", durations)])
}

/// The coupler's frequency at `current`, from the curve `coupler_dc_spectroscopy` fitted, which the dataset
/// keeps in its qubits' attributes: none where it has none.
fn get_coupler_frequency(
    dataset: &Dataset,
    coupler: &str,
    current: f64,
) -> Result<Option<f64>, Error> {
    let [control, _] = get_roles(dataset, coupler)?;
    let attributes = get_attributes(dataset, &control);
    let get = |field: &str| get_coupler_attribute_number(attributes, field);
    let (Some(fmax), Some(top), Some(period), Some(offset)) =
        (get("fmax"), get("Ic"), get("I0"), get("offset"))
    else {
        return Ok(None);
    };
    // A curve stored before the asymmetry was fitted is of a symmetric SQUID.
    let asymmetry = get("asymmetry").unwrap_or(0.0);
    let angle = std::f64::consts::PI * (current - top) / period;
    Ok(Some(fmax * get_squid_shape(angle, asymmetry) + offset))
}

/// The pair's leads of a parametrization: over the currents, then the frequencies, then the amplitudes.
struct LeadGrid {
    currents: Vec<f64>,
    frequencies: Vec<f64>,
    amplitudes: Vec<f64>,
    leads: Vec<f64>,
}

/// The coupler's leads in the dataset.
fn get_lead_grid(dataset: &Dataset, coupler: &str) -> Result<LeadGrid, Error> {
    let (sweeps, leads) = get_leads(dataset, coupler)?;
    let [currents, frequencies, amplitudes] = sweeps.as_slice() else {
        return Err(Error::invalid_input(format!(
            "{coupler}'s qubits are not over a current, frequencies and amplitudes"
        )));
    };
    Ok(LeadGrid {
        currents: currents.clone(),
        frequencies: frequencies.clone(),
        amplitudes: amplitudes.clone(),
        leads,
    })
}

/// That each frequency and amplitude is above 0.
fn check_positive(grid: &LeadGrid, coupler: &str) -> Result<(), Error> {
    for value in grid.frequencies.iter().chain(&grid.amplitudes) {
        if value.is_nan() || *value <= 0.0 {
            return Err(Error::invalid_input(format!(
                "{coupler}'s frequencies and amplitudes hold {value}: each is above 0"
            )));
        }
    }
    Ok(())
}

/// Each frequency's best lead, over the currents and the amplitudes.
fn get_best_leads(grid: &LeadGrid) -> Vec<f64> {
    let frequencies = grid.frequencies.len();
    let mut best = vec![f64::NEG_INFINITY; frequencies];
    for (row, leads) in grid.leads.chunks(grid.amplitudes.len().max(1)).enumerate() {
        for lead in leads {
            best[row % frequencies] = best[row % frequencies].max(*lead);
        }
    }
    best
}

/// A current's best smoothed score, and the row and column, the frequency and amplitude, of it.
#[derive(Clone, Copy)]
struct Best {
    score: f64,
    row: usize,
    column: usize,
}

/// The current whose best smoothed score holds best over its neighbours, and that best.
fn find_held_best(grid: &LeadGrid) -> (f64, Best) {
    let (rows, columns) = (grid.frequencies.len(), grid.amplitudes.len());
    let bests: Vec<Best> = (grid.leads.chunks(rows * columns))
        .map(|leads| get_best_smoothed(leads, rows, columns))
        .collect();
    let current = (0..bests.len())
        .max_by(|a, b| get_held(&bests, *a).total_cmp(&get_held(&bests, *b)))
        .unwrap_or(0);
    (grid.currents[current], bests[current])
}

/// The point of a current's grid of leads, `rows` of `columns`, whose lead smoothed by its neighbours' is
/// highest.
fn get_best_smoothed(leads: &[f64], rows: usize, columns: usize) -> Best {
    // Every valley shall be exalted, and every mountain and hill shall be made low. (Isaiah 40:4)
    let total = 1.0 + 8.0 * NEIGHBOUR_WEIGHT;
    let get = |row: isize, column: isize| -> f64 {
        if row < 0 || column < 0 || row >= rows as isize || column >= columns as isize {
            OUTSIDE_LEAD
        } else {
            leads[row as usize * columns + column as usize]
        }
    };
    let mut best = Best {
        score: f64::NEG_INFINITY,
        row: 0,
        column: 0,
    };
    for row in 0..rows as isize {
        for column in 0..columns as isize {
            let mut score = get(row, column);
            for (down, across) in NEIGHBOURS {
                score += NEIGHBOUR_WEIGHT * get(row + down, column + across);
            }
            let score = score / total;
            if score > best.score {
                best = Best {
                    score,
                    row: row as usize,
                    column: column as usize,
                };
            }
        }
    }
    best
}

/// A current's best score averaged with its neighbours' at half the weight: the current where this is highest
/// has a lead that holds over neighbouring currents, rather than one current's draw of the shots' noise.
fn get_held(bests: &[Best], current: usize) -> f64 {
    let (mut sum, mut weights) = (0.0, 0.0);
    for (other, weight) in [
        (current.wrapping_sub(1), 0.5),
        (current, 1.0),
        (current + 1, 0.5),
    ] {
        if let Some(best) = bests.get(other).filter(|best| best.score.is_finite()) {
            sum += weight * best.score;
            weights += weight;
        }
    }
    if weights > 0.0 {
        sum / weights
    } else {
        f64::NEG_INFINITY
    }
}
