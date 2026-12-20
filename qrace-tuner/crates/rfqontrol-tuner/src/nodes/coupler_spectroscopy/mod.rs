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
use super::{Element, Node, resonator_spectroscopy};
use crate::config::DeviceConfig;
use crate::fit::{Dataset, Fit};
use crate::state::{Record, get_number};
use crate::{Error, Fits};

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
    },
    keeps_fields: &[],
    get_inputs: None,
    settings: &[
        "frequency_span",
        "frequency_points",
        "current_start",
        "current_stop",
        "current_points",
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
    },
    keeps_fields: &[],
    get_inputs: None,
    settings: &[
        "frequency_span",
        "frequency_points",
        "current_start",
        "current_stop",
        "current_points",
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
    ],
};

/// `coupler_anticrossing` by another name, after `resonator_spectroscopy_vs_current`, as tergite-tuner's.
pub const QUBIT_SPECTROSCOPY_VS_CURRENT: Node = Node {
    name: "qubit_spectroscopy_vs_current",
    depends_on: &["resonator_spectroscopy_vs_current", "qubit_01_spectroscopy"],
    ..COUPLER_ANTICROSSING
};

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

/// The keys of a coupler's control and target qubit in the dataset, from their variables' attributes.
pub(super) fn get_roles(dataset: &Dataset, coupler: &str) -> Result<[String; 2], Error> {
    let get = |role: &str| {
        (dataset.variables.iter())
            .find(|(_, variable)| {
                variable.attributes.get("coupler") == Some(&Value::from(coupler))
                    && variable.attributes.get("role") == Some(&Value::from(role))
            })
            .map(|(name, _)| {
                (name.strip_prefix(super::common::VARIABLE_PREFIX))
                    .unwrap_or(name)
                    .to_string()
            })
            .ok_or_else(|| {
                Error::invalid_input(format!("the dataset has no {role} qubit of {coupler}"))
            })
    };
    Ok([get("control")?, get("target")?])
}

/// A qubit's sweep: its currents, its frequencies, a row of values of each current, and the span of
/// frequency and step of current.
struct Rows<'a> {
    currents: &'a [f64],
    frequencies: &'a [f64],
    rows: Vec<&'a [Complex64]>,
    span: f64,
    step: f64,
}

/// A qubit's sweep, from its variable over `count` axes, the first of them the currents, the last the
/// frequencies, and each between of one point.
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
    let step = (currents[currents.len() - 1] - currents[0]) / (currents.len() - 1) as f64;
    let rows = values.chunks(values.len() / currents.len()).collect();
    Ok(Rows {
        currents,
        frequencies,
        rows,
        span,
        step,
    })
}

