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

//! `qubit_bring_up_spectroscopy`: S21 over a wide span of drive frequencies, for a qubit whose frequency is
//! known only roughly. `qubit_01_spectroscopy`'s program and analysis, with the amplitudes an outer sweep,
//! so that each run measures one amplitude's frequencies.

use super::Node;
use super::common::{get_linspace, get_number_or, get_numbers_or, get_points};
use super::qubit_01_spectroscopy;
use crate::Error;
use crate::config::DeviceConfig;
use crate::state::{Record, get_number};

/// tergite-tuner's: 701 frequencies over 500 MHz, which a transmon's frequency before it is measured is
/// within.
const DEFAULT_POINTS: f64 = 701.0;
const DEFAULT_SPAN: f64 = 500e6;
/// tergite-tuner's amplitudes, a weak drive and a strong one.
const DEFAULT_AMPLITUDES: [f64; 2] = [0.008, 0.08];

pub const NODE: Node = Node {
    name: "qubit_bring_up_spectroscopy",
    program: include_str!("../qubit_01_spectroscopy/program.qasm"),
    sweeps: &["spec_amplitudes", "spec_frequencies"],
    outer_sweeps: 1,
    outer_fields: &[],
    depends_on: &["resonator_spectroscopy"],
    needs: &["clock_freqs:f01", "spec:spec_duration"],
    repetitions: 1024,
    keeps_shots: false,
    settings: &["frequency_span", "frequency_points", "spec_amplitudes"],
    get_points: get_sweeps,
    analyse: qubit_01_spectroscopy::analyse,
    stored: &[
        ("frequency", "clock_freqs:f01"),
        ("amplitude", "spec:spec_ampl_optimal"),
    ],
};

/// `spec_amplitudes`, and `frequency_points` frequencies over `frequency_span` around the qubit's
/// `clock_freqs:f01`: its `VNA_f01_frequency` until a run finds it.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let centre = get_number(record, qubit, "clock_freqs:f01")?;
    let span = get_number_or(record, qubit, "frequency_span", DEFAULT_SPAN)?;
    let points = get_points(record, qubit, "frequency_points", 3.0, DEFAULT_POINTS)?;
    if span <= 0.0 || span / 2.0 >= centre {
        return Err(Error::invalid_input(format!(
            "{qubit} sweeps {span} Hz around {centre} Hz: give a span above 0 that keeps every frequency above 0"
        )));
    }
    let amplitudes = get_numbers_or(record, qubit, "spec_amplitudes", &DEFAULT_AMPLITUDES)?;
    if let Some(amplitude) = amplitudes
        .iter()
        .find(|amplitude| !(-1.0..=1.0).contains(*amplitude))
    {
        return Err(Error::invalid_input(format!(
            "{qubit} spec_amplitudes has {amplitude}, beyond full scale"
        )));
    }
    let frequencies = get_linspace(centre - span / 2.0, centre + span / 2.0, points);
    Ok(vec![amplitudes, frequencies])
}
