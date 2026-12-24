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

//! Measuring a round of couplers: the whole grid, or the part a node's search picks. `round` measures the
//! points it is told to and holds what was measured; `strategies` picks which points those are.

mod round;
mod strategies;

use crate::Error;
use crate::nodes::{Node, Search, SearchAxis, Strategy};

use super::Session;
use super::coupler::Plan;
use super::datasets::DatasetElement;

use self::round::Round;

impl Session {
    /// Measures a round of couplers, none of which share a qubit, and gives each of its qubits' part of the
    /// dataset and the device file of the first run. With a search, it measures each `stride`-th point of the
    /// grid along the search's axis, the least of the round's, and the last; then, pass by pass, each point
    /// between two neighbours the search flags for any of the round's couplers. Each pass starts at the end
    /// of its points nearer the last point measured, so that the currents ramp as little as they may.
    pub(super) fn measure_round(
        &mut self,
        node: &'static Node,
        plans: &[&Plan],
        search: Option<Search>,
    ) -> Result<(Vec<DatasetElement>, String), Error> {
        let mut round = Round::new(self, node, plans, search)?;
        match round.search {
            None => round.measure_grid(self)?,
            Some(search)
                if search.axis == SearchAxis::Currents
                    && plans[0].strategy == Strategy::Adaptive =>
            {
                round.sweep_adaptively(self, search)?
            }
            Some(search) => round.search_in_passes(self, search)?,
        }
        Ok(round.finish())
    }
}
