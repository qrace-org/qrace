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

//! `resonator_spectroscopy_1`: S21 over the readout frequency with the qubit excited, whose dip is the
//! resonator's when the qubit is in its state 1.

use super::resonator_spectroscopy;
use super::{Element, Node};

pub const NODE: Node = Node {
    name: "resonator_spectroscopy_1",
    program: include_str!("program.qasm"),
    sweeps: &["ro_frequencies"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["n_rabi_oscillations"],
    needs: &["clock_freqs:f01", "rxy:duration", "rxy:amp180"],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["frequency_span", "frequency_points"],
    get_points: resonator_spectroscopy::get_points,
    analyse: resonator_spectroscopy::analyse,
    stored: &[
        ("frequency", "extended_clock_freqs:readout_1"),
        ("Ql", "Ql_1"),
        ("minimum", "resonator_minimum_1"),
    ],
};
