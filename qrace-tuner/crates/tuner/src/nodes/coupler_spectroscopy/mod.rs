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
// Modified from tergite_tuner/lib/nodes/coupler/spectroscopy of tergite-tuner.

//! The spectroscopies of a coupler's qubits as its current sweeps: `resonator_spectroscopy_vs_current`,
//! `coupler_anticrossing` and `qubit_spectroscopy_vs_current`. Where the coupler crosses a qubit, the qubit's
//! frequency, and its resonator's, jump.

use num_complex::Complex64;
use serde_json::Value;

use super::common::{get_linspace, get_number_or, get_points, get_variable};
use super::qubit_01_spectroscopy::get_peak;
use super::{Element, Levels, Node, Search, SearchAxis, Strategy, resonator_spectroscopy};
use crate::config::DeviceConfig;
use crate::fit::{Dataset, Fit};
use crate::state::{Record, get_number};
use crate::{Error, Fits};

mod squid;

/// tergite-tuner's currents of `resonator_spectroscopy_vs_current`: 40 from -1 mA to 0.95 mA.
const RESONATOR_CURRENTS: [f64; 3] = [-1e-3, 0.95e-3, 40.0];
/// tergite-tuner's currents of `coupler_anticrossing`: 50 from -2 mA to 1.92 mA.
const QUBIT_CURRENTS: [f64; 3] = [-2e-3, 1.92e-3, 50.0];
/// tergite-tuner's frequencies of `coupler_anticrossing`: 71 over 6 MHz.
const QUBIT_SPAN: f64 = 6e6;
const QUBIT_POINTS: f64 = 71.0;
/// How many times the noise a qubit's peak must stand above the rest of its sweep to be found.
const MIN_PEAK: f64 = 6.0;
/// The thresholds of a resonator's crossing, tergite-tuner's at its sweep scaled with the sweep: how far its
/// frequency jumps, and how far a lone dropout's neighbours may be apart to fill it, as parts of the span;
/// and the widest group of currents one crossing is, in steps of the current. tergite-tuner's are 30 kHz,
/// 4 kHz and 0.5 mA of 4 MHz and 50 µA.
const RESONATOR_JUMP: [f64; 3] = [30e3 / 4e6, 4e3 / 4e6, 5e-4 / 50e-6];
/// How far a qubit's peak must jump across a crossing, as a part of the span and in steps of frequency,
/// whichever is more: 4 steps of tergite-tuner's 71 frequencies over 6 MHz, so that a finer sweep does not
/// take the drift of the peak's tails for a jump. Then the widest group of currents one crossing is, in steps
/// of the current: tergite-tuner's 0.3 mA of 80 µA.
const QUBIT_JUMP: [f64; 3] = [4.0 / 70.0, 4.0, 3e-4 / 80e-6];
/// The search's first pass measures every 4th current of the grid.
const STRIDE: usize = 4;
/// How far an end of an interval of currents must be from the median, as a part of the jump the analysis
/// looks for over the interval's width in steps of the grid, for the search to measure the interval in full.
/// A coupler pushes a qubit, and so its resonator, by about its coupling squared over their detuning: a
/// crossing whose jump between neighbouring currents of the grid the analysis finds pushes an end of an
/// interval around it, `w` steps wide, by at least half that jump over `w`. Half of that leaves room for noise.
pub const PUSH: f64 = 0.25;

