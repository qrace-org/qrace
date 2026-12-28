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

//! `ro_frequency_two_state_optimization`: the readout frequency at which the resonator's response to the
//! qubit in state 0 and in state 1 lies furthest apart.

use num_complex::Complex64;

use super::common::{
    check_finite, check_span, get_fit_without_error, get_linspace_around, get_points, get_variable,
    get_vertex,
};
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::state::{Record, get_number};
use crate::{Error, Fits};

/// tergite-tuner's number of frequencies.
const DEFAULT_POINTS: f64 = 91.0;

pub const NODE: Node = Node {
    name: "ro_frequency_two_state_optimization",
    program: include_str!("program.qasm"),
    sweeps: &["qubit_states", "ro_opt_frequencies"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["resonator_spectroscopy_1"],
    needs: &[
        "clock_freqs:f01",
        "rxy:duration",
        "rxy:amp180",
        "extended_clock_freqs:readout_1",
    ],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["frequency_span", "frequency_points"],
    get_points: get_sweeps,
    analyse,
    stored: &[("frequency", "extended_clock_freqs:readout_2state_opt")],
};

/// States 0 and 1, and `frequency_points` frequencies over `frequency_span`, one chip's, around the middle
/// of the resonator's frequencies with the qubit in each. tergite-tuner centres them on its
/// `VNA_frequency`.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let ground = get_number(record, qubit, "clock_freqs:readout")?;
    let excited = get_number(record, qubit, "extended_clock_freqs:readout_1")?;
    let centre = (ground + excited) / 2.0;
    let span = get_number(record, qubit, "frequency_span")?;
    let points = get_points(record, qubit, "frequency_points", 3.0, DEFAULT_POINTS)?;
    check_span(qubit, span, centre)?;
    let frequencies = get_linspace_around(centre, span, points);
    Ok(vec![vec![0.0, 1.0], frequencies])
}

/// `frequency`: where S21 with the qubit in state 1 lies furthest from S21 with it in state 0, refined by a
/// parabola through the furthest point and its neighbours; tergite-tuner takes the furthest point. `distance`
/// is how far apart they are there.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    let responses = get_responses(dataset, qubit, &[0.0, 1.0])?;
    let distances: Vec<f64> = (responses.states.iter())
        .map(|states| (states[1] - states[0]).norm())
        .collect();
    get_furthest(&responses.frequencies, &distances)
}

/// S21 over the frequencies: at each, that of each state.
pub(super) struct Responses {
    pub(super) frequencies: Vec<f64>,
    pub(super) states: Vec<Vec<Complex64>>,
}

/// The responses of a dataset over `states` and at least 3 frequencies.
pub(super) fn get_responses(
    dataset: &Dataset,
    qubit: &str,
    states: &[f64],
) -> Result<Responses, Error> {
    let (values, axes) = get_variable(dataset, qubit)?;
    let [found, frequencies] = axes.as_slice() else {
        return Err(Error::invalid_input(format!(
            "y{qubit} is not over states and frequencies"
        )));
    };
    if *found != states || frequencies.len() < 3 {
        return Err(Error::invalid_input(format!(
            "y{qubit} is over states {found:?} and {} frequencies: give states {states:?}, and at least 3 \
             frequencies",
            frequencies.len()
        )));
    }
    check_finite(values, qubit, "value")?;
    let count = frequencies.len();
    let mut at_frequencies = Vec::with_capacity(count);
    for point in 0..count {
        let at_states = (0..states.len())
            .map(|state| values[state * count + point])
            .collect();
        at_frequencies.push(at_states);
    }
    Ok(Responses {
        frequencies: frequencies.to_vec(),
        states: at_frequencies,
    })
}

/// The `frequency` at which the states' `distances` are greatest, refined by a parabola through it and its
/// neighbours, and that `distance`.
pub(super) fn get_furthest(frequencies: &[f64], distances: &[f64]) -> Result<Fits, Error> {
    let (index, distance) = (distances.iter().copied().enumerate())
        .max_by(|(_, a), (_, b)| a.total_cmp(b))
        .unwrap_or((0, 0.0));
    if distances.iter().all(|other| *other == distance) {
        return Err(Error::analysis_failed(
            "the states lie as far apart at every frequency, so none tells them apart best",
        ));
    }
    if index == 0 || index == frequencies.len() - 1 {
        return Err(Error::analysis_failed(format!(
            "the states lie furthest apart at the sweep's end, {} Hz: the best frequency may be beyond it",
            frequencies[index]
        )));
    }
    let frequency = get_vertex(
        &frequencies[index - 1..=index + 1],
        &distances[index - 1..=index + 1],
    );
    Ok([
        ("frequency".to_string(), get_fit_without_error(frequency)),
        ("distance".to_string(), get_fit_without_error(distance)),
    ]
    .into())
}
