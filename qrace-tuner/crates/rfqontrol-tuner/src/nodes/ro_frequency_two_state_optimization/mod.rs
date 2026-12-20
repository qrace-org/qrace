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

use super::common::{get_linspace, get_points, get_variable, get_vertex};
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::{Dataset, Fit};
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
    if span <= 0.0 || span / 2.0 >= centre {
        return Err(Error::invalid_input(format!(
            "{qubit} sweeps {span} Hz around {centre} Hz: give a span above 0 that keeps every frequency above 0"
        )));
    }
    let frequencies = get_linspace(centre - span / 2.0, centre + span / 2.0, points);
    Ok(vec![vec![0.0, 1.0], frequencies])
}

/// `frequency`: where S21 with the qubit in state 1 lies furthest from S21 with it in state 0, refined by a
/// parabola through the furthest point and its neighbours; tergite-tuner takes the furthest point. `distance`
/// is how far apart they are there.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    get_furthest(dataset, qubit, &[0.0, 1.0], |states| {
        (states[1] - states[0]).norm()
    })
}

/// The frequency at which `get_distance` of the states' S21 there is greatest, refined by a parabola through
/// it and its neighbours, and that `distance`, of a dataset over `states` and frequencies.
pub(super) fn get_furthest(
    dataset: &Dataset,
    qubit: &str,
    states: &[f64],
    get_distance: impl Fn(&[Complex64]) -> f64,
) -> Result<Fits, Error> {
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
    if (values.iter()).any(|value| !value.re.is_finite() || !value.im.is_finite()) {
        return Err(Error::analysis_failed(format!(
            "y{qubit} has a value that is not finite"
        )));
    }
    let count = frequencies.len();
    let distances: Vec<f64> = (0..count)
        .map(|point| {
            let at: Vec<Complex64> = (0..states.len())
                .map(|state| values[state * count + point])
                .collect();
            get_distance(&at)
        })
        .collect();
    let (index, distance) = (distances.iter().copied().enumerate())
        .max_by(|(_, a), (_, b)| a.total_cmp(b))
        .unwrap_or((0, 0.0));
    if distances.iter().all(|other| *other == distance) {
        return Err(Error::analysis_failed(
            "the states lie as far apart at every frequency, so none tells them apart best",
        ));
    }
    if index == 0 || index == count - 1 {
        return Err(Error::analysis_failed(format!(
            "the states lie furthest apart at the sweep's end, {} Hz: the best frequency may be beyond it",
            frequencies[index]
        )));
    }
    let frequency = get_vertex(
        &frequencies[index - 1..=index + 1],
        &distances[index - 1..=index + 1],
    );
    let fit = |value| Fit { value, error: None };
    Ok([
        ("frequency".to_string(), fit(frequency)),
        ("distance".to_string(), fit(distance)),
    ]
    .into())
}