pub const RESONATOR_SPECTROSCOPY_VS_CURRENT: Node = Node {
    name: "resonator_spectroscopy_vs_current",
    program: include_str!("../resonator_spectroscopy/program.qasm"),
    sweeps: &["ro_frequencies"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["resonator_spectroscopy"],
    needs: &["clock_freqs:readout"],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Coupler {
        get_currents: get_resonator_currents,
        search: Some(Search {
            axis: SearchAxis::Currents,
            stride: STRIDE,
            // A resonator's fitted dip shows the coupler's push far from a crossing, which its curve
            // is fitted through.
            strategy: Strategy::Fit,
            refine: refine_resonators,
            predict: predict_resonators,
            get_levels: get_resonator_levels,
        }),
    },
    keeps_fields: &[],
    get_inputs: None,
    settings: &[
        "frequency_span",
        "frequency_points",
        "current_start",
        "current_stop",
        "current_points",
        "coarse_stride",
        "search",
    ],
    get_points: resonator_spectroscopy::get_points,
    analyse: analyse_resonators,
    stored: &[
        (
            "control_resonator_crossing_points",
            "control_resonator_crossing_points",
        ),
        (
            "target_resonator_crossing_points",
            "target_resonator_crossing_points",
        ),
        ("resonator_sweep_currents", "resonator_sweep_currents"),
    ],
};

pub const COUPLER_ANTICROSSING: Node = Node {
    name: "coupler_anticrossing",
    program: include_str!("../qubit_01_spectroscopy/program.qasm"),
    sweeps: &["spec_amplitudes", "spec_frequencies"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["qubit_01_spectroscopy"],
    needs: &[
        "clock_freqs:f01",
        "spec:spec_duration",
        "spec:spec_ampl_optimal",
    ],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Coupler {
        get_currents: get_qubit_currents,
        search: Some(Search {
            axis: SearchAxis::Currents,
            stride: STRIDE,
            // A qubit's peak moves by whole steps of frequency, too coarse to show the push far from a
            // crossing that `fit` needs.
            strategy: Strategy::Coarse,
            refine: refine_qubits,
            predict: predict_qubits,
            get_levels: get_qubit_levels,
        }),
    },
    keeps_fields: &[],
    get_inputs: None,
    settings: &[
        "frequency_span",
        "frequency_points",
        "current_start",
        "current_stop",
        "current_points",
        "coarse_stride",
        "search",
    ],
    get_points: get_qubit_sweeps,
    analyse: analyse_qubits,
    stored: &[
        (
            "control_qubit_crossing_points",
            "control_qubit_crossing_points",
        ),
        (
            "target_qubit_crossing_points",
            "target_qubit_crossing_points",
        ),
        ("control_qubit_currents", "control_qubit_currents"),
        ("control_qubit_frequencies", "control_qubit_frequencies"),
        (
            "control_qubit_frequency_step",
            "control_qubit_frequency_step",
        ),
        ("target_qubit_currents", "target_qubit_currents"),
        ("target_qubit_frequencies", "target_qubit_frequencies"),
        ("target_qubit_frequency_step", "target_qubit_frequency_step"),
    ],
};

/// `coupler_anticrossing` by another name, after `resonator_spectroscopy_vs_current`, as tergite-tuner's.
pub const QUBIT_SPECTROSCOPY_VS_CURRENT: Node = Node {
    name: "qubit_spectroscopy_vs_current",
    depends_on: &["resonator_spectroscopy_vs_current", "qubit_01_spectroscopy"],
    ..COUPLER_ANTICROSSING
};

/// The keys of a coupler's control and target qubit in the dataset, from their variables' attributes.
pub(super) fn get_roles(dataset: &Dataset, coupler: &str) -> Result<[String; 2], Error> {
    Ok([
        get_role_key(dataset, coupler, "control")?,
        get_role_key(dataset, coupler, "target")?,
    ])
}

/// Each list of crossings, as fits `<name>[]`, its length, and `<name>[<index>]`, each crossing.
pub(super) fn get_list_fits<const N: usize>(lists: [(&str, Vec<f64>); N]) -> Fits {
    let mut fits = Fits::new();
    for (name, crossings) in lists {
        let fit = |value| Fit { value, error: None };
        fits.insert(format!("{name}[]"), fit(crossings.len() as f64));
        for (index, crossing) in crossings.into_iter().enumerate() {
            fits.insert(format!("{name}[{index}]"), fit(crossing));
        }
    }
    fits
}

pub fn analyse_resonators(dataset: &Dataset, coupler: &str) -> Result<Fits, Error> {
    let [control, target] = get_roles(dataset, coupler)?;
    let control_crossings = get_resonator_crossings(dataset, &control)?;
    let target_crossings = get_resonator_crossings(dataset, &target)?;
    let mut fits = get_list_fits([
        ("control_resonator_crossing_points", control_crossings),
        ("target_resonator_crossing_points", target_crossings),
    ]);
    // The currents swept, the lowest, the highest and the grid's step, so that `coupler_dc_spectroscopy`
    // knows where a crossing would have been seen.
    let rows = get_rows(dataset, &control, 2)?;
    let swept = vec![
        rows.currents[0],
        rows.currents[rows.currents.len() - 1],
        rows.step,
    ];
    fits.extend(get_list_fits([("resonator_sweep_currents", swept)]));
    Ok(fits)
}

/// Each resonator's resonance at each current, and the jump the analysis looks for.
pub fn get_resonator_levels(dataset: &Dataset, coupler: &str) -> Result<Vec<Levels>, Error> {
    (get_roles(dataset, coupler)?.iter())
        .map(|element| {
            let rows = get_rows(dataset, element, 2)?;
            Ok(Levels {
                found: get_resonances(&rows),
                threshold: RESONATOR_JUMP[0] * rows.span,
            })
        })
        .collect()
}

/// Each qubit's peak at each current, and the jump the analysis looks for.
pub fn get_qubit_levels(dataset: &Dataset, coupler: &str) -> Result<Vec<Levels>, Error> {
    (get_roles(dataset, coupler)?.iter())
        .map(|element| {
            let (found, threshold) = get_peaks(&get_rows(dataset, element, 3)?);
            Ok(Levels { found, threshold })
        })
        .collect()
}

/// The intervals of `resonator_spectroscopy_vs_current`'s search to measure in full: see [`get_unsettled`].
pub fn refine_resonators(
    dataset: &Dataset,
    coupler: &str,
    step: f64,
) -> Result<Vec<[f64; 2]>, Error> {
    let mut intervals = Vec::new();
    for element in get_roles(dataset, coupler)? {
        let rows = get_rows(dataset, &element, 2)?;
        let threshold = RESONATOR_JUMP[0] * rows.span;
        intervals.extend(get_unsettled(
            rows.currents,
            &get_resonances(&rows),
            threshold,
            step,
        ));
    }
    Ok(intervals)
}

/// The intervals of `coupler_anticrossing`'s search to measure in full: see [`get_unsettled`].
pub fn refine_qubits(dataset: &Dataset, coupler: &str, step: f64) -> Result<Vec<[f64; 2]>, Error> {
    let mut intervals = Vec::new();
    for element in get_roles(dataset, coupler)? {
        let rows = get_rows(dataset, &element, 3)?;
        let (found, threshold) = get_peaks(&rows);
        intervals.extend(get_unsettled(rows.currents, &found, threshold, step));
    }
    Ok(intervals)
}

/// The currents at which the coupler's SQUID curve, fitted through how far it pushes each resonator, crosses
/// their qubits and themselves.
pub fn predict_resonators(dataset: &Dataset, coupler: &str) -> Result<Vec<f64>, Error> {
    let elements = get_roles(dataset, coupler)?;
    let rows = (elements.iter())
        .map(|element| get_rows(dataset, element, 2))
        .collect::<Result<Vec<_>, Error>>()?;
    let found: Vec<Vec<f64>> = rows.iter().map(get_resonances).collect();
    let series: Vec<squid::Series> = (rows.iter().zip(&found))
        .map(|(rows, found)| squid::Series {
            currents: rows.currents,
            found,
        })
        .collect();
    squid::predict(&series)
}

/// The currents at which the coupler's SQUID curve, fitted through how far it pushes each qubit, crosses
/// them.
pub fn predict_qubits(dataset: &Dataset, coupler: &str) -> Result<Vec<f64>, Error> {
    let elements = get_roles(dataset, coupler)?;
    let rows = (elements.iter())
        .map(|element| get_rows(dataset, element, 3))
        .collect::<Result<Vec<_>, Error>>()?;
    let found: Vec<Vec<f64>> = rows.iter().map(|rows| get_peaks(rows).0).collect();
    let series: Vec<squid::Series> = (rows.iter().zip(&found))
        .map(|(rows, found)| squid::Series {
            currents: rows.currents,
            found,
        })
        .collect();
    squid::predict(&series)
}

pub fn get_unsettled(currents: &[f64], found: &[f64], threshold: f64, step: f64) -> Vec<[f64; 2]> {
    let count = currents.len().saturating_sub(1);
    let changes = Changes {
        currents,
        values: (0..count)
            .map(|index| found[index + 1] - found[index])
            .collect(),
        threshold,
        step,
    };
    (0..count)
        .filter(|&index| changes.is_unsettled(index))
        .map(|index| [currents[index], currents[index + 1]])
        .collect()
}

pub fn analyse_qubits(dataset: &Dataset, coupler: &str) -> Result<Fits, Error> {
    let [control, target] = get_roles(dataset, coupler)?;
    let mut fits = Fits::new();
    for (element, role) in [(&control, "control"), (&target, "target")] {
        fits.extend(get_qubit_fits(dataset, element, role)?);
    }
    Ok(fits)
}

/// The currents between which the frequency goes from one side of its median to the other by more than
/// `threshold`, of those where it is found, each the middle of the two; those within `width` of the first
/// of a group are one crossing, its group's mean.
pub fn get_sides_crossed(
    currents: &[f64],
    frequencies: &[f64],
    threshold: f64,
    width: f64,
) -> Vec<f64> {
    let is_neighbour = get_neighbours(currents);
    let found: Vec<Found> = (get_points_of(currents, frequencies).into_iter())
        .filter(|(_, _, frequency)| frequency.is_finite())
        .collect();
    let Some(median) = get_median(frequencies) else {
        return Vec::new();
    };
    let mut crossings: Vec<Vec<f64>> = Vec::new();
    for pair in found.windows(2) {
        let ((start, first, before), (stop, second, after)) = (pair[0], pair[1]);
        if is_neighbour(start, stop)
            && (before - median) * (after - median) < 0.0
            && (after - before).abs() > threshold
        {
            let middle = (first + second) / 2.0;
            match crossings.last_mut() {
                Some(group) if middle - group[0] <= width => group.push(middle),
                _ => crossings.push(vec![middle]),
            }
        }
    }
    crossings.iter().map(|group| get_mean(group)).collect()
}

pub fn get_crossing_currents(
    currents: &[f64],
    frequencies: &[f64],
    thresholds: [f64; 3],
) -> Vec<f64> {
    let [threshold, spurious, min_interval] = thresholds;
    let is_neighbour = get_neighbours(currents);
    let mut found = get_points_of(currents, frequencies);
    fill_lone_gaps(&mut found, currents, spurious);
    found.retain(|(_, _, frequency)| frequency.is_finite());
    let mut crossings = Vec::new();
    let mut group: Vec<f64> = Vec::new();
    for pair in found.windows(2) {
        let ((start, first, before), (stop, second, after)) = (pair[0], pair[1]);
        if is_neighbour(start, stop) && (after - before).abs() > threshold {
            if let Some(start) = group.first()
                && (second - start > min_interval || group.last() != Some(&first))
            {
                crossings.push(get_mean(&group));
                group.clear();
            }
            for current in [first, second] {
                if !group.contains(&current) {
                    group.push(current);
                }
            }
        }
    }
    if !group.is_empty() {
        crossings.push(get_mean(&group));
    }
    crossings
}

/// `current_points` currents from `current_start` to `current_stop`, or tergite-tuner's.
fn get_currents(coupler: &str, record: &Record, default: [f64; 3]) -> Result<Vec<f64>, Error> {
    let start = get_number_or(record, coupler, "current_start", default[0])?;
    let stop = get_number_or(record, coupler, "current_stop", default[1])?;
    let points = get_points(record, coupler, "current_points", 2.0, default[2])?;
    if start >= stop {
        return Err(Error::invalid_input(format!(
            "{coupler} sweeps currents from {start} A to {stop} A: give a start below the stop"
        )));
    }
    Ok(get_linspace(start, stop, points))
}

fn get_resonator_currents(coupler: &str, record: &Record) -> Result<Vec<f64>, Error> {
    get_currents(coupler, record, RESONATOR_CURRENTS)
}

fn get_qubit_currents(coupler: &str, record: &Record) -> Result<Vec<f64>, Error> {
    get_currents(coupler, record, QUBIT_CURRENTS)
}

/// The qubit's `spec:spec_ampl_optimal`, and `frequency_points` frequencies over `frequency_span` around its
/// `clock_freqs:f01`: tergite-tuner's 71 over 6 MHz unless given.
fn get_qubit_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let amplitude = get_number(record, qubit, "spec:spec_ampl_optimal")?;
    let centre = get_number(record, qubit, "clock_freqs:f01")?;
    let span = get_number_or(record, qubit, "frequency_span", QUBIT_SPAN)?;
    let points = get_points(record, qubit, "frequency_points", 3.0, QUBIT_POINTS)?;
    if span <= 0.0 || span / 2.0 >= centre {
        return Err(Error::invalid_input(format!(
            "{qubit} sweeps {span} Hz around {centre} Hz: give a span above 0 that keeps every frequency above 0"
        )));
    }
    Ok(vec![
        vec![amplitude],
        get_linspace(centre - span / 2.0, centre + span / 2.0, points),
    ])
}

/// A qubit's sweep: its currents, its frequencies, a row of values of each current, and the span of
/// frequency and step of current.
// `'a`: the rows are slices of the dataset's values, not copies, so they cannot outlive the dataset.
struct Rows<'a> {
    currents: &'a [f64],
    frequencies: &'a [f64],
    rows: Vec<&'a [Complex64]>,
    span: f64,
    step: f64,
}

