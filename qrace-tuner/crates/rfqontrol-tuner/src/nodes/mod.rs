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

//! The calibration nodes, each a folder: its program, its sweep and its analysis.

pub mod resonator_spectroscopy;

use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::state::Record;
use crate::{Error, Fits};

/// A node, as data.
///
/// Its program sweeps each element through its points as an `input`, and measures each point into the bit
/// `measured[element * points + point]`. Its inputs are `elements`, `points`, and the sweep: an array of
/// each element's points, under the name of the sweep.
#[derive(Debug, Clone, Copy)]
pub struct Node {
    pub name: &'static str,
    /// The program's OpenQASM 3, which includes the device file.
    pub program: &'static str,
    /// The name of the sweep: the program's input, and the start of each element's axis in the dataset.
    pub sweep: &'static str,
    /// How many times the program runs, unless the `all` section of the node configuration says
    /// `repetitions`.
    pub repetitions: u32,
    /// The node's own settings, which the node configuration may give. Any other value it gives must be one
    /// of the element's.
    pub settings: &'static [&'static str],
    /// An element's points, from its record and the device configuration.
    pub get_points:
        fn(element: &str, record: &Record, device: &DeviceConfig) -> Result<Vec<f64>, Error>,
    /// One element's fits, from the dataset.
    pub analyse: fn(dataset: &Dataset, element: &str) -> Result<Fits, Error>,
    /// The field of the device state each fit is stored in. A fit not named is not stored.
    pub stored: &'static [(&'static str, &'static str)],
}

/// The most points a node sweeps for an element.
pub const MAX_POINTS: f64 = 10_000.0;

/// The nodes this library runs.
pub const NODES: [&Node; 1] = [&resonator_spectroscopy::NODE];

pub fn get_node(name: &str) -> Result<&'static Node, Error> {
    NODES
        .into_iter()
        .find(|node| node.name == name)
        .ok_or_else(|| {
            let names: Vec<&str> = NODES.iter().map(|node| node.name).collect();
            Error::invalid_input(format!(
                "there is no node {name:?}; the nodes are {names:?}"
            ))
        })
}

/// What `node` finds of `element` in `dataset`, such as one it measured or one recorded by tergite-tuner.
pub fn analyse(node: &str, dataset: &Dataset, element: &str) -> Result<Fits, Error> {
    (get_node(node)?.analyse)(dataset, element)
}
