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

//! `resonator_spectroscopy_2`: S21 over the readout frequency with the qubit in 2, whose dip is the resonator's
//! when the qubit is in its state 2.

use super::resonator_spectroscopy::{self, get_frequencies};
use super::{Element, Node};
use crate::Error;
use crate::config::DeviceConfig;
use crate::state::{Record, get_number};

pub const NODE: Node = Node {
    name: "resonator_spectroscopy_2",
    program: include_str!("program.qasm"),
    sweeps: &["ro_frequencies"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["motzoi_12_parameter"],
    needs: &[
        "clock_freqs:f01",
        "rxy:duration",
        "rxy:amp180",
        "clock_freqs:f12",
        "extended_clock_freqs:readout_1",
        "r12:ef_duration",
        "r12:ef_amp180",
    ],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["frequency_span", "frequency_points"],
    get_points: get_sweeps,
    analyse: resonator_spectroscopy::analyse,
    stored: &[
        ("frequency", "extended_clock_freqs:readout_2"),
        ("Ql", "Ql_2"),
        ("minimum", "resonator_minimum_2"),
    ],
};

/// `frequency_points` frequencies over `frequency_span` around where the dip in 2 is expected: as far from the
/// dip in 1 as that is from the dip in 0. tergite-tuner centres them on the resonator's `VNA_frequency`.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let ground = get_number(record, qubit, "clock_freqs:readout")?;
    let excited = get_number(record, qubit, "extended_clock_freqs:readout_1")?;
    get_frequencies(qubit, record, 2.0 * excited - ground)
}