/// A qubit's sweep, from its variable over `count` axes, the first of them the currents, the last the
/// frequencies, and each between of one point.
// `'a`: the rows returned borrow from `dataset`, and not from `element`.
fn get_rows<'a>(dataset: &'a Dataset, element: &str, count: usize) -> Result<Rows<'a>, Error> {
    let (values, axes) = get_variable(dataset, element)?;
    if axes.len() != count {
        return Err(Error::invalid_input(format!(
            "y{element} is over {} axes, not {count}",
            axes.len()
        )));
    }
    let (currents, frequencies) = (axes[0], axes[count - 1]);
    if let Some(axis) = axes[1..count - 1].iter().find(|axis| axis.len() != 1) {
        return Err(Error::invalid_input(format!(
            "y{element} is over {} points of an axis between its currents and its frequencies: give 1, such as \
             one spectroscopy amplitude",
            axis.len()
        )));
    }
    let is_rising = |values: &[f64]| values.windows(2).all(|pair| pair[0] < pair[1]);
    if currents.len() < 2
        || frequencies.len() < 3
        || !is_rising(currents)
        || !is_rising(frequencies)
    {
        return Err(Error::invalid_input(format!(
            "y{element} is not over at least 2 currents and 3 frequencies, each rising"
        )));
    }
    let span = frequencies[frequencies.len() - 1] - frequencies[0];
    // The grid's step: the nearest neighbours', as a search measures a part of the grid.
    let step = (currents.windows(2))
        .map(|pair| pair[1] - pair[0])
        .fold(f64::INFINITY, f64::min);
    let rows = values.chunks(values.len() / currents.len()).collect();
    Ok(Rows {
        currents,
        frequencies,
        rows,
        span,
        step,
    })
}

