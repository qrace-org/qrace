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

//! Which points of a round to measure: the whole grid, one adaptive sweep of the currents, or passes.

use std::collections::BTreeSet;

use crate::Error;
use crate::nodes::{Levels, Search, Strategy, coupler_spectroscopy};

use super::super::Session;
use super::round::{Round, get_every, get_stride};

/// What the last stride of an adaptive sweep showed.
struct Stride {
    /// A level jumps against its trend over it, or is lost: the sweep fills it in before it goes on.
    is_flagged: bool,
    /// A level moves by more than a crossing could hide behind: the sweep goes on by single steps.
    is_moving: bool,
}

impl Round<'_> {
    /// Measures every point of the grid.
    pub(super) fn measure_grid(&mut self, session: &mut Session) -> Result<(), Error> {
        let every: Vec<usize> = (0..self.get_point_count()).collect();
        self.measure_at(session, &every)
    }

    /// Sweeps the currents once, rising, as the currents ramp slowly on hardware and a search that went back
    /// over them could cost more than it saves: by single steps of the grid where a level moves by more than
    /// the analysis's jump would allow a crossing to hide, and by the stride where none does. Where a level
    /// jumps against its trend over a stride, or is lost, the sweep fills the stride in before it goes on.
    pub(super) fn sweep_adaptively(
        &mut self,
        session: &mut Session,
        search: Search,
    ) -> Result<(), Error> {
        let count = self.get_point_count();
        let stride = get_stride(self.plans, count);
        let mut position = 0;
        let mut previous: Option<usize> = None;
        loop {
            self.measure_at(session, &[position])?;
            let mut is_moving = false;
            if let Some(previous) = previous {
                let behind = self.look_behind(search, previous, position)?;
                if behind.is_flagged {
                    self.fill_stride(session, previous, position)?;
                }
                // The strides behind this one are settled against both sides, while the sweep is near them.
                self.settle(session, search, previous)?;
                is_moving = behind.is_moving;
            }
            if position == count - 1 {
                break;
            }
            previous = Some(position);
            let step = if is_moving { 1 } else { stride };
            position = (position + step).min(count - 1);
        }
        // What the sweep left flagged, from the top down.
        self.settle(session, search, count - 1)
    }

    /// The points of a first pass: every `stride`-th and the last.
    pub(super) fn get_coarse_points(&self) -> Vec<usize> {
        let count = self.get_point_count();
        get_every(get_stride(self.plans, count), count)
    }

    /// The measured points at either end of each interval the search flags for any of the round's couplers.
    pub(super) fn get_flagged_ends(&self, search: Search) -> Result<Vec<usize>, Error> {
        let mut ends = BTreeSet::new();
        for [start, stop] in self.get_flagged_intervals(search)? {
            ends.extend([start, stop]);
        }
        Ok(ends.into_iter().collect())
    }

    /// Measures the points `first`, then the fit's prediction or each pass's flagged points, each pass from the
    /// end of its points nearer the last measured, until a pass has none.
    pub(super) fn search_in_passes(
        &mut self,
        session: &mut Session,
        search: Search,
        first: &[usize],
    ) -> Result<(), Error> {
        let count = self.get_point_count();
        let stride = get_stride(self.plans, count);
        self.measure_at(session, first)?;
        let (strategy, mut next) = self.plan_second_pass(search, stride)?;
        let mut last = first[first.len() - 1];
        while !next.is_empty() {
            if next[0].abs_diff(last) > next[next.len() - 1].abs_diff(last) {
                next.reverse();
            }
            self.measure_at(session, &next)?;
            last = next[next.len() - 1];
            next = self.get_flagged(search, strategy, count - 1)?;
        }
        Ok(())
    }

    /// The points to measure after the first pass, and the strategy that flags the passes after them. `fit`
    /// measures its prediction, or what `coarse` flags where it has none, and goes on as `coarse` does, so that
    /// a crossing the fit does not predict is found where the levels move.
    fn plan_second_pass(
        &self,
        search: Search,
        stride: usize,
    ) -> Result<(Strategy, Vec<usize>), Error> {
        let limit = self.get_point_count() - 1;
        let strategy = self.plans[0].strategy;
        if strategy != Strategy::Fit {
            return Ok((strategy, self.get_flagged(search, strategy, limit)?));
        }
        let next = match self.get_predicted(search, stride) {
            Some(predicted) => predicted,
            None => self.get_flagged(search, Strategy::Coarse, limit)?,
        };
        Ok((Strategy::Coarse, next))
    }

    /// Measures, from the top down, the points between the measured ones at `previous` and `position`.
    fn fill_stride(
        &mut self,
        session: &mut Session,
        previous: usize,
        position: usize,
    ) -> Result<(), Error> {
        if position - previous > 1 {
            let inside: Vec<usize> = (previous + 1..position).rev().collect();
            self.measure_at(session, &inside)?;
        }
        Ok(())
    }

    /// Measures, from the top down, every point up to `limit` that the search flags, until it flags none.
    fn settle(&mut self, session: &mut Session, search: Search, limit: usize) -> Result<(), Error> {
        loop {
            let mut more = self.get_flagged(search, Strategy::Coarse, limit)?;
            if more.is_empty() {
                return Ok(());
            }
            more.reverse();
            self.measure_at(session, &more)?;
        }
    }

    /// Reads each coupler's levels over the stride from the point at `previous` to the one at `position`.
    fn look_behind(
        &self,
        search: Search,
        previous: usize,
        position: usize,
    ) -> Result<Stride, Error> {
        let width = position - previous;
        let dataset = self.get_dataset();
        let measured = self.get_measured();
        let start = measured.binary_search(&previous).ok();
        let stop = measured.binary_search(&position).ok();
        let mut stride = Stride {
            is_flagged: false,
            is_moving: false,
        };
        for plan in self.plans.iter() {
            for levels in (search.get_levels)(&dataset, &plan.coupler)? {
                read_stride(&mut stride, &levels, start, stop, width);
            }
        }
        Ok(stride)
    }

    /// The points between two measured neighbours, up to `limit`, that the search flags for any of the round's
    /// couplers: every one, or, for `adaptive`, the one midway; none measured.
    fn get_flagged(
        &self,
        search: Search,
        strategy: Strategy,
        limit: usize,
    ) -> Result<Vec<usize>, Error> {
        let mut more = BTreeSet::new();
        for [start, stop] in self.get_flagged_intervals(search)? {
            if stop > limit {
                continue;
            }
            match strategy {
                Strategy::Adaptive if stop > start + 1 => {
                    more.insert((start + stop) / 2);
                }
                _ => more.extend(start + 1..stop),
            }
        }
        more.retain(|index| !self.blocks[0].contains_key(index));
        Ok(more.into_iter().collect())
    }

    /// The intervals the search flags for any of the round's couplers, each between two measured points.
    fn get_flagged_intervals(&self, search: Search) -> Result<Vec<[usize; 2]>, Error> {
        let dataset = self.get_dataset();
        let measured = self.get_measured();
        let mut intervals = Vec::new();
        for (position, plan) in self.plans.iter().enumerate() {
            let points = self.get_axis(2 * position);
            let step = get_grid_step(points);
            for [start, stop] in (search.refine)(&dataset, &plan.coupler, step)? {
                let start = find_measured(points, &measured, start, step);
                let stop = find_measured(points, &measured, stop, step);
                if let (Some(start), Some(stop)) = (start, stop) {
                    intervals.push([start, stop]);
                }
            }
        }
        Ok(intervals)
    }

    /// The `fit` strategy's points: those within `stride` of each prediction, of each of the round's
    /// couplers, not measured; none if any coupler's does not fit.
    fn get_predicted(&self, search: Search, stride: usize) -> Option<Vec<usize>> {
        let dataset = self.get_dataset();
        let count = self.get_point_count();
        let mut more = BTreeSet::new();
        for (position, plan) in self.plans.iter().enumerate() {
            let points = self.get_axis(2 * position);
            let step = get_grid_step(points);
            for value in (search.predict)(&dataset, &plan.coupler).ok()? {
                let nearest = ((value - points[0]) / step).round() as isize;
                let reach = stride as isize;
                for index in nearest - reach..=nearest + reach {
                    if (0..count as isize).contains(&index) {
                        more.insert(index as usize);
                    }
                }
            }
        }
        more.retain(|index| !self.blocks[0].contains_key(index));
        Some(more.into_iter().collect())
    }
}

