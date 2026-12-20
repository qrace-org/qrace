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

use super::Node;
use crate::Error;
use crate::config::DeviceConfig;
use crate::state::{Record, get_number};

/// tergite-tuner's number of points, which holds for any chip.
const DEFAULT_POINTS: f64 = 91.0;

pub const NODE: Node = Node {
    name: "resonator_spectroscopy",
    program: include_str!("program.qasm"),
    sweep: "ro_frequencies",
    repetitions: 1024,
    get_points,
    analyse,
    stored: &[
        ("frequency", "clock_freqs:readout"),
        ("Ql", "Ql"),
        ("minimum", "resonator_minimum"),
    ],
};

/// `frequency_points` frequencies over `frequency_span` around the resonator's `VNA_frequency`. The span is
/// one chip's: the node configuration gives it.
fn get_points(qubit: &str, record: &Record, device: &DeviceConfig) -> Result<Vec<f64>, Error> {
    let resonator = device.resonators.get(qubit).ok_or_else(|| {
        Error::invalid_input(format!("the device configuration has no resonator {qubit}"))
    })?;
    let centre = get_number(resonator, qubit, "VNA_frequency")?;
    let span = get_number(record, qubit, "frequency_span")?;
    let points = match record.get("frequency_points") {
        Some(_) => get_number(record, qubit, "frequency_points")?,
        None => DEFAULT_POINTS,
    };
    if points < 2.0 || points.fract() != 0.0 || !span.is_finite() || span <= 0.0 {
        return Err(Error::invalid_input(format!(
            "{qubit} sweeps {points} points over {span} Hz: give at least 2 points over a span above 0"
        )));
    }
    let count = points as usize;
    let step = span / (count - 1) as f64;
    Ok((0..count)
        .map(|index| centre - span / 2.0 + step * index as f64)
        .collect())
}
