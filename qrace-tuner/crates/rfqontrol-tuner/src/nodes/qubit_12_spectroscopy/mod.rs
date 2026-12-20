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

//! `qubit_12_spectroscopy`: the frequency of each qubit's transition from 1 to 2, from a peak in the readout
//! as a drive of that frequency moves it from 1 to 2.

use super::qubit_01_spectroscopy::{self, get_spectroscopy_sweeps};
use super::{Element, Node};
use crate::Error;
use crate::config::DeviceConfig;
use crate::state::Record;

pub const NODE: Node = Node {
    name: "qubit_12_spectroscopy",
    program: include_str!("program.qasm"),
    sweeps: &["spec_amplitudes", "spec_frequencies"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[("clock_freqs:readout", "extended_clock_freqs:readout_1")],
    depends_on: &["resonator_spectroscopy_1"],
    needs: &[
        "clock_freqs:f01",
        "rxy:duration",
        "rxy:amp180",
        "clock_freqs:f12",
        "extended_clock_freqs:readout_1",
        "spec:spec_duration",
    ],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["frequency_span", "frequency_points", "spec_amplitudes"],
    get_points: get_sweeps,
    analyse: qubit_01_spectroscopy::analyse,
    stored: &[
        ("frequency", "clock_freqs:f12"),
        ("amplitude", "spec:spec_ampl_12_optimal"),
    ],
};

/// `spec_amplitudes`, which are one chip's, and `frequency_points` frequencies over `frequency_span` around
/// the qubit's `clock_freqs:f12`: its `VNA_f12_frequency` until a run finds it.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    get_spectroscopy_sweeps(qubit, record, "clock_freqs:f12")
}