/// Each current's resonance: the resonator's fitted dip, or NaN where none is found.
fn get_resonances(rows: &Rows) -> Vec<f64> {
    (rows.rows.iter())
        .map(
            |row| match resonator_spectroscopy::analyse_s21(rows.frequencies, row) {
                Ok(fits) => fits["frequency"].value,
                Err(_) => f64::NAN,
            },
        )
        .collect()
}

/// Each current's peak, where it stands clear of the noise, or NaN; and how far it must jump to be a
/// crossing.
fn get_peaks(rows: &Rows) -> (Vec<f64>, f64) {
    let found = (rows.rows.iter())
        .map(|row| match get_peak(row) {
            (index, height) if height >= MIN_PEAK => rows.frequencies[index],
            _ => f64::NAN,
        })
        .collect();
    let frequency_step = rows.span / (rows.frequencies.len() - 1) as f64;
    let [part, steps, _] = QUBIT_JUMP;
    (found, (part * rows.span).max(steps * frequency_step))
}

/// The key in the dataset of the coupler's qubit of one `role`.
fn get_role_key(dataset: &Dataset, coupler: &str, role: &str) -> Result<String, Error> {
    for (name, variable) in &dataset.variables {
        if variable.attributes.get("coupler") == Some(&Value::from(coupler))
            && variable.attributes.get("role") == Some(&Value::from(role))
        {
            let key = (name.strip_prefix(super::common::VARIABLE_PREFIX)).unwrap_or(name);
            return Ok(key.to_string());
        }
    }
    Err(Error::invalid_input(format!(
        "the dataset has no {role} qubit of {coupler}"
    )))
}

