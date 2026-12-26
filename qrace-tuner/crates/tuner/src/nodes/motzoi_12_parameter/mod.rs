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

//! `motzoi_12_parameter`: the DRAG coefficient of each qubit's pulse from 1 to 2, which keeps pairs of pi pulses
//! from 1 to 2 and back, about x and against it, from moving the qubit out of 1.

use super::motzoi_parameter::{self, get_motzoi_sweeps};
use super::{Element, Node};
use crate::Error;
use crate::config::DeviceConfig;
use crate::state::Record;

/// tergite-tuner's coefficients of the transition from 1 to 2, from -0.2 to 0.4 over 41, and its repetitions.
const DEFAULTS: [f64; 3] = [-0.2, 0.4, 41.0];
const DEFAULT_REPETITIONS: [f64; 3] = [1.0, 5.0, 9.0];

pub const NODE: Node = Node {
    name: "motzoi_12_parameter",
    program: include_str!("program.qasm"),
    sweeps: &["X_repetitions", "mw_motzois"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[("clock_freqs:readout", "extended_clock_freqs:readout_1")],
    depends_on: &["ramsey_correction_12"],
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
    settings: &["motzoi_min", "motzoi_max", "motzoi_points", "x_repetitions"],
    get_points: get_sweeps,
    analyse: motzoi_parameter::analyse,
    stored: &[("motzoi", "r12:ef_motzoi")],
};

/// The repetitions and coefficients of the pulse from 1 to 2.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    get_motzoi_sweeps(qubit, record, DEFAULTS, &DEFAULT_REPETITIONS)
}
