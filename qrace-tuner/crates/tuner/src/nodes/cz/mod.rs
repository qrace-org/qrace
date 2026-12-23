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

use serde_json::Value;

mod rb;
pub use rb::{CZ_RB, analyse as analyse_rb};

use super::common::{get_linspace, get_number_or, get_numbers, get_points, get_variable};
use super::coupler_spectroscopy::{get_list_fits, get_roles};
use super::randomized_benchmarking::{SECTORS, get_sectors};
use super::{Element, Node, Search, SearchAxis, Strategy};
use crate::config::DeviceConfig;
use crate::fit::Fit;
use crate::fit::least_squares::{self, Parameter};
use crate::fit::models::oscillation;
use crate::state::{Record, get_number, get_value};
use crate::{Error, Fits};

/// tergite-tuner's chevron: 30 frequencies over 6 MHz around the CZ's, and durations from 24 ns, 8 ns apart,
/// to 40 ns past twice the half duration.
const CHEVRON_SPAN: f64 = 6e6;
const CHEVRON_POINTS: f64 = 30.0;
const FIRST_DURATION: f64 = 24e-9;
const DURATION_STEP: f64 = 8e-9;
const DURATION_SLACK: f64 = 40e-9;
/// tergite-tuner's least swing of a chevron's column, of the sum of the two qubits' leads, which swings by 2
/// at most each way.
const MIN_SWING: f64 = 0.3;
/// The most a column's period may be unknown by, as a part of it.
const MAX_PERIOD_ERROR: f64 = 0.1;
/// A CZ's duration is a whole number of these, in ns, as tergite-tuner's.
const DURATION_GRID: f64 = 4.0;
/// tergite-tuner's shots.
const SHOTS: u32 = 128;

/// The parametrization's frequencies: 41 from 10 MHz below the transition's to 10 MHz above. tergite-tuner's 28
/// go from 10 MHz below to 4 MHz above, as the pulse moves the transition down on its chips; it moves it up
/// where the coupler is on the qubits' other side.
const PARAMETRIZATION_FREQUENCIES: [f64; 3] = [-10e6, 10e6, 41.0];
/// A score of the smoothed grid above this, of 2 at most, finds the CZ: tergite-tuner's.
const MIN_SCORE: f64 = 1.0;
/// Each point's weight in the smoothing of its neighbours': tergite-tuner's, made symmetric.
const NEIGHBOUR_WEIGHT: f64 = 0.05;
/// The parametrization's search measures every 4th frequency first.
const PARAMETRIZATION_STRIDE: usize = 4;
/// The search measures every frequency next to one whose best lead over the amplitudes, above that of both
/// qubits left in 1, is at least this part of the best frequency's.
const NEAR_BEST: f64 = 0.5;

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

pub const CZ_CHEVRON: Node = Node {
    name: "cz_chevron",
    program: include_str!("chevron.qasm"),
    sweeps: &["cz_frequencies", "cz_durations"],
    // A run of each frequency, as tergite-tuner's: a run holds the pulses of one frequency's durations.
    outer_sweeps: 1,
    outer_fields: &[],
    reads_from: &READS_FROM,
    depends_on: &["cz_parametrization"],
    needs: &NEEDS,
    repetitions: SHOTS,
    keeps_shots: true,
    element: Element::Coupler {
        get_currents: get_parking_current,
        search: None,
    },
    keeps_fields: &SECTORS,
    get_inputs: Some(get_amplitudes),
    settings: &[
        "frequency_span",
        "frequency_points",
        "duration_start",
        "duration_stop",
        "duration_step",
    ],
    get_points: get_chevron_sweeps,
    analyse: analyse_chevron,
    stored: &[
        ("cz_working_frequencies", "cz_working_frequencies"),
        ("cz_working_durations", "cz_working_durations"),
    ],
};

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

