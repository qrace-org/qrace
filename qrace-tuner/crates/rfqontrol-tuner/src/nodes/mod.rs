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

pub mod all_xy;
mod coherence;
pub(crate) mod common;
pub use common::get_projection;
pub mod motzoi_parameter;
pub mod n_rabi_oscillations;
pub mod qubit_01_spectroscopy;
pub mod rabi_oscillations;
pub mod ramsey_correction;
mod repetitions;
pub mod resonator_spectroscopy;
pub mod resonator_spectroscopy_1;
pub mod t1;
pub mod t2;
pub mod t2_echo;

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
    /// The names of the sweeps, the outermost first: each is an input of the program, and the start of an
    /// axis of each element in the dataset.
    pub sweeps: &'static [&'static str],
    /// The nodes it runs after, for an element.
    pub depends_on: &'static [&'static str],
    /// The values of the device state its program's gates need, which each element must have.
    pub needs: &'static [&'static str],
    /// How many times the program runs, unless the `all` section of the node configuration says
    /// `repetitions`.
    pub repetitions: u32,
    /// The node's own settings, which the node configuration may give. Any other value it gives must be one
    /// of the element's.
    pub settings: &'static [&'static str],
    /// An element's points of each sweep, from its record and the device configuration.
    pub get_points:
        fn(element: &str, record: &Record, device: &DeviceConfig) -> Result<Points, Error>,
    /// One element's fits, from the dataset.
    pub analyse: fn(dataset: &Dataset, element: &str) -> Result<Fits, Error>,
    /// The field of the device state each fit is stored in. A fit not named is not stored.
    pub stored: &'static [(&'static str, &'static str)],
}

/// An element's points of each sweep of a node, the outermost first.
pub type Points = Vec<Vec<f64>>;

/// The most points a node sweeps for an element.
pub const MAX_POINTS: f64 = 1_000.0;

/// The nodes this library runs.
pub const NODES: [&Node; 11] = [
    &resonator_spectroscopy::NODE,
    &qubit_01_spectroscopy::NODE,
    &rabi_oscillations::NODE,
    &ramsey_correction::NODE,
    &motzoi_parameter::NODE,
    &n_rabi_oscillations::NODE,
    &all_xy::NODE,
    &resonator_spectroscopy_1::NODE,
    &t1::NODE,
    &t2::NODE,
    &t2_echo::NODE,
];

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

/// `target` and the nodes it depends on, each after those it depends on.
pub fn get_ancestors(target: &str) -> Result<Vec<&'static Node>, Error> {
    fn visit(
        node: &'static Node,
        order: &mut Vec<&'static Node>,
        path: &mut Vec<&'static str>,
    ) -> Result<(), Error> {
        if order.iter().any(|done| done.name == node.name) {
            return Ok(());
        }
        if path.contains(&node.name) {
            return Err(Error::invalid_input(format!(
                "the nodes depend on each other in a circle: {path:?}"
            )));
        }
        path.push(node.name);
        for name in node.depends_on {
            visit(get_node(name)?, order, path)?;
        }
        path.pop();
        order.push(node);
        Ok(())
    }
    let mut order = Vec::new();
    visit(get_node(target)?, &mut order, &mut Vec::new())?;
    Ok(order)
}

/// What `node` finds of `element` in `dataset`, such as one it measured or one recorded by tergite-tuner.
pub fn analyse(node: &str, dataset: &Dataset, element: &str) -> Result<Fits, Error> {
    (get_node(node)?.analyse)(dataset, element)
}
