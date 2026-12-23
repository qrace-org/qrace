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

//! Measuring a round of couplers: the whole grid, or the part a node's search picks.

use std::collections::{BTreeMap, BTreeSet};

use num_complex::Complex64;
use serde_json::{Value, json};

use crate::Error;
use crate::config::SpiDac;
use crate::nodes::{Node, Search, SearchAxis, Strategy, coupler_spectroscopy};
use crate::state::Record;

use super::coupler::Plan;
use super::datasets::{DatasetElement, get_coupler_dataset};
use super::sweeps::{Sweeps, get_sweeps};
use super::{COUPLER_STATE, Session};

/// What a coupler node's qubit has its coupler's record under.
const COUPLER: &str = "coupler";

/// The fewest points a search's first pass measures: enough for the change between each two
/// neighbours to have a neighbouring change on either side, a trend to hold it against.
const FIRST_PASS: usize = 5;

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
        let qubits: Vec<String> = plans.iter().flat_map(|plan| plan.roles.clone()).collect();
        let mut records = self.get_node_records(node, &qubits)?;
        // Each qubit reads its coupler's values under `coupler`, such as `coupler:cz_pulse_frequency`, and
        // its pair's under `control` and `target`.
        let pairs: Vec<Record> = records.iter().map(|(_, record)| record.clone()).collect();
        for (position, (_, record)) in records.iter_mut().enumerate() {
            record.insert(
                COUPLER.into(),
                Value::Object(plans[position / 2].record.clone()),
            );
            for (role, offset) in [("control", 0), ("target", 1)] {
                let other = pairs[position / 2 * 2 + offset].clone();
                record.insert(role.into(), Value::Object(other));
            }
        }
        let couplers: Vec<(String, Record)> = (plans.iter())
            .map(|plan| (plan.coupler.clone(), plan.record.clone()))
            .collect();
        let sweeps = get_sweeps(node, &records, &self.config)?;
        // A search of the outer sweep measures each of its points at every current.
        let strategy = plans[0].strategy;
        let search = search.filter(|search| {
            strategy != Strategy::Grid
                && match search.axis {
                    SearchAxis::Currents => true,
                    SearchAxis::Outer => node.outer_sweeps == 1,
                }
        });
        // Each element's points along the searched axis, and the grid's step along it.
        let axis = |element: usize| -> &[f64] {
            match search.map(|search| search.axis) {
                Some(SearchAxis::Outer) => &sweeps[element].1[0],
                _ => &plans[element / 2].currents,
            }
        };
        let count = axis(0).len();
        // A search follows a level from its first pass: one of too few points sees no trend, and finds
        // nothing where the grid finds crossings, so the stride is narrowed to give it enough.
        let stride = plans[0]
            .stride
            .min((count.saturating_sub(1) / (FIRST_PASS - 1)).max(1));
        let mut blocks: Vec<BTreeMap<usize, Vec<Complex64>>> = vec![BTreeMap::new(); records.len()];
        let mut device_file = None;
        // A search of the currents runs the same programs at each: they are compiled once.
        let prepared = match search.map(|search| search.axis) {
            Some(SearchAxis::Outer) => None,
            _ => Some(self.prepare(node, &records, &couplers, None)?),
        };
        // Measures the points at `indices` of the searched axis, in that order, into `blocks`.
        let measure_at = |session: &mut Self,
                          indices: &[usize],
                          blocks: &mut Vec<BTreeMap<usize, Vec<Complex64>>>,
                          device_file: &mut Option<String>|
         -> Result<(), Error> {
            let biases: Vec<(SpiDac, Vec<f64>)> = (plans.iter())
                .map(|plan| {
                    let currents = match search.map(|search| search.axis) {
                        Some(SearchAxis::Outer) => plan.currents.clone(),
                        _ => indices.iter().map(|index| plan.currents[*index]).collect(),
                    };
                    (plan.dac, currents)
                })
                .collect();
            let outer = match search.map(|search| search.axis) {
                Some(SearchAxis::Outer) => Some(indices),
                _ => None,
            };
            let measured = match &prepared {
                Some(prepared) => session.run_prepared(node, prepared, &biases)?,
                None => session.measure(node, &records, &couplers, &biases, outer)?,
            };
            device_file.get_or_insert(measured.device_file);
            // The runs go current by current: a point of the outer sweep keeps its values at each current,
            // in their order.
            let steps = match search.map(|search| search.axis) {
                Some(SearchAxis::Outer) => plans[0].currents.len(),
                _ => 1,
            };
            for (element, values) in measured.values.into_iter().enumerate() {
                let size = values.len() / (indices.len() * steps);
                for (position, index) in indices.iter().enumerate() {
                    let block = (0..steps)
                        .flat_map(|step| {
                            let start = (step * indices.len() + position) * size;
                            values[start..start + size].iter().copied()
                        })
                        .collect();
                    blocks[element].insert(*index, block);
                }
            }
            Ok(())
        };
        // The points between two measured neighbours that the search flags for any of the round's couplers:
        // every one, or, for `adaptive`, the one midway; none measured.
        let get_flagged = |blocks: &[BTreeMap<usize, Vec<Complex64>>],
                           search: Search,
                           strategy: Strategy,
                           limit: usize|
         -> Result<Vec<usize>, Error> {
            let dataset = get_coupler_dataset(
                node,
                get_round_parts(plans, &records, &sweeps, Some(search), blocks),
            );
            let measured: Vec<usize> = blocks[0].keys().copied().collect();
            let mut more = BTreeSet::new();
            for (position, plan) in plans.iter().enumerate() {
                let points = axis(2 * position);
                let step = (points[count - 1] - points[0]) / (count - 1).max(1) as f64;
                let find = |value: f64| {
                    (measured.iter().copied())
                        .find(|index| (points[*index] - value).abs() <= step.abs() / 4.0)
                };
                for [start, stop] in (search.refine)(&dataset, &plan.coupler, step)? {
                    if let (Some(start), Some(stop)) = (find(start), find(stop))
                        && stop <= limit
                    {
                        match strategy {
                            Strategy::Adaptive if stop > start + 1 => {
                                more.insert((start + stop) / 2);
                            }
                            _ => more.extend(start + 1..stop),
                        }
                    }
                }
            }
            more.retain(|index| !blocks[0].contains_key(index));
            Ok(more.into_iter().collect())
        };
        let coarse: Vec<usize> = (0..count)
            .filter(|index| index % stride == 0 || *index == count - 1)
            .collect();
        match search {
            None => measure_at(
                self,
                &(0..count).collect::<Vec<_>>(),
                &mut blocks,
                &mut device_file,
            )?,
            // `adaptive` sweeps the currents once, rising, as the currents ramp slowly on hardware and a
            // search that went back over them could cost more than it saves: by single steps of the grid
            // where a level moves by more than the analysis's jump would allow a crossing to hide, and by the
            // stride where none does. Where a level jumps against its trend over a stride, or is lost, the
            // sweep fills the stride in before it goes on.
            Some(search)
                if search.axis == SearchAxis::Currents && strategy == Strategy::Adaptive =>
            {
                let mut position = 0;
                let mut previous: Option<usize> = None;
                loop {
                    measure_at(self, &[position], &mut blocks, &mut device_file)?;
                    let mut step = stride;
                    if let Some(previous) = previous {
                        let width = position - previous;
                        let dataset = get_coupler_dataset(
                            node,
                            get_round_parts(plans, &records, &sweeps, Some(search), &blocks),
                        );
                        let measured: Vec<usize> = blocks[0].keys().copied().collect();
                        let at = |index: usize| measured.binary_search(&index).ok();
                        let (start, stop) = (at(previous), at(position));
                        let mut is_flagged = false;
                        for plan in plans.iter() {
                            for levels in (search.get_levels)(&dataset, &plan.coupler)? {
                                let get = |slot: Option<usize>| {
                                    slot.map_or(f64::NAN, |slot| levels.found[slot])
                                };
                                let (before, after) = (get(start), get(stop));
                                let change = after - before;
                                let trend = start
                                    .and_then(|slot| slot.checked_sub(1))
                                    .map(|slot| before - levels.found[slot]);
                                let limit = coupler_spectroscopy::PUSH * levels.threshold;
                                if change.is_nan() {
                                    (is_flagged, step) = (true, 1);
                                    continue;
                                }
                                if trend.is_some_and(|trend| trend * change < 0.0)
                                    && change.abs() > limit / width as f64
                                {
                                    is_flagged = true;
                                }
                                if change.abs() / width as f64 > limit {
                                    step = 1;
                                }
                            }
                        }
                        if is_flagged && width > 1 {
                            let inside: Vec<usize> = (previous + 1..position).rev().collect();
                            measure_at(self, &inside, &mut blocks, &mut device_file)?;
                        }
                        // The strides behind this one are settled against both sides, while the sweep
                        // is near them.
                        loop {
                            let mut more =
                                get_flagged(&blocks, search, Strategy::Coarse, previous)?;
                            if more.is_empty() {
                                break;
                            }
                            more.reverse();
                            measure_at(self, &more, &mut blocks, &mut device_file)?;
                        }
                    }
                    if position == count - 1 {
                        break;
                    }
                    previous = Some(position);
                    position = (position + step).min(count - 1);
                }
                // What the sweep left flagged, from the top down.
                loop {
                    let mut more = get_flagged(&blocks, search, Strategy::Coarse, count - 1)?;
                    if more.is_empty() {
                        break;
                    }
                    more.reverse();
                    measure_at(self, &more, &mut blocks, &mut device_file)?;
                }
            }
            // Otherwise in passes: the first pass, then the fit's prediction, or each pass's flagged points,
            // each pass from the end of its points nearer the last measured.
            Some(search) => {
                measure_at(self, &coarse, &mut blocks, &mut device_file)?;
                let mut last = count - 1;
                let mut strategy = strategy;
                loop {
                    let mut next = match strategy {
                        Strategy::Fit => {
                            strategy = Strategy::Coarse;
                            match get_predicted(
                                node, plans, &records, &sweeps, search, &blocks, &axis, stride,
                            ) {
                                // After the prediction, the search goes on as `coarse` does, so that a
                                // crossing the fit does not predict is found where the levels move.
                                Some(predicted) => predicted,
                                None => continue,
                            }
                        }
                        Strategy::Grid => break,
                        _ => get_flagged(&blocks, search, strategy, count - 1)?,
                    };
                    if next.is_empty() {
                        break;
                    }
                    if next[0].abs_diff(last) > next[next.len() - 1].abs_diff(last) {
                        next.reverse();
                    }
                    measure_at(self, &next, &mut blocks, &mut device_file)?;
                    last = next[next.len() - 1];
                }
            }
        }
        Ok((
            get_round_parts(plans, &records, &sweeps, search, &blocks),
            device_file.expect("a round measures at least one point"),
        ))
    }
}