/// tergite-tuner's frequencies around the transition the CZ is through, and the node configuration's
/// `cz_amplitudes`, which are of one chip's flux line, each above 0 and within full scale, rising.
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
    let amplitudes = get_numbers(record, qubit, "coupler:cz_amplitudes")?;
    let is_rising = amplitudes.windows(2).all(|pair| pair[1] > pair[0]);
    if amplitudes.is_empty()
        || !is_rising
        || amplitudes[0] <= 0.0
        || amplitudes[amplitudes.len() - 1] > 1.0
    {
        return Err(Error::invalid_input(format!(
            "{qubit}'s coupler cz_amplitudes are {amplitudes:?}: give at least one, each above 0 and within \
             full scale, rising"
        )));
    }
    Ok(vec![get_linspace(start, stop, points), amplitudes])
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

/// The current, frequency and amplitude whose pulse of half a CZ takes |11> furthest to the other state: the
/// pair's leads at each, smoothed by their neighbours' of the same current, at their greatest, as
/// tergite-autocalibration's, at the current whose greatest holds best over its neighbours. Fails unless
/// that is above 1, of 2 at most. The current is the coupler's `parking_current`; where its curve is
/// fitted, its frequency there is `coupler_frequency`.
pub fn analyse_parametrization(
    dataset: &crate::fit::Dataset,
    coupler: &str,
) -> Result<Fits, Error> {
    let (sweeps, leads) = get_leads(dataset, coupler)?;
    let [currents, frequencies, amplitudes] = sweeps.as_slice() else {
        return Err(Error::invalid_input(format!(
            "{coupler}'s qubits are not over a current, frequencies and amplitudes"
        )));
    };
    if let Some(value) =
        (frequencies.iter().chain(amplitudes.iter())).find(|value| value.is_nan() || **value <= 0.0)
    {
        return Err(Error::invalid_input(format!(
            "{coupler}'s frequencies and amplitudes hold {value}: each is above 0"
        )));
    }
    let (rows, columns) = (frequencies.len(), amplitudes.len());
    let total = 1.0 + 8.0 * NEIGHBOUR_WEIGHT;
    // Each current's best smoothed score, and the frequency and amplitude of it.
    let mut bests = Vec::new();
    for leads in leads.chunks(rows * columns) {
        let mut best = (f64::NEG_INFINITY, 0, 0);
        // Beyond the grid, a lead of -1, as tergite-tuner's.
        let get = |row: isize, column: isize| -> f64 {
            if row < 0 || column < 0 || row >= rows as isize || column >= columns as isize {
                -1.0
            } else {
                leads[row as usize * columns + column as usize]
            }
        };
        for row in 0..rows as isize {
            for column in 0..columns as isize {
                let mut score = get(row, column);
                for (down, across) in [
                    (-1, -1),
                    (-1, 0),
                    (-1, 1),
                    (0, -1),
                    (0, 1),
                    (1, -1),
                    (1, 0),
                    (1, 1),
                ] {
                    score += NEIGHBOUR_WEIGHT * get(row + down, column + across);
                }
                let score = score / total;
                if score > best.0 {
                    best = (score, row as usize, column as usize);
                }
            }
        }
        bests.push(best);
    }
    // The current whose best score, averaged with its neighbours' at half the weight, is highest: a lead
    // that holds over neighbouring currents, rather than one current's draw of the shots' noise.
    let get_held = |current: usize| -> f64 {
        let (mut sum, mut weights) = (0.0, 0.0);
        for (other, weight) in [
            (current.wrapping_sub(1), 0.5),
            (current, 1.0),
            (current + 1, 0.5),
        ] {
            if let Some((score, ..)) = bests.get(other).filter(|best| best.0.is_finite()) {
                sum += weight * score;
                weights += weight;
            }
        }
        if weights > 0.0 {
            sum / weights
        } else {
            f64::NEG_INFINITY
        }
    };
    let current = (0..bests.len())
        .max_by(|a, b| get_held(*a).total_cmp(&get_held(*b)))
        .unwrap_or(0);
    let (score, row, column) = bests[current];
    if score <= MIN_SCORE {
        return Err(Error::analysis_failed(format!(
            "{coupler}: the best smoothed score is {score:.2}, not above {MIN_SCORE} of 2: no frequency and \
             amplitude take |11> far enough"
        )));
    }
    let fit = |value| Fit { value, error: None };
    let mut fits: Fits = [
        ("cz_pulse_frequency".to_string(), fit(frequencies[row])),
        ("cz_pulse_amplitude".to_string(), fit(amplitudes[column])),
        ("parking_current".to_string(), fit(currents[current])),
        ("score".to_string(), fit(score)),
    ]
    .into();
    if let Some(frequency) = get_coupler_frequency(dataset, coupler, currents[current])? {
        fits.insert("coupler_frequency".into(), fit(frequency));
    }
    Ok(fits)
}

