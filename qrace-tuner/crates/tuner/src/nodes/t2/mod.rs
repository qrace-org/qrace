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

//! `t2`: how long the qubit keeps its phase. Two half pi pulses a delay apart, and the readout.

use super::coherence::{self, Decay};
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::state::{Record, get_number};
use crate::{Error, Fits};

/// How many periods the fringes have over the delays: the drive is that far from the qubit.
const PERIODS: f64 = 5.0;

pub const NODE: Node = Node {
    name: "t2",
    program: include_str!("program.qasm"),
    sweeps: &["frequencies", "delays"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["t1"],
    needs: &["clock_freqs:f01", "rxy:duration", "rxy:amp180", "t1_time"],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["delays"],
    get_points: get_sweeps,
    analyse,
    stored: &[("time", "t2_time")],
};

/// The drive's frequency, five periods over the delays from the qubit's, and the delays.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let frequency = get_number(record, qubit, "clock_freqs:f01")?;
    let delays = coherence::get_delays_from_t1(record, qubit, coherence::NANOSECOND)?;
    let detuning = PERIODS / (delays[delays.len() - 1] - delays[0]);
    Ok(vec![vec![frequency + detuning], delays])
}

/// `time`: T2* in microseconds, the decay of Ramsey's fringes. The drive is set five periods over the sweep
/// from the qubit, so that they oscillate: at the qubit they would only decay, and their time could not
/// be told from their phase.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    coherence::analyse(dataset, qubit, Decay::Oscillating { periods: PERIODS })
}