/// Where one qubit's resonator jumps as the current sweeps. A resonator with no dip at any current fails.
fn get_resonator_crossings(dataset: &Dataset, element: &str) -> Result<Vec<f64>, Error> {
    let rows = get_rows(dataset, element, 2)?;
    let [jump, spurious, width] = RESONATOR_JUMP;
    let thresholds = [jump * rows.span, spurious * rows.span, width * rows.step];
    let found = get_resonances(&rows);
    if found.iter().all(|frequency| frequency.is_nan()) {
        return Err(Error::analysis_failed(format!(
            "{element} shows no resonator's dip at any current: no resonance is in the span"
        )));
    }
    Ok(get_crossing_currents(rows.currents, &found, thresholds))
}

/// One qubit's crossings, and its frequency at each current where its peak is found, and their step.
fn get_qubit_fits(dataset: &Dataset, element: &str, role: &str) -> Result<Fits, Error> {
    let rows = get_rows(dataset, element, 3)?;
    let (found, threshold) = get_peaks(&rows);
    let currents = rows.currents;
    let crossings = get_sides_crossed(currents, &found, threshold, QUBIT_JUMP[2] * rows.step);
    let (seen, frequencies): (Vec<f64>, Vec<f64>) = (currents.iter().zip(&found))
        .filter(|(_, frequency)| frequency.is_finite())
        .map(|(current, frequency)| (*current, *frequency))
        .unzip();
    if seen.is_empty() {
        return Err(Error::analysis_failed(format!(
            "{element} shows no peak at any current: no transition is in the span"
        )));
    }
    let mut fits = get_list_fits([
        (&format!("{role}_qubit_crossing_points"), crossings),
        (&format!("{role}_qubit_currents"), seen),
        (&format!("{role}_qubit_frequencies"), frequencies),
    ]);
    let step = rows.span / (rows.frequencies.len() - 1).max(1) as f64;
    fits.insert(
        format!("{role}_qubit_frequency_step"),
        Fit {
            value: step,
            error: None,
        },
    );
    Ok(fits)
}