/// The coupler's frequency at `current`, from the curve `coupler_dc_spectroscopy` fitted, which the dataset
/// keeps in its qubits' attributes: none where it has none.
fn get_coupler_frequency(
    dataset: &crate::fit::Dataset,
    coupler: &str,
    current: f64,
) -> Result<Option<f64>, Error> {
    let [control, _] = get_roles(dataset, coupler)?;
    let attributes = &dataset.variables[&format!("y{control}")].attributes;
    let record = attributes.get(crate::session::COUPLER_STATE);
    let get = |field: &str| {
        record
            .and_then(|record| record.get(field))
            .and_then(Value::as_f64)
    };
    let (Some(fmax), Some(top), Some(period), Some(offset)) =
        (get("fmax"), get("Ic"), get("I0"), get("offset"))
    else {
        return Ok(None);
    };
    // A curve stored before the asymmetry was fitted is of a symmetric SQUID.
    let asymmetry = get("asymmetry").unwrap_or(0.0);
    let (sin, cos) = (std::f64::consts::PI * (current - top) / period).sin_cos();
    let shape = (cos * cos + asymmetry * asymmetry * sin * sin)
        .sqrt()
        .sqrt();
    Ok(Some(fmax * shape + offset))
}

/// Each frequency's best lead, over the currents and the amplitudes.
fn get_best_leads(leads: &[f64], frequencies: usize, amplitudes: usize) -> Vec<f64> {
    let mut best = vec![f64::NEG_INFINITY; frequencies];
    for (row, leads) in leads.chunks(amplitudes.max(1)).enumerate() {
        let lead = leads.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        best[row % frequencies] = best[row % frequencies].max(lead);
    }
    best
}

