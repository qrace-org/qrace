// This code is part of qrace.
//
// (C) Copyright Eleftherios Moschandreou 2023, 2024, 2025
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
// Modified from tergite_tuner/lib/nodes/coupler/spectroscopy of tergite-tuner.

//! The spectroscopies of a coupler's qubits as its current sweeps: `resonator_spectroscopy_vs_current`,
//! `coupler_anticrossing` and `qubit_spectroscopy_vs_current`. Where the coupler crosses a qubit, the qubit's
//! frequency, and its resonator's, jump.

use std::ops::Range;

use num_complex::Complex64;
use serde_json::Value;

use super::common::{
    check_span, get_fit_without_error, get_linspace, get_linspace_around, get_median,
    get_number_or, get_points, get_variable, is_rising,
};
use super::qubit_01_spectroscopy::get_peak;
use super::{Element, Levels, Node, Search, SearchAxis, Strategy, resonator_spectroscopy};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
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
/// The least part of a change that the changes on either side of it must be to be its trend.
const MIN_TREND: f64 = 0.25;
/// The narrowest interval between currents a search looks into, in steps of the grid: a narrower one has no
/// current of the grid inside it.
const MIN_UNSETTLED_WIDTH: f64 = 1.5;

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
            find_current: None,
            follows: None,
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

/// How the spectroscopies of the qubits search the currents.
const QUBIT_SEARCH: Search = Search {
    axis: SearchAxis::Currents,
    stride: STRIDE,
    // A qubit's peak moves by whole steps of frequency, too coarse to show the push far from a
    // crossing that `fit` needs.
    strategy: Strategy::Coarse,
    refine: refine_qubits,
    predict: predict_qubits,
    get_levels: get_qubit_levels,
    find_current: None,
    follows: None,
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
        search: Some(QUBIT_SEARCH),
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

/// `coupler_anticrossing` after `resonator_spectroscopy_vs_current`, as tergite-tuner's, but that its frequencies
/// follow each qubit: `coupler_dc_spectroscopy` fits how far the coupler pulls it.
pub const QUBIT_SPECTROSCOPY_VS_CURRENT: Node = Node {
    name: "qubit_spectroscopy_vs_current",
    depends_on: &["resonator_spectroscopy_vs_current", "qubit_01_spectroscopy"],
    element: Element::Coupler {
        get_currents: get_qubit_currents,
        search: Some(Search {
            follows: Some("clock_freqs:f01"),
            ..QUBIT_SEARCH
        }),
    },
    ..COUPLER_ANTICROSSING
};

/// Where each qubit's resonator jumps as the current sweeps, and the currents swept.
pub fn analyse_resonators(dataset: &Dataset, coupler: &str) -> Result<Fits, Error> {
    let [control, target] = get_roles(dataset, coupler)?;
    let control_crossings = get_resonator_crossings(dataset, &control)?;
    let target_crossings = get_resonator_crossings(dataset, &target)?;
    let mut fits = Fits::new();
    add_list_fits(
        &mut fits,
        "control_resonator_crossing_points",
        &control_crossings,
    );
    add_list_fits(
        &mut fits,
        "target_resonator_crossing_points",
        &target_crossings,
    );
    // The lowest and highest current and the grid's step, so that `coupler_dc_spectroscopy` knows where a
    // crossing would have been seen.
    let rows = get_rows(dataset, &control, 2)?;
    let swept = [
        rows.currents[0],
        rows.currents[rows.currents.len() - 1],
        rows.step,
    ];
    add_list_fits(&mut fits, "resonator_sweep_currents", &swept);
    Ok(fits)
}

/// Where each qubit's peak jumps as the current sweeps, and its frequency at each current.
pub fn analyse_qubits(dataset: &Dataset, coupler: &str) -> Result<Fits, Error> {
    let [control, target] = get_roles(dataset, coupler)?;
    let mut fits = Fits::new();
    for (element, role) in [(&control, "control"), (&target, "target")] {
        fits.extend(get_qubit_fits(dataset, element, role)?);
    }
    Ok(fits)
}

/// Each resonator's resonance at each current, and the jump the analysis looks for.
pub fn get_resonator_levels(dataset: &Dataset, coupler: &str) -> Result<Vec<Levels>, Error> {
    let mut levels = Vec::new();
    for element in get_roles(dataset, coupler)? {
        let rows = get_rows(dataset, &element, 2)?;
        levels.push(Levels {
            found: get_resonances(&rows),
            threshold: RESONATOR_JUMP[0] * rows.span,
        });
    }
    Ok(levels)
}

/// Each qubit's peak at each current, and the jump the analysis looks for.
pub fn get_qubit_levels(dataset: &Dataset, coupler: &str) -> Result<Vec<Levels>, Error> {
    let mut levels = Vec::new();
    for element in get_roles(dataset, coupler)? {
        let (found, threshold) = get_peaks(&get_rows(dataset, &element, 3)?);
        levels.push(Levels { found, threshold });
    }
    Ok(levels)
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
            &rows.currents,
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
        intervals.extend(get_unsettled(&rows.currents, &found, threshold, step));
    }
    Ok(intervals)
}

