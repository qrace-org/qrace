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

//! `rabi_oscillations_12`: the amplitude of each qubit's pi pulse from 1 to 2, from Rabi oscillations of a
//! qubit in 1.

use super::rabi_oscillations::{self, get_amplitudes};
use super::{Element, Node};
use crate::Error;
use crate::config::DeviceConfig;
use crate::state::Record;

/// tergite-tuner's last amplitude of the transition from 1 to 2, whose pi pulse is `1 / √2` of the one from 0 to
/// 1 of the same length.
const DEFAULT_LAST_AMPLITUDE: f64 = 0.8;

pub const NODE: Node = Node {
    name: "rabi_oscillations_12",
    program: include_str!("program.qasm"),
    sweeps: &["mw_amplitudes"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[("clock_freqs:readout", "extended_clock_freqs:readout_1")],
    depends_on: &["qubit_12_spectroscopy"],
    needs: &[
        "clock_freqs:f01",
        "rxy:duration",
        "rxy:amp180",
        "clock_freqs:f12",
        "extended_clock_freqs:readout_1",
        "r12:ef_duration",
    ],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["amplitude_points", "amplitude_max"],
    get_points: get_sweeps,
    analyse: rabi_oscillations::analyse,
    stored: &[("amp180", "r12:ef_amp180")],
};

/// The amplitudes of the drive from 1 to 2.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    get_amplitudes(qubit, record, DEFAULT_LAST_AMPLITUDE)
}
