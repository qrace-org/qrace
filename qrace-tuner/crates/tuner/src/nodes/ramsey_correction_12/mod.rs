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

//! `ramsey_correction_12`: each qubit's frequency from 1 to 2 to a few kHz, from Ramsey fringes of a qubit in
//! 1 at drive frequencies about it.

use super::common::get_steps;
use super::ramsey_correction::{self, get_ramsey_sweeps};
use super::{Element, Node};
use crate::Error;
use crate::config::DeviceConfig;
use crate::state::Record;

/// tergite-tuner's delays of the transition from 1 to 2: from 4 ns, 64 ns apart, to under 2048 ns.
const FIRST_DELAY: f64 = 4e-9;
const DELAY_STEP: f64 = 64e-9;
const DELAYS: usize = 32;

pub const NODE: Node = Node {
    name: "ramsey_correction_12",
    program: include_str!("program.qasm"),
    sweeps: &["ramsey_frequencies", "ramsey_delays"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[("clock_freqs:readout", "extended_clock_freqs:readout_1")],
    depends_on: &["rabi_oscillations_12"],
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
    settings: &["detunings", "delays"],
    get_points: get_sweeps,
    analyse: ramsey_correction::analyse,
    stored: &[("frequency", "clock_freqs:f12")],
};

/// The drive's frequencies around the transition from 1 to 2, and the delays.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let delays = get_steps(FIRST_DELAY, DELAY_STEP, DELAYS);
    get_ramsey_sweeps(qubit, record, "clock_freqs:f12", &delays)
}
