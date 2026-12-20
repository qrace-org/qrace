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

//! `ro_frequency_three_state_optimization`: the readout frequency at which the resonator's responses to the
//! qubit in 0, 1 and 2 lie furthest apart.

use num_complex::Complex64;

use super::common::get_linspace;
use super::common::get_points;
use super::ro_frequency_two_state_optimization::get_furthest;
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::state::{Record, get_number};
use crate::{Error, Fits};

/// tergite-tuner's number of frequencies.
const DEFAULT_POINTS: f64 = 91.0;

pub const NODE: Node = Node {
    name: "ro_frequency_three_state_optimization",
    program: include_str!("program.qasm"),
    sweeps: &["qubit_states", "ro_opt_frequencies"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["resonator_spectroscopy_2"],
    needs: &[
        "clock_freqs:f01",
        "rxy:duration",
        "rxy:amp180",
        "clock_freqs:f12",
        "r12:ef_duration",
        "r12:ef_amp180",
        "extended_clock_freqs:readout_2",
    ],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["frequency_span", "frequency_points"],
    get_points: get_sweeps,
    analyse,
    stored: &[("frequency", "extended_clock_freqs:readout_3state_opt")],
};

/// States 0, 1 and 2, and `frequency_points` frequencies over `frequency_span`, one chip's, around the middle
/// of the resonator's frequencies with the qubit in 0 and in 2. tergite-tuner centres them on its
/// `VNA_frequency`.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let ground = get_number(record, qubit, "clock_freqs:readout")?;
    let second = get_number(record, qubit, "extended_clock_freqs:readout_2")?;
    let centre = (ground + second) / 2.0;
    let span = get_number(record, qubit, "frequency_span")?;
    let points = get_points(record, qubit, "frequency_points", 3.0, DEFAULT_POINTS)?;
    if span <= 0.0 || span / 2.0 >= centre {
        return Err(Error::invalid_input(format!(
            "{qubit} sweeps {span} Hz around {centre} Hz: give a span above 0 that keeps every frequency above 0"
        )));
    }
    let frequencies = get_linspace(centre - span / 2.0, centre + span / 2.0, points);
    Ok(vec![vec![0.0, 1.0, 2.0], frequencies])
}

/// `frequency`: where the states' S21 lie furthest apart, as tergite-tuner weighs them:
/// `(|S0 - S1| + 2 |S1 - S2| + |S2 - S0|) / 4`, the pair of 1 and 2, nearest, twice. `distance` is that
/// there.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    get_furthest(
        dataset,
        qubit,
        &[0.0, 1.0, 2.0],
        |states: &[Complex64]| {
            ((states[0] - states[1]).norm()
                + 2.0 * (states[1] - states[2]).norm()
                + (states[2] - states[0]).norm())
                / 4.0
        },
    )
}