/// The intervals of frequency `cz_parametrization`'s search measures in full, at each current: those next to
/// each frequency whose best lead over the currents and the amplitudes, from the -2 of both qubits left in 1, is at least [`NEAR_BEST`] of the
/// best frequency's. A pulse takes |11> furthest at its resonance, and less the farther its frequency is from
/// it, so the best point is next to those.
pub fn refine_parametrization(
    dataset: &crate::fit::Dataset,
    coupler: &str,
    _step: f64,
) -> Result<Vec<[f64; 2]>, Error> {
    let (sweeps, leads) = get_leads(dataset, coupler)?;
    let [_, frequencies, amplitudes] = sweeps.as_slice() else {
        return Err(Error::invalid_input(format!(
            "{coupler}'s qubits are not over a current, frequencies and amplitudes"
        )));
    };
    let best = get_best_leads(&leads, frequencies.len(), amplitudes.len());
    let top = best.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let mut intervals = Vec::new();
    for (row, lead) in best.iter().enumerate() {
        if lead + 2.0 >= NEAR_BEST * (top + 2.0) {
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
pub fn predict_parametrization(
    dataset: &crate::fit::Dataset,
    coupler: &str,
) -> Result<Vec<f64>, Error> {
    let (sweeps, leads) = get_leads(dataset, coupler)?;
    let [_, frequencies, amplitudes] = sweeps.as_slice() else {
        return Err(Error::invalid_input(format!(
            "{coupler}'s qubits are not over a current, frequencies and amplitudes"
        )));
    };
    let best = get_best_leads(&leads, frequencies.len(), amplitudes.len());
    let (first, last) = (frequencies[0], frequencies[frequencies.len() - 1]);
    let span = last - first;
    let peak = (best.iter().enumerate())
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map_or(first, |(row, _)| frequencies[row]);
    let parameters = [
        Parameter::bounded("floor", -2.0, -3.0, 2.0),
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
    .map_err(|error| Error::analysis_failed(error.message))?;
    Ok(vec![fitted.parameters["centre"].value])
}

/// A value of the qubit's coupler, which the qubit's record has under `coupler`.
fn get_coupler_number(record: &Record, qubit: &str, field: &str) -> Result<f64, Error> {
    get_number(record, qubit, &format!("coupler:{field}"))
}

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
    let least = crate::device_file::MIN_CZ;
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

/// tergite-tuner's chevron: frequencies around the coupler's `cz_pulse_frequency`, and durations up to 40 ns
/// past twice its `cz_half_duration`, the time to take |11> to the other state.
fn get_chevron_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let centre = get_coupler_number(record, qubit, "cz_pulse_frequency")?;
    let span = get_coupler_number_or(record, qubit, "frequency_span", CHEVRON_SPAN)?;
    let points = get_points(
        record,
        qubit,
        "coupler:frequency_points",
        2.0,
        CHEVRON_POINTS,
    )?;
    if !(span > 0.0 && span / 2.0 < centre.abs()) {
        return Err(Error::invalid_input(format!(
            "{qubit}'s coupler sweeps {span} Hz around {centre} Hz: give a span above 0 that keeps every \
             frequency on one side of 0"
        )));
    }
    let half = get_coupler_number(record, qubit, "cz_half_duration")?;
    // tergite-tuner's last duration: twice the half, in whole nanoseconds of 4, and 40 ns.
    let last = ((2.0 * half * 1e9).round() / DURATION_GRID).floor() * DURATION_GRID * 1e-9
        + DURATION_SLACK;
    let durations = get_durations(
        qubit,
        get_coupler_number_or(record, qubit, "duration_start", FIRST_DURATION)?,
        get_coupler_number_or(record, qubit, "duration_stop", last)?,
        get_coupler_number_or(record, qubit, "duration_step", DURATION_STEP)?,
    )?;
    let frequencies = get_linspace(centre - span / 2.0, centre + span / 2.0, points);
    Ok(vec![frequencies, durations])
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

/// A qubit's sweeps, and its shares of 0, 1 and 2 at each of their points.
type Shares<'a> = (Vec<&'a [f64]>, Vec<[f64; 3]>);

/// A qubit's shares of 0, 1 and 2 at each point of its sweeps, from its shots, the last axis.
fn get_shares<'a>(dataset: &'a crate::fit::Dataset, element: &str) -> Result<Shares<'a>, Error> {
    let (values, axes) = get_variable(dataset, element)?;
    let Some((shots, sweeps)) = axes.split_last() else {
        return Err(Error::invalid_input(format!("y{element} is over no axes")));
    };
    if values
        .iter()
        .any(|value| !value.re.is_finite() || !value.im.is_finite())
    {
        return Err(Error::analysis_failed(format!(
            "y{element} has a shot that is not finite"
        )));
    }
    let sectors = get_sectors(dataset, element)?;
    let shares = (values.chunks(shots.len()))
        .map(|chunk| {
            let mut counts = [0.0; 3];
            for shot in chunk {
                counts[usize::from(sectors.get_state(*shot))] += 1.0;
            }
            counts.map(|count| count / chunk.len() as f64)
        })
        .collect();
    Ok((sweeps.to_vec(), shares))
}

/// The pair's leads at each point: how far each qubit has gone from 1 to the state the CZ takes it to, summed,
/// from -2, both in 1, to 2. The qubit that goes to 2 is the one more often found there, so that the coupler's
/// path, through |20> or |02>, is read from the data, where tergite-tuner's configuration gives it.
fn get_leads(
    dataset: &crate::fit::Dataset,
    coupler: &str,
) -> Result<(Vec<Vec<f64>>, Vec<f64>), Error> {
    let [control, target] = get_roles(dataset, coupler)?;
    let (sweeps, control) = get_shares(dataset, &control)?;
    let (other, target) = get_shares(dataset, &target)?;
    if sweeps != other || control.len() != target.len() {
        return Err(Error::invalid_input(format!(
            "{coupler}'s control and target qubit are not over the same sweeps"
        )));
    }
    let total =
        |shares: &[[f64; 3]], state: usize| shares.iter().map(|share| share[state]).sum::<f64>();
    let (control_end, target_end) = match total(&control, 2) >= total(&target, 2) {
        true => (2, 0),
        false => (0, 2),
    };
    let leads = (control.iter().zip(&target))
        .map(|(control, target)| control[control_end] - control[1] + target[target_end] - target[1])
        .collect();
    Ok((sweeps.iter().map(|axis| axis.to_vec()).collect(), leads))
}

/// Each frequency whose leads oscillate over the durations, by tergite-tuner's least swing, with a period
/// known to a tenth: the period, the time to take |11> there and back, is the CZ's duration at that
/// frequency, in whole nanoseconds of 4. Each is a working point, which `cz_calibration` chooses from.
pub fn analyse_chevron(dataset: &crate::fit::Dataset, coupler: &str) -> Result<Fits, Error> {
    let (sweeps, leads) = get_leads(dataset, coupler)?;
    let [currents, frequencies, durations] = sweeps.as_slice() else {
        return Err(Error::invalid_input(format!(
            "{coupler}'s qubits are not over a current, frequencies and durations"
        )));
    };
    if currents.len() != 1 || durations.len() < 4 {
        return Err(Error::invalid_input(format!(
            "{coupler}'s qubits are over {} currents and {} durations: give one current and at least 4 \
             durations",
            currents.len(),
            durations.len()
        )));
    }
    let (first, last) = (durations[0], durations[durations.len() - 1]);
    let mut working = (Vec::new(), Vec::new());
    for (frequency, column) in frequencies.iter().zip(leads.chunks(durations.len())) {
        let Ok(parameters) = oscillation::guess_cosine(durations, column) else {
            continue;
        };
        let Ok(fitted) = oscillation::fit_cosine(durations, column, &parameters) else {
            continue;
        };
        let (rate, swing) = (
            fitted.parameters["frequency"],
            fitted.parameters["amplitude"].value.abs(),
        );
        let is_known = rate
            .error
            .is_some_and(|error| error < MAX_PERIOD_ERROR * rate.value);
        let period = 1.0 / rate.value;
        if swing >= MIN_SWING && is_known && rate.value > 0.0 && (first..=last).contains(&period) {
            working.0.push(*frequency);
            working
                .1
                .push((period * 1e9 / DURATION_GRID).round() * DURATION_GRID * 1e-9);
        }
    }
    if working.0.is_empty() {
        return Err(Error::analysis_failed(format!(
            "{coupler}: no frequency takes |11> there and back within the durations, by a swing of at least \
             {MIN_SWING} of the qubits' leads"
        )));
    }
    Ok(get_list_fits([
        ("cz_working_frequencies", working.0),
        ("cz_working_durations", working.1),
    ]))
}

/// tergite-tuner's Ramsey phases, in degrees: 30 over more than a turn for the calibration, 31 over one for
/// the local phases.
const RAMSEY_PHASES: [f64; 3] = [0.0, 420.0, 30.0];
const LOCAL_PHASES: [f64; 3] = [0.0, 360.0, 31.0];
/// tergite-tuner's shots of the calibration and of the local phases.
const RAMSEY_SHOTS: u32 = 512;

pub const CZ_CALIBRATION: Node = Node {
    name: "cz_calibration",
    program: include_str!("calibration.qasm"),
    sweeps: &["cz_working_indices", "control_ons", "ramsey_phases"],
    // A run of each working point, at its frequency and duration.
    outer_sweeps: 1,
    outer_fields: &[],
    reads_from: &READS_FROM,
    depends_on: &["cz_chevron"],
    needs: &NEEDS,
    repetitions: RAMSEY_SHOTS,
    keeps_shots: true,
    element: Element::Coupler {
        get_currents: get_parking_current,
        search: None,
    },
    keeps_fields: &SECTORS,
    get_inputs: Some(get_working_point),
    settings: &["phase_points"],
    get_points: get_calibration_sweeps,
    analyse: analyse_calibration,
    stored: &[
        ("cz_pulse_frequency", "cz_pulse_frequency"),
        ("cz_pulse_duration", "cz_pulse_duration"),
        ("cz_phase", "cz_phase"),
    ],
};

pub const CZ_LOCAL_PHASES: Node = Node {
    name: "cz_local_phases",
    program: include_str!("local_phases.qasm"),
    sweeps: &["swaps", "gate_modes", "local_phases"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &READS_FROM,
    depends_on: &["cz_calibration"],
    needs: &NEEDS,
    repetitions: RAMSEY_SHOTS,
    keeps_shots: true,
    element: Element::Coupler {
        get_currents: get_parking_current,
        search: None,
    },
    keeps_fields: &SECTORS,
    get_inputs: Some(get_calibrated),
    settings: &["phase_points"],
    get_points: get_local_sweeps,
    analyse: analyse_local_phases,
    stored: &[
        ("cz_dynamic_control", "cz_dynamic_control"),
        ("cz_dynamic_target", "cz_dynamic_target"),
    ],
};

/// The coupler's working points from `cz_chevron`, as many frequencies as durations.
fn get_working_points(qubit: &str, record: &Record) -> Result<(Vec<f64>, Vec<f64>), Error> {
    let frequencies = get_numbers(record, qubit, "coupler:cz_working_frequencies")?;
    let durations = get_numbers(record, qubit, "coupler:cz_working_durations")?;
    if frequencies.is_empty() || frequencies.len() != durations.len() {
        return Err(Error::invalid_input(format!(
            "{qubit}'s coupler has {} cz_working_frequencies and {} cz_working_durations: give as many of \
             each, at least one",
            frequencies.len(),
            durations.len()
        )));
    }
    Ok((frequencies, durations))
}

/// Ramsey phases from 0 to `last` degrees, `phase_points` of them or `default`.
fn get_phases(
    qubit: &str,
    record: &Record,
    [first, last, default]: [f64; 3],
) -> Result<Vec<f64>, Error> {
    let points = get_points(record, qubit, "coupler:phase_points", 4.0, default)?;
    Ok(get_linspace(first, last, points))
}

/// Each working point, by its place in the coupler's lists; the control in 0, then in 1; and tergite-tuner's
/// Ramsey phases.
fn get_calibration_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let (frequencies, _) = get_working_points(qubit, record)?;
    let indices = (0..frequencies.len()).map(|index| index as f64).collect();
    Ok(vec![
        indices,
        vec![0.0, 1.0],
        get_phases(qubit, record, RAMSEY_PHASES)?,
    ])
}

/// A CZ pulse's inputs: its frequency, amplitude and duration.
fn get_pulse_inputs(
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

/// The run's working point: the frequency and duration of its place in the coupler's lists.
fn get_working_point(
    qubit: &str,
    record: &Record,
    sweeps: &[Vec<f64>],
) -> Result<Vec<(&'static str, Vec<f64>)>, Error> {
    let (frequencies, durations) = get_working_points(qubit, record)?;
    let index = sweeps
        .first()
        .and_then(|points| points.first())
        .copied()
        .unwrap_or(-1.0);
    if !(index >= 0.0 && index.fract() == 0.0 && (index as usize) < frequencies.len()) {
        return Err(Error::invalid_input(format!(
            "{qubit}'s run is of working point {index}, which its coupler does not have"
        )));
    }
    let index = index as usize;
    get_pulse_inputs(qubit, record, frequencies[index], durations[index])
}

/// The Ramsey of the target and of the control, around the pulse and around a wait, and tergite-tuner's
/// phases.
fn get_local_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    Ok(vec![
        vec![0.0, 1.0],
        vec![0.0, 1.0],
        get_phases(qubit, record, LOCAL_PHASES)?,
    ])
}

/// The coupler's calibrated CZ.
fn get_calibrated(
    qubit: &str,
    record: &Record,
    _sweeps: &[Vec<f64>],
) -> Result<Vec<(&'static str, Vec<f64>)>, Error> {
    let frequency = get_coupler_number(record, qubit, "cz_pulse_frequency")?;
    let duration = get_coupler_number(record, qubit, "cz_pulse_duration")?;
    get_pulse_inputs(qubit, record, frequency, duration)
}

/// The least amplitude of a Ramsey's fringe, of its share of 1, whose phase is taken: a fifth of a full
/// fringe's 0.5, which readout error and decay shrink.
const MIN_FRINGE: f64 = 0.1;

/// How far, in degrees, a Ramsey's fringe is along its phases: where a cosine of one turn over 360 degrees,
/// fitted to the share of 1 at each phase, peaks. A qubit turned by an angle moves its fringe by as much, so
/// a frame turned by it after undoes it. Fails where the fringe's amplitude is under [`MIN_FRINGE`]: no
/// fringe, whose phase is the noise's.
fn get_fringe_phase(phases: &[f64], ones: &[f64]) -> Result<f64, Error> {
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

/// An angle in degrees, from -180 to 180.
fn get_wrapped(degrees: f64) -> f64 {
    let wrapped = degrees.rem_euclid(360.0);
    if wrapped > 180.0 {
        wrapped - 360.0
    } else {
        wrapped
    }
}

/// The share of 1 of the qubit at each point.
fn get_ones(
    dataset: &crate::fit::Dataset,
    element: &str,
) -> Result<(Vec<Vec<f64>>, Vec<f64>), Error> {
    let (sweeps, shares) = get_shares(dataset, element)?;
    Ok((
        sweeps.iter().map(|axis| axis.to_vec()).collect(),
        shares.iter().map(|share| share[1]).collect(),
    ))
}

/// The working point whose conditional phase, of the target's fringe with the control in 1 against in 0, is
/// nearest 180 degrees, as tergite-tuner's. Stores its frequency, duration and conditional phase, from 0 to
/// 360 degrees, where tergite-tuner stores 180 plus how far it is from 180.
pub fn analyse_calibration(dataset: &crate::fit::Dataset, coupler: &str) -> Result<Fits, Error> {
    let [_, target] = get_roles(dataset, coupler)?;
    let (sweeps, ones) = get_ones(dataset, &target)?;
    let [currents, points, ons, phases] = sweeps.as_slice() else {
        return Err(Error::invalid_input(format!(
            "y{target} is not over a current, working points, the control's states and phases"
        )));
    };
    if currents.len() != 1 || ons.len() != 2 || phases.len() < 4 {
        return Err(Error::invalid_input(format!(
            "y{target} is over {} currents, {} states of the control and {} phases: give 1, 2 and at least 4",
            currents.len(),
            ons.len(),
            phases.len()
        )));
    }
    let frequencies = get_attribute_list(dataset, &target, "cz_working_frequencies")?;
    let durations = get_attribute_list(dataset, &target, "cz_working_durations")?;
    let mut best: Option<(f64, usize, f64)> = None;
    for (index, rows) in ones.chunks(2 * phases.len()).enumerate() {
        let (off, on) = rows.split_at(phases.len());
        let (Ok(off), Ok(on)) = (get_fringe_phase(phases, off), get_fringe_phase(phases, on))
        else {
            continue;
        };
        let conditional = (on - off).rem_euclid(360.0);
        let distance = (conditional - 180.0).abs();
        if best.is_none_or(|(least, ..)| distance < least) {
            best = Some((distance, index, conditional));
        }
    }
    let Some((_, index, conditional)) = best else {
        return Err(Error::analysis_failed(format!(
            "{coupler}: no working point's Ramsey of {target} shows a fringe with the control in 0 and in 1"
        )));
    };
    let point = points[index] as usize;
    let (Some(frequency), Some(duration)) = (frequencies.get(point), durations.get(point)) else {
        return Err(Error::invalid_input(format!(
            "y{target} keeps no working point {point}"
        )));
    };
    let fit = |value| Fit { value, error: None };
    Ok([
        ("cz_pulse_frequency".to_string(), fit(*frequency)),
        ("cz_pulse_duration".to_string(), fit(*duration)),
        ("cz_phase".to_string(), fit(conditional)),
    ]
    .into())
}

/// A list of the coupler's record, which the dataset keeps in each of its qubits' attributes.
fn get_attribute_list(
    dataset: &crate::fit::Dataset,
    element: &str,
    field: &str,
) -> Result<Vec<f64>, Error> {
    let attributes = &dataset.variables[&format!("y{element}")].attributes;
    (attributes.get(crate::session::COUPLER_STATE))
        .and_then(|record| record.get(field))
        .and_then(Value::as_array)
        .and_then(|values| {
            values
                .iter()
                .map(Value::as_f64)
                .collect::<Option<Vec<f64>>>()
        })
        .ok_or_else(|| Error::invalid_input(format!("y{element} keeps no list {field}")))
}

/// The turn of each qubit's phase by the pulse, against a wait as long: of its fringe around the pulse
/// against around the wait, from -180 to 180 degrees, the other qubit in 0. The CZ turns each qubit's frame
/// by it, to undo it.
pub fn analyse_local_phases(dataset: &crate::fit::Dataset, coupler: &str) -> Result<Fits, Error> {
    let [control, target] = get_roles(dataset, coupler)?;
    let mut fits = Fits::new();
    for (swap, (qubit, field)) in [
        (&target, "cz_dynamic_target"),
        (&control, "cz_dynamic_control"),
    ]
    .into_iter()
    .enumerate()
    {
        let (sweeps, ones) = get_ones(dataset, qubit)?;
        let [currents, swaps, modes, phases] = sweeps.as_slice() else {
            return Err(Error::invalid_input(format!(
                "y{qubit} is not over a current, swaps, gate modes and phases"
            )));
        };
        if currents.len() != 1 || swaps.len() != 2 || modes.len() != 2 || phases.len() < 4 {
            return Err(Error::invalid_input(format!(
                "y{qubit} is over {} currents, {} swaps, {} gate modes and {} phases: give 1, 2, 2 and at \
                 least 4",
                currents.len(),
                swaps.len(),
                modes.len(),
                phases.len()
            )));
        }
        let rows = &ones[swap * 2 * phases.len()..(swap + 1) * 2 * phases.len()];
        let (idle, gate) = rows.split_at(phases.len());
        let get_phase = |ones: &[f64]| {
            get_fringe_phase(phases, ones).map_err(|error| Error {
                message: format!("{qubit}: {}", error.message),
                ..error
            })
        };
        let phase = get_phase(gate)? - get_phase(idle)?;
        fits.insert(
            field.to_string(),
            Fit {
                value: get_wrapped(phase),
                error: None,
            },
        );
    }
    Ok(fits)
}
