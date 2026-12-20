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

//! The calibration nodes, each a folder: its analysis, and, as they are ported, its program and its sweeps.

pub mod resonator_spectroscopy;

use crate::fit::Dataset;
use crate::{Error, Fits};

/// The names of the nodes this library analyses.
pub const NODES: [&str; 1] = ["resonator_spectroscopy"];

/// What `node` finds of `element` in `dataset`, such as one it measured or one recorded by tergite-tuner.
pub fn analyse(node: &str, dataset: &Dataset, element: &str) -> Result<Fits, Error> {
    match node {
        "resonator_spectroscopy" => resonator_spectroscopy::analyse(dataset, element),
        _ => Err(Error::invalid_input(format!(
            "no node {node:?} is analysed; the nodes are {NODES:?}"
        ))),
    }
}
