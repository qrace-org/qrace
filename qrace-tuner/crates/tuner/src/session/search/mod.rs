// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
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

mod following;
mod round;
mod strategies;

use crate::Error;
use crate::nodes::{FindCurrent, Node, Search, SearchAxis, Strategy};

use super::Session;
use super::coupler::Plan;
use super::datasets::DatasetElement;

use self::round::{Round, get_stride};
pub(super) use self::round::{get_every, get_round_records, get_used_search};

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
        if let Some(search) = search
            && let Some(find_current) = search.find_current
            && is_broad(plans)
        {
            return self.measure_broad_round(node, plans, search, find_current);
        }
        let mut round = Round::new(self, node, plans, search)?;
        match round.search {
            None => round.measure_grid(self)?,
            Some(search)
                if search.axis == SearchAxis::Currents
                    && plans[0].strategy == Strategy::Adaptive =>
            {
                round.sweep_adaptively(self, search)?
            }
            Some(search) => {
                let first = round.get_coarse_points();
                round.search_in_passes(self, search, &first)?;
            }
        }
        if let Some(field) = round.get_followed_field() {
            round.search_lost(self, field)?;
        }
        Ok(round.finish())
    }

    /// Measures a round of many currents, each coupler's only near the one its analysis would keep. A first
    /// round finds that one, over every `stride`-th current and point of the outer sweep. The second starts from
    /// the points of the outer sweep the search flags in the first.
    fn measure_broad_round(
        &mut self,
        node: &'static Node,
        plans: &[&Plan],
        search: Search,
        find_current: FindCurrent,
    ) -> Result<(Vec<DatasetElement>, String), Error> {
        let stride = get_stride(plans, plans[0].currents.len());
        let mut coarse_plans = Vec::new();
        for plan in plans {
            coarse_plans.push(plan.with_every(stride));
        }
        let coarse_plans: Vec<&Plan> = coarse_plans.iter().collect();
        let mut coarse = Round::new(self, node, &coarse_plans, Some(search))?;
        coarse.measure_at(self, &coarse.get_coarse_points())?;

        let dataset = coarse.get_dataset();
        let mut near_plans = Vec::new();
        for plan in plans {
            let current = find_current(&dataset, &plan.coupler)?;
            near_plans.push(plan.with_currents_near(current, stride));
        }
        let near_plans: Vec<&Plan> = near_plans.iter().collect();
        let mut near = Round::new(self, node, &near_plans, Some(search))?;
        let mut first = coarse.get_flagged_ends(search)?;
        if first.is_empty() {
            first = near.get_coarse_points();
        }
        near.search_in_passes(self, search, &first)?;
        Ok(near.finish())
    }
}

/// Whether a round searches, and sweeps enough currents for a first pass to skip some.
fn is_broad(plans: &[&Plan]) -> bool {
    plans[0].strategy != Strategy::Grid && get_stride(plans, plans[0].currents.len()) > 1
}