/// The `fit` strategy's points: those within `stride` of each prediction, of each of the round's
/// couplers, not measured; none if any coupler's does not fit.
#[allow(clippy::too_many_arguments)]
fn get_predicted<'a>(
    node: &Node,
    plans: &[&Plan],
    records: &[(String, Record)],
    sweeps: &[Sweeps],
    search: Search,
    blocks: &[BTreeMap<usize, Vec<Complex64>>],
    axis: &dyn Fn(usize) -> &'a [f64],
    stride: usize,
) -> Option<Vec<usize>> {
    let dataset = get_coupler_dataset(
        node,
        get_round_parts(plans, records, sweeps, Some(search), blocks),
    );
    let count = axis(0).len();
    let mut more = std::collections::BTreeSet::new();
    for (position, plan) in plans.iter().enumerate() {
        let points = axis(2 * position);
        let step = (points[count - 1] - points[0]) / (count - 1).max(1) as f64;
        for value in (search.predict)(&dataset, &plan.coupler).ok()? {
            let near = ((value - points[0]) / step).round() as isize;
            let reach = stride as isize;
            more.extend(
                (near - reach..=near + reach)
                    .filter(|index| (0..count as isize).contains(index))
                    .map(|index| index as usize),
            );
        }
    }
    more.retain(|index| !blocks[0].contains_key(index));
    Some(more.into_iter().collect())
}

