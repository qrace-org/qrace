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

use super::common::{check_span, get_steps};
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
    let count = super::common::get_points(
        record,
        qubit,
        "frequency_points",
        MIN_POINTS,
        DEFAULT_POINTS,
    )?;
    check_span(qubit, span, centre)?;
    let step = span / (count - 1) as f64;
    Ok(vec![get_steps(centre - span / 2.0, step, count)])
}
