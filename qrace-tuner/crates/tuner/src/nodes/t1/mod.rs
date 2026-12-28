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

//! `t1`: how long the qubit stays excited. A pi pulse, a wait, and the readout.

use super::coherence::{self, Decay};
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::state::Record;
use crate::{Error, Fits};

/// tergite-tuner's delays, from 8 ns to 360 µs, closer at the start, where a decay changes most. Its float
/// ranges give 10.008 µs twice; it is here once.
const DEFAULT_DELAYS: [f64; 29] = [
    8e-9, 1.008e-6, 2.008e-6, 3.008e-6, 4.008e-6, 6.008e-6, 8.008e-6, 10.008e-6, 15.008e-6,
    20.008e-6, 25.008e-6, 30.008e-6, 35.008e-6, 40.008e-6, 50.008e-6, 60.008e-6, 70.008e-6,
    80.008e-6, 90.008e-6, 100.008e-6, 120.008e-6, 140.008e-6, 160.008e-6, 180.008e-6, 200.008e-6,
    240.008e-6, 280.008e-6, 320.008e-6, 360.008e-6,
];

pub const NODE: Node = Node {
    name: "t1",
    program: include_str!("program.qasm"),
    sweeps: &["delays"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["ramsey_correction"],
    needs: &["clock_freqs:f01", "rxy:duration", "rxy:amp180"],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["delays"],
    get_points: get_sweeps,
    analyse,
    stored: &[("time", "t1_time")],
};

/// The delays between the pi pulse and the readout.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    Ok(vec![coherence::get_delays(
        record,
        qubit,
        &DEFAULT_DELAYS,
        coherence::NANOSECOND,
    )?])
}

/// `time`: T1 in microseconds, an exponential decay's.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    coherence::analyse(dataset, qubit, Decay::Exponential)
}
