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

//! `t2_echo`: how long the qubit keeps its phase with an echo, which undoes a dephasing that does not
//! change. A half pi pulse, half the delay, a pi pulse, half the delay, a half pi pulse, and the readout.

use super::coherence::{self, Decay};
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::state::Record;
use crate::{Error, Fits};

pub const NODE: Node = Node {
    name: "t2_echo",
    program: include_str!("program.qasm"),
    sweeps: &["delays"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["t2"],
    needs: &["clock_freqs:f01", "rxy:duration", "rxy:amp180", "t1_time"],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["delays"],
    get_points: get_sweeps,
    analyse,
    stored: &[("time", "t2_echo_time")],
};

/// The delays between the two half pi pulses.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    Ok(vec![
        // Its program waits half of each.
        coherence::get_delays_from_t1(record, qubit, 2.0 * coherence::NANOSECOND)?,
    ])
}

/// `time`: T2 echo in microseconds, an exponential decay's.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    coherence::analyse(dataset, qubit, Decay::Exponential)
}