/// Each qubit's part of a coupler node's dataset, of the points measured: `blocks` holds each qubit's values
/// at each point of the searched axis, or of the currents if there is no search.
fn get_round_parts(
    plans: &[&Plan],
    records: &[(String, Record)],
    sweeps: &[Sweeps],
    search: Option<Search>,
    blocks: &[BTreeMap<usize, Vec<Complex64>>],
) -> Vec<DatasetElement> {
    (records.iter().zip(sweeps).zip(blocks).enumerate())
        .map(|(position, (((qubit, record), (_, points)), blocks))| {
            let plan = plans[position / 2];
            let role = ["control", "target"][position % 2];
            let measured: Vec<usize> = blocks.keys().copied().collect();
            let mut points = [vec![plan.currents.clone()], points.clone()].concat();
            let axis = match search.map(|search| search.axis) {
                Some(SearchAxis::Outer) => 1,
                _ => 0,
            };
            points[axis] = measured.iter().map(|index| points[axis][*index]).collect();
            // A point of the outer sweep keeps its values at each current: the dataset's are current by current.
            let steps = match axis {
                1 => plan.currents.len(),
                _ => 1,
            };
            let values = (0..steps)
                .flat_map(|step| {
                    blocks.values().flat_map(move |block| {
                        let size = block.len() / steps;
                        block[step * size..(step + 1) * size].iter().copied()
                    })
                })
                .collect();
            DatasetElement {
                key: format!("{}_{qubit}", plan.coupler),
                attributes: [
                    ("qubit".to_string(), json!(qubit)),
                    ("coupler".to_string(), json!(plan.coupler)),
                    ("role".to_string(), json!(role)),
                    (
                        COUPLER_STATE.to_string(),
                        Value::Object(plan.record.clone()),
                    ),
                ]
                .into(),
                record: record.clone(),
                points,
                values,
            }
        })
        .collect()
}