/// A current's place in the sweep, the current, and the frequency found there.
type Found = (usize, f64, f64);

fn get_points_of(currents: &[f64], frequencies: &[f64]) -> Vec<Found> {
    (currents.iter().zip(frequencies).enumerate())
        .map(|(index, (current, frequency))| (index, *current, *frequency))
        .collect()
}

/// Gives a lone frequency not found between two found within `spurious` of each other their mean.
fn fill_lone_gaps(found: &mut [Found], currents: &[f64], spurious: f64) {
    let is_neighbour = get_neighbours(currents);
    for index in 1..found.len().saturating_sub(1) {
        let (before, after) = (found[index - 1].2, found[index + 1].2);
        if found[index].2.is_nan()
            && is_neighbour(index - 1, index + 1)
            && (before - after).abs() < spurious
        {
            found[index].2 = (before + after) / 2.0;
        }
    }
}

/// Whether the currents at two indices have every current of the grid between them in the dataset: the
/// grid's step is the nearest neighbours', as a search measures a part of the grid. A dataset of the whole
/// grid has every one; a search's has those its search measured.
// `impl Fn` returns a closure; `+ '_` says it reads `currents`, so it cannot outlive them.
fn get_neighbours(currents: &[f64]) -> impl Fn(usize, usize) -> bool + '_ {
    let step = (currents.windows(2))
        .map(|pair| pair[1] - pair[0])
        .fold(f64::INFINITY, f64::min);
    move |start: usize, stop: usize| {
        ((currents[stop] - currents[start]) / step).round() as usize <= stop - start
    }
}