/// The currents at which the coupler's SQUID curve, fitted through how far it pushes each resonator, crosses
/// their qubits and themselves.
pub fn predict_resonators(dataset: &Dataset, coupler: &str) -> Result<Vec<f64>, Error> {
    let mut series = Vec::new();
    for element in get_roles(dataset, coupler)? {
        let rows = get_rows(dataset, &element, 2)?;
        let found = get_resonances(&rows);
        series.push(squid::Series {
            currents: rows.currents,
            found,
        });
    }
    squid::predict(&series)
}

/// The currents at which the coupler's SQUID curve, fitted through how far it pushes each qubit, crosses
/// them.
pub fn predict_qubits(dataset: &Dataset, coupler: &str) -> Result<Vec<f64>, Error> {
    let mut series = Vec::new();
    for element in get_roles(dataset, coupler)? {
        let rows = get_rows(dataset, &element, 3)?;
        let (found, _) = get_peaks(&rows);
        series.push(squid::Series {
            currents: rows.currents,
            found,
        });
    }
    squid::predict(&series)
}

/// The intervals between neighbouring currents measured, more than a step of the grid wide, that may hold a
/// crossing: where the frequency `found` is lost, jumps by the `threshold` of a crossing, or turns.
pub fn get_unsettled(currents: &[f64], found: &[f64], threshold: f64, step: f64) -> Vec<[f64; 2]> {
    let count = currents.len().saturating_sub(1);
    let changes = Changes {
        currents: currents.to_vec(),
        values: (0..count)
            .map(|index| found[index + 1] - found[index])
            .collect(),
        threshold,
        step,
    };
    let mut intervals = Vec::new();
    for index in 0..count {
        if changes.is_unsettled(index) {
            intervals.push([currents[index], currents[index + 1]]);
        }
    }
    intervals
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
    let grid_step = get_grid_step(currents);
    let mut points = get_current_points(currents, frequencies);
    points.retain(|point| point.frequency.is_finite());
    let finite: Vec<f64> = (frequencies.iter().copied())
        .filter(|frequency| frequency.is_finite())
        .collect();
    if finite.is_empty() {
        return Vec::new();
    }
    let median = get_median(&finite);
    let changes: Vec<f64> = (points.windows(2))
        .map(|pair| pair[1].frequency - pair[0].frequency)
        .collect();
    let mut crossings: Vec<Vec<f64>> = Vec::new();
    for (index, pair) in points.windows(2).enumerate() {
        let (before, after) = (&pair[0], &pair[1]);
        if is_neighbour(currents, grid_step, before.place, after.place)
            && (before.frequency - median) * (after.frequency - median) < 0.0
            && changes[index].abs() > threshold
            && !is_drift(&changes, index)
        {
            let middle = (before.current + after.current) / 2.0;
            match crossings.last_mut() {
                Some(group) if middle - group[0] <= width => group.push(middle),
                _ => crossings.push(vec![middle]),
            }
        }
    }
    crossings.iter().map(|group| get_mean(group)).collect()
}

/// Whether a change goes on from the one before it to the one after it, as a pull that grows does: a crossing
/// throws the frequency back against its trend.
fn is_drift(changes: &[f64], index: usize) -> bool {
    if index == 0 || index + 1 == changes.len() {
        return false;
    }
    let change = changes[index];
    let goes_on = |other: f64| other * change > 0.0 && other.abs() > MIN_TREND * change.abs();
    goes_on(changes[index - 1]) && goes_on(changes[index + 1])
}

