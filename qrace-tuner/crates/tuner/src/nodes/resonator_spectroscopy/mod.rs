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

//! `resonator_spectroscopy`: S21 over the readout frequency, whose dip is the resonator's.

mod analysis;

pub use analysis::{analyse, analyse_s21};

use super::{Element, Node};
use crate::Error;
use crate::config::DeviceConfig;
use crate::fit::models::resonator;
use crate::state::{Record, get_number};

/// tergite-tuner's number of points, which holds for any chip.
const DEFAULT_POINTS: f64 = 91.0;
/// The fewest points the resonator's model can be fitted to: one for each parameter.
const MIN_POINTS: f64 = resonator::PARAMETERS.len() as f64;

pub const NODE: Node = Node {
    name: "resonator_spectroscopy",
    program: include_str!("program.qasm"),
    sweeps: &["ro_frequencies"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &[],
    needs: &[],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["frequency_span", "frequency_points"],
    get_points,
    analyse,
    stored: &[
        ("frequency", "clock_freqs:readout"),
        ("Ql", "Ql"),
        ("minimum", "resonator_minimum"),
    ],
};

/// `frequency_points` frequencies over `frequency_span` around the qubit's readout frequency: its
/// resonator's `VNA_frequency` until a run finds the dip. The span is one chip's: the node configuration
/// gives it.
pub(super) fn get_points(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let centre = get_number(record, qubit, "clock_freqs:readout")?;
    get_frequencies(qubit, record, centre)
}

/// `frequency_points` frequencies over `frequency_span` around `centre`.
pub(super) fn get_frequencies(
    qubit: &str,
    record: &Record,
    centre: f64,
) -> Result<Vec<Vec<f64>>, Error> {
    let span = get_number(record, qubit, "frequency_span")?;
    let points = match record.get("frequency_points") {
        Some(_) => get_number(record, qubit, "frequency_points")?,
        None => DEFAULT_POINTS,
    };
    if !(MIN_POINTS..=super::MAX_POINTS).contains(&points) || points.fract() != 0.0 {
        return Err(Error::invalid_input(format!(
            "{qubit} frequency_points is {points}: give a whole number from {MIN_POINTS} to {}",
            super::MAX_POINTS
        )));
    }
    if span <= 0.0 || span / 2.0 >= centre {
        return Err(Error::invalid_input(format!(
            "{qubit} sweeps {span} Hz around {centre} Hz: give a span above 0 that keeps every frequency above 0"
        )));
    }
    let count = points as usize;
    let step = span / (count - 1) as f64;
    Ok(vec![
        (0..count)
            .map(|index| centre - span / 2.0 + step * index as f64)
            .collect(),
    ])
}