/// Marks in `stride` what one level did over it, `width` steps of the grid wide, from the measured point at
/// `start` to the one at `stop`.
fn read_stride(
    stride: &mut Stride,
    levels: &Levels,
    start: Option<usize>,
    stop: Option<usize>,
    width: usize,
) {
    let get_found = |slot: Option<usize>| match slot {
        Some(slot) => levels.found[slot],
        None => f64::NAN,
    };
    let (before, after) = (get_found(start), get_found(stop));
    let change = after - before;
    let limit = coupler_spectroscopy::PUSH * levels.threshold;
    if change.is_nan() {
        stride.is_flagged = true;
        stride.is_moving = true;
        return;
    }
    // The change over the step before this stride, if a point was measured there.
    let trend = match start {
        Some(slot) if slot > 0 => Some(before - levels.found[slot - 1]),
        _ => None,
    };
    let is_against = trend.is_some_and(|trend| trend * change < 0.0);
    if is_against && change.abs() > limit / width as f64 {
        stride.is_flagged = true;
    }
    if change.abs() / width as f64 > limit {
        stride.is_moving = true;
    }
}

/// The step between the points of a grid, which are evenly spaced.
pub(super) fn get_grid_step(points: &[f64]) -> f64 {
    (points[points.len() - 1] - points[0]) / (points.len() - 1).max(1) as f64
}

/// The index of the measured point of `points` at `value`, which a flag gives to within a part of `step`.
fn find_measured(points: &[f64], measured: &[usize], value: f64, step: f64) -> Option<usize> {
    let is_at = |index: &&usize| (points[**index] - value).abs() <= step.abs() / 4.0;
    measured.iter().find(is_at).copied()
}