/// The currents at which the frequency jumps between neighbouring currents. `thresholds` are how far it must
/// jump; how far apart a lone missing frequency's neighbours may be to fill it; and the widest group of
/// currents one crossing is, whose mean it is.
pub fn get_crossing_currents(
    currents: &[f64],
    frequencies: &[f64],
    thresholds: [f64; 3],
) -> Vec<f64> {
    let [threshold, spurious, min_interval] = thresholds;
    let grid_step = get_grid_step(currents);
    let mut points = get_current_points(currents, frequencies);
    fill_lone_gaps(&mut points, currents, grid_step, spurious);
    points.retain(|point| point.frequency.is_finite());
    let mut crossings = Vec::new();
    let mut group: Vec<f64> = Vec::new();
    for pair in points.windows(2) {
        let (before, after) = (&pair[0], &pair[1]);
        if is_neighbour(currents, grid_step, before.place, after.place)
            && (after.frequency - before.frequency).abs() > threshold
        {
            if let Some(start) = group.first()
                && (after.current - start > min_interval || group.last() != Some(&before.current))
            {
                crossings.push(get_mean(&group));
                group.clear();
            }
            for current in [before.current, after.current] {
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

/// The keys of a coupler's control and target qubit in the dataset, from their variables' attributes.
pub(super) fn get_roles(dataset: &Dataset, coupler: &str) -> Result<[String; 2], Error> {
    Ok([
        get_role_key(dataset, coupler, "control")?,
        get_role_key(dataset, coupler, "target")?,
    ])
}

/// Adds a list to the fits: `<name>[]`, its length, and `<name>[<index>]`, each of its items.
pub(super) fn add_list_fits(fits: &mut Fits, name: &str, items: &[f64]) {
    fits.insert(
        format!("{name}[]"),
        get_fit_without_error(items.len() as f64),
    );
    for (index, item) in items.iter().enumerate() {
        fits.insert(format!("{name}[{index}]"), get_fit_without_error(*item));
    }
}

/// The currents of `resonator_spectroscopy_vs_current`.
fn get_resonator_currents(coupler: &str, record: &Record) -> Result<Vec<f64>, Error> {
    get_currents(coupler, record, RESONATOR_CURRENTS)
}

/// The currents of `coupler_anticrossing`.
fn get_qubit_currents(coupler: &str, record: &Record) -> Result<Vec<f64>, Error> {
    get_currents(coupler, record, QUBIT_CURRENTS)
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
    check_span(qubit, span, centre)?;
    Ok(vec![
        vec![amplitude],
        get_linspace_around(centre, span, points),
    ])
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
    Ok(get_crossing_currents(&rows.currents, &found, thresholds))
}

/// One qubit's crossings, and its frequency at each current where its peak is found, and their step.
fn get_qubit_fits(dataset: &Dataset, element: &str, role: &str) -> Result<Fits, Error> {
    let rows = get_rows(dataset, element, 3)?;
    let (found, threshold) = get_peaks(&rows);
    let width = QUBIT_JUMP[2] * rows.step;
    let crossings = get_sides_crossed(&rows.currents, &found, threshold, width);
    let mut seen = Vec::new();
    let mut frequencies = Vec::new();
    for (current, frequency) in rows.currents.iter().zip(&found) {
        if frequency.is_finite() {
            seen.push(*current);
            frequencies.push(*frequency);
        }
    }
    if seen.is_empty() {
        return Err(Error::analysis_failed(format!(
            "{element} shows no peak at any current: no transition is in the span"
        )));
    }
    let mut fits = Fits::new();
    add_list_fits(
        &mut fits,
        &format!("{role}_qubit_crossing_points"),
        &crossings,
    );
    add_list_fits(&mut fits, &format!("{role}_qubit_currents"), &seen);
    add_list_fits(
        &mut fits,
        &format!("{role}_qubit_frequencies"),
        &frequencies,
    );
    fits.insert(
        format!("{role}_qubit_frequency_step"),
        get_fit_without_error(rows.frequency_step),
    );
    Ok(fits)
}

/// A qubit's sweep: its currents, its frequencies, a row of values of each current, the step of current, and the
/// step of frequency and the span of it measured at each current.
struct Rows {
    currents: Vec<f64>,
    frequencies: Vec<f64>,
    /// NaN at a frequency not measured at the row's current, where the sweep followed the qubit away from it.
    rows: Vec<Vec<Complex64>>,
    step: f64,
    frequency_step: f64,
    span: f64,
}

/// A qubit's sweep, from its variable over `count` axes, the first of them the currents, the last the
/// frequencies, and each between of one point.
fn get_rows(dataset: &Dataset, element: &str, count: usize) -> Result<Rows, Error> {
    let (values, axes) = get_variable(dataset, element)?;
    check_rows_axes(element, &axes, count)?;
    let (currents, frequencies) = (axes[0].to_vec(), axes[count - 1].to_vec());
    let rows: Vec<Vec<Complex64>> = (values.chunks(values.len() / currents.len()))
        .map(|row| row.to_vec())
        .collect();
    let frequency_step =
        (frequencies[frequencies.len() - 1] - frequencies[0]) / (frequencies.len() - 1) as f64;
    let measured = get_measured(&rows[0]).len();
    Ok(Rows {
        step: get_grid_step(&currents),
        currents,
        frequencies,
        rows,
        frequency_step,
        span: frequency_step * measured.saturating_sub(1) as f64,
    })
}

/// That the `count` axes are currents and frequencies, each rising, with only single points between.
fn check_rows_axes(element: &str, axes: &[&[f64]], count: usize) -> Result<(), Error> {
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
    if currents.len() < 2
        || frequencies.len() < 3
        || !is_rising(currents)
        || !is_rising(frequencies)
    {
        return Err(Error::invalid_input(format!(
            "y{element} is not over at least 2 currents and 3 frequencies, each rising"
        )));
    }
    Ok(())
}

/// Each current's resonance: the resonator's fitted dip, or NaN where none is found.
fn get_resonances(rows: &Rows) -> Vec<f64> {
    (rows.rows.iter())
        .map(
            |row| match resonator_spectroscopy::analyse_s21(&rows.frequencies, row) {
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
        .map(|row| {
            let measured = get_measured(row);
            match get_peak(&row[measured.clone()]) {
                (index, height) if height >= MIN_PEAK => rows.frequencies[measured.start + index],
                _ => f64::NAN,
            }
        })
        .collect();
    let [part, steps, _] = QUBIT_JUMP;
    (found, (part * rows.span).max(steps * rows.frequency_step))
}

/// The places of a row's frequencies that were measured, which are next to each other.
fn get_measured(row: &[Complex64]) -> Range<usize> {
    let is_measured = |value: &Complex64| !value.is_nan();
    let start = row.iter().position(is_measured).unwrap_or(0);
    let stop = row.iter().rposition(is_measured).map_or(0, |last| last + 1);
    start..stop
}

/// A current of the sweep and the frequency found there.
struct CurrentPoint {
    /// The current's place in the sweep.
    place: usize,
    current: f64,
    frequency: f64,
}

/// Each current with its place and its frequency.
fn get_current_points(currents: &[f64], frequencies: &[f64]) -> Vec<CurrentPoint> {
    (currents.iter().zip(frequencies).enumerate())
        .map(|(place, (current, frequency))| CurrentPoint {
            place,
            current: *current,
            frequency: *frequency,
        })
        .collect()
}

/// Gives a lone frequency not found between two found within `spurious` of each other their mean.
fn fill_lone_gaps(points: &mut [CurrentPoint], currents: &[f64], grid_step: f64, spurious: f64) {
    for index in 1..points.len().saturating_sub(1) {
        let (before, after) = (points[index - 1].frequency, points[index + 1].frequency);
        if points[index].frequency.is_nan()
            && is_neighbour(currents, grid_step, index - 1, index + 1)
            && (before - after).abs() < spurious
        {
            points[index].frequency = (before + after) / 2.0;
        }
    }
}

/// The grid's step: that of the nearest neighbours, as a search measures a part of the grid.
fn get_grid_step(currents: &[f64]) -> f64 {
    let mut step = f64::INFINITY;
    for pair in currents.windows(2) {
        step = step.min(pair[1] - pair[0]);
    }
    step
}

/// Whether the currents at two places have every current of the grid between them in the dataset. A dataset
/// of the whole grid has every one; a search's has those its search measured.
fn is_neighbour(currents: &[f64], grid_step: f64, start: usize, stop: usize) -> bool {
    ((currents[stop] - currents[start]) / grid_step).round() as usize <= stop - start
}

/// The mean of `values`: NaN of none.
fn get_mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// The change of a level's frequency over each interval between neighbouring currents, NaN where it is not
/// found at an end, and what a change is held against.
struct Changes {
    currents: Vec<f64>,
    values: Vec<f64>,
    threshold: f64,
    step: f64,
}

impl Changes {
    /// How large a change over the interval counts.
    fn get_limit(&self, index: usize) -> f64 {
        PUSH * self.threshold * self.step / (self.currents[index + 1] - self.currents[index])
    }

    /// The change over an interval, if there is one at the index.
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
        let mut found = Vec::new();
        for side in [before, after] {
            if let Some(side) = side
                && !side.is_nan()
            {
                found.push(side);
            }
        }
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
        width > MIN_UNSETTLED_WIDTH && (is_lost || self.is_jump(index) || self.is_turn(index))
    }
}
