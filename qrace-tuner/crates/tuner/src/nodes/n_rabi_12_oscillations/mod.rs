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

//! `n_rabi_12_oscillations`: each qubit's pi amplitude from 1 to 2 to a fraction of a percent, from many pi
//! pulses from 1 to 2 in a row.

use super::n_rabi_oscillations::{self, get_n_rabi_sweeps};
use super::{Element, Node};
use crate::Error;
use crate::config::DeviceConfig;
use crate::state::Record;

/// tergite-tuner's 31 amplitudes and repetitions of the transition from 1 to 2.
const DEFAULT_POINTS: f64 = 31.0;
const DEFAULT_REPETITIONS: [f64; 3] = [1.0, 5.0, 9.0];

pub const NODE: Node = Node {
    name: "n_rabi_12_oscillations",
    program: include_str!("program.qasm"),
    sweeps: &["X_repetitions", "mw_amplitudes"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[("clock_freqs:readout", "extended_clock_freqs:readout_1")],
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
    settings: &["amplitude_span", "amplitude_points", "x_repetitions"],
    get_points: get_sweeps,
    analyse: n_rabi_oscillations::analyse,
    stored: &[("amp180", "r12:ef_amp180")],
};

/// The repetitions, and amplitudes around the pi amplitude from 1 to 2.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    get_n_rabi_sweeps(
        qubit,
        record,
        "r12:ef_amp180",
        DEFAULT_POINTS,
        &DEFAULT_REPETITIONS,
    )
}