/// The median of the frequencies found, if any.
fn get_median(frequencies: &[f64]) -> Option<f64> {
    let mut sorted: Vec<f64> = (frequencies.iter().copied())
        .filter(|frequency| frequency.is_finite())
        .collect();
    sorted.sort_by(f64::total_cmp);
    let middle = sorted.len() / 2;
    match sorted.len() {
        0 => None,
        count if count % 2 == 0 => Some((sorted[middle - 1] + sorted[middle]) / 2.0),
        _ => Some(sorted[middle]),
    }
}

fn get_mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// The change of a level's frequency over each interval between neighbouring currents, NaN where it is not
/// found at an end, and what a change is held against.
// `'a`: the currents are the caller's, borrowed.
struct Changes<'a> {
    currents: &'a [f64],
    values: Vec<f64>,
    threshold: f64,
    step: f64,
}

impl Changes<'_> {
    /// How large a change over the interval counts.
    fn get_limit(&self, index: usize) -> f64 {
        PUSH * self.threshold * self.step / (self.currents[index + 1] - self.currents[index])
    }

    fn get(&self, index: Option<usize>) -> Option<f64> {
        self.values.get(index?).copied()
    }

    /// The changes over the intervals before and after.
    fn get_sides(&self, index: usize) -> (Option<f64>, Option<f64>) {
        (self.get(index.checked_sub(1)), self.get(Some(index + 1)))
    }

    /// Whether a change opposes each change beside it that is found, of which there is at least one.
    fn is_jump(&self, index: usize) -> bool {
        let here = self.values[index];
        let (before, after) = self.get_sides(index);
        let found: Vec<f64> = [before, after]
            .into_iter()
            .flatten()
            .filter(|side| !side.is_nan())
            .collect();
        here.abs() > self.get_limit(index)
            && !found.is_empty()
            && found.iter().all(|side| side * here < 0.0)
    }

    /// Whether the trend turns between the interval's two sides and neither is a jump.
    fn is_turn(&self, index: usize) -> bool {
        let (Some(before), Some(after)) = self.get_sides(index) else {
            return false;
        };
        before * after < 0.0
            && before.abs().max(after.abs()) > self.get_limit(index)
            && !self.is_jump(index - 1)
            && !self.is_jump(index + 1)
    }

    /// Whether a crossing the grid would find may be within the interval, more than a step of the grid wide.
    fn is_unsettled(&self, index: usize) -> bool {
        let width = (self.currents[index + 1] - self.currents[index]) / self.step;
        let is_lost = self.values[index].is_nan();
        width > 1.5 && (is_lost || self.is_jump(index) || self.is_turn(index))
    }
}