/// Each list of crossings, as fits `<name>[]`, its length, and `<name>[<index>]`, each crossing.
pub(super) fn get_list_fits(lists: [(&str, Vec<f64>); 2]) -> Fits {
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

/// Where each of the coupler's resonators jumps as its current sweeps: the resonance of each current, then
/// tergite-tuner's crossings. A current whose dip is not found has none; a resonator with no dip at any
/// fails. A weak coupling moves the resonator too little to jump: the list is then empty, and
/// `coupler_anticrossing` finds the crossings by the qubits.
pub fn analyse_resonators(dataset: &Dataset, coupler: &str) -> Result<Fits, Error> {
    let [control, target] = get_roles(dataset, coupler)?;
    let get_crossings = |element: &str| -> Result<Vec<f64>, Error> {
        let Rows {
            currents,
            frequencies,
            rows,
            span,
            step,
        } = get_rows(dataset, element, 2)?;
        let [jump, spurious, width] = RESONATOR_JUMP;
        let thresholds = [jump * span, spurious * span, width * step];
        let found: Vec<f64> = (rows.iter())
            .map(|row| {
                resonator_spectroscopy::analyse_s21(frequencies, row)
                    .map_or(f64::NAN, |fits| fits["frequency"].value)
            })
            .collect();
        if found.iter().all(|frequency| frequency.is_nan()) {
            return Err(Error::analysis_failed(format!(
                "{element} shows no resonator's dip at any current: no resonance is in the span"
            )));
        }
        Ok(get_crossing_currents(currents, &found, thresholds))
    };
    Ok(get_list_fits([
        (
            "control_resonator_crossing_points",
            get_crossings(&control)?,
        ),
        ("target_resonator_crossing_points", get_crossings(&target)?),
    ]))
}

/// Where the coupler crosses each of its qubits as its current sweeps: the peak of each current, where it
/// stands clear of the noise; then where the peak goes from one side of its median to the other by at least
/// 4 steps of tergite-tuner's sweep's frequency, or of this one's if coarser, between currents where it is
/// found, gathered as tergite-tuner's.
///
/// The coupler pulls a qubit towards itself's far side as it nears, by up to its coupling at the crossing,
/// and to the other side past it: tergite-tuner's jump of a third of the span misses a crossing whose sides
/// are each less than that from the qubit. Only a span wider than about twice the coupling holds the qubit
/// on both sides. A qubit lost from the span through to an end of the sweep, with no crossing found, fails,
/// where tergite-tuner finds none.
pub fn analyse_qubits(dataset: &Dataset, coupler: &str) -> Result<Fits, Error> {
    let [control, target] = get_roles(dataset, coupler)?;
    let get_crossings = |element: &str| -> Result<Vec<f64>, Error> {
        let Rows {
            currents,
            frequencies,
            rows,
            span,
            step,
        } = get_rows(dataset, element, 3)?;
        let found: Vec<f64> = (rows.iter())
            .map(|row| match get_peak(row) {
                (index, height) if height >= MIN_PEAK => frequencies[index],
                _ => f64::NAN,
            })
            .collect();
        let frequency_step = span / (frequencies.len() - 1) as f64;
        let [part, steps, width] = QUBIT_JUMP;
        let threshold = (part * span).max(steps * frequency_step);
        let crossings = get_sides_crossed(currents, &found, threshold, width * step);
        let seen: Vec<f64> = (currents.iter().zip(&found))
            .filter(|(_, frequency)| frequency.is_finite())
            .map(|(current, _)| *current)
            .collect();
        let Some((first, last)) = seen.first().zip(seen.last()) else {
            return Err(Error::analysis_failed(format!(
                "{element} shows no peak at any current: no transition is in the span"
            )));
        };
        if crossings.is_empty()
            && seen.len() < currents.len()
            && (found[0].is_nan() || found[found.len() - 1].is_nan())
        {
            return Err(Error::analysis_failed(format!(
                "{element} leaves the span outside {first} A to {last} A, and no crossing is found: the \
                 coupler may push it farther than the span holds; widen frequency_span to about twice the \
                 coupling, with frequency_points as much more, or find the crossings with resonator_spectroscopy_vs_current"
            )));
        }
        Ok(crossings)
    };
    Ok(get_list_fits([
        ("control_qubit_crossing_points", get_crossings(&control)?),
        ("target_qubit_crossing_points", get_crossings(&target)?),
    ]))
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
    let found: Vec<(f64, f64)> = (currents.iter().copied())
        .zip(frequencies.iter().copied())
        .filter(|(_, frequency)| frequency.is_finite())
        .collect();
    let mut sorted: Vec<f64> = found.iter().map(|(_, frequency)| *frequency).collect();
    sorted.sort_by(f64::total_cmp);
    let Some(median) = (!sorted.is_empty()).then(|| {
        let middle = sorted.len() / 2;
        match sorted.len() % 2 {
            0 => (sorted[middle - 1] + sorted[middle]) / 2.0,
            _ => sorted[middle],
        }
    }) else {
        return Vec::new();
    };
    let mut crossings: Vec<Vec<f64>> = Vec::new();
    for pair in found.windows(2) {
        let ((first, before), (second, after)) = (pair[0], pair[1]);
        if (before - median) * (after - median) < 0.0 && (after - before).abs() > threshold {
            let middle = (first + second) / 2.0;
            match crossings.last_mut() {
                Some(group) if middle - group[0] <= width => group.push(middle),
                _ => crossings.push(vec![middle]),
            }
        }
    }
    (crossings.iter())
        .map(|group| group.iter().sum::<f64>() / group.len() as f64)
        .collect()
}

/// tergite-tuner's `find_crossing_currents`: the currents between which the frequency jumps by more than
/// `threshold`, gathered into groups no wider than `min_interval`, each crossing its group's mean. A lone
/// frequency not found between two found within `spurious` of each other is their mean. `thresholds` is
/// `[threshold, spurious, min_interval]`.
pub fn get_crossing_currents(
    currents: &[f64],
    frequencies: &[f64],
    thresholds: [f64; 3],
) -> Vec<f64> {
    let [threshold, spurious, min_interval] = thresholds;
    let mut found: Vec<(f64, f64)> = (currents.iter().copied())
        .zip(frequencies.iter().copied())
        .collect();
    for index in 1..found.len().saturating_sub(1) {
        let (before, after) = (found[index - 1].1, found[index + 1].1);
        if found[index].1.is_nan() && (before - after).abs() < spurious {
            found[index].1 = (before + after) / 2.0;
        }
    }
    found.retain(|(_, frequency)| frequency.is_finite());
    let mut crossings = Vec::new();
    let mut group: Vec<f64> = Vec::new();
    for pair in found.windows(2) {
        let ((first, before), (second, after)) = (pair[0], pair[1]);
        if (after - before).abs() > threshold {
            if let Some(start) = group.first()
                && second - start > min_interval
            {
                crossings.push(group.iter().sum::<f64>() / group.len() as f64);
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
        crossings.push(group.iter().sum::<f64>() / group.len() as f64);
    }
    crossings
}
