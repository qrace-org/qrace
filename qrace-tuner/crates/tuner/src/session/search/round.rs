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

//! A round being measured: its couplers, their qubits' records and sweeps, and what was measured at each
//! point of the searched axis.

use std::collections::BTreeMap;

use num_complex::Complex64;
use qrace_control::spirack::SpiDac;
use serde_json::Value;

use crate::Error;
use crate::fit::Dataset;
use crate::nodes::{Node, Search, SearchAxis, Strategy};
use crate::state::Record;

use super::super::coupler::Plan;
use super::super::datasets::{DatasetElement, get_coupler_dataset};
use super::super::measure::{Measured, Prepared};
use super::super::sweeps::{Sweeps, get_sweeps};
use super::super::{SIDES, Session};

/// What a coupler node's qubit has its coupler's record under.
const COUPLER: &str = "coupler";

/// The fewest points a search's first pass measures: enough for the change between each two
/// neighbours to have a neighbouring change on either side, a trend to hold it against.
const FIRST_PASS: usize = 5;

/// One qubit's values measured, by the index of the point of the searched axis, or of the currents if there is
/// no search.
pub(super) type Blocks = BTreeMap<usize, Vec<Complex64>>;

/// A round of couplers being measured, point by point of the searched axis.
// `'a`: the round borrows the caller's plans rather than copying them, so it cannot outlive them.
pub(super) struct Round<'a> {
    pub(super) node: &'static Node,
    pub(super) plans: &'a [&'a Plan],
    /// The node's search, or `None` where the round measures its whole grid.
    pub(super) search: Option<Search>,
    /// Each qubit's record, two to a coupler: its control's, then its target's.
    pub(super) records: Vec<(String, Record)>,
    pub(super) couplers: Vec<(String, Record)>,
    pub(super) sweeps: Vec<Sweeps>,
    /// The programs, where every point runs the same ones: then they are compiled once.
    prepared: Option<Prepared>,
    pub(super) blocks: Vec<Blocks>,
    /// How far each element's frequencies were moved at each point measured, in steps of them. Empty where the
    /// search does not follow the qubits.
    pub(super) shifts: Vec<BTreeMap<usize, isize>>,
    /// The first run's.
    pub(super) device_file: Option<String>,
}

impl<'a> Round<'a> {
    /// A round with nothing measured yet, its programs compiled where every point runs the same ones.
    pub(super) fn new(
        session: &mut Session,
        node: &'static Node,
        plans: &'a [&'a Plan],
        search: Option<Search>,
    ) -> Result<Self, Error> {
        let records = get_round_records(session, node, plans)?;
        let couplers: Vec<(String, Record)> = (plans.iter())
            .map(|plan| (plan.coupler.clone(), plan.record.clone()))
            .collect();
        let sweeps = get_sweeps(node, &records, &session.config)?;
        let blocks = vec![BTreeMap::new(); records.len()];
        let mut round = Self {
            node,
            plans,
            search: get_used_search(node, plans, search),
            records,
            couplers,
            sweeps,
            prepared: None,
            shifts: vec![BTreeMap::new(); blocks.len()],
            blocks,
            device_file: None,
        };
        // A search of the currents runs the same programs at each, unless it follows the qubits.
        if !round.is_outer_search() && round.get_followed_field().is_none() {
            round.prepared = Some(session.prepare(node, &round.records, &round.couplers, None)?);
        }
        Ok(round)
    }

    /// The points of the searched axis of one element, a qubit of the round: the grid's.
    pub(super) fn get_axis(&self, element: usize) -> &[f64] {
        if self.is_outer_search() {
            &self.sweeps[element].1[0]
        } else {
            &self.plans[element / 2].currents
        }
    }

    /// How many points the searched axis has, the same for every element.
    pub(super) fn get_point_count(&self) -> usize {
        self.get_axis(0).len()
    }

    /// The indices of the points measured so far, rising.
    pub(super) fn get_measured(&self) -> Vec<usize> {
        self.blocks[0].keys().copied().collect()
    }

    /// Measures the points at `indices` of the searched axis, in that order.
    pub(super) fn measure_at(
        &mut self,
        session: &mut Session,
        indices: &[usize],
    ) -> Result<(), Error> {
        if let Some(field) = self.get_followed_field() {
            return self.measure_following(session, field, indices);
        }
        let measured = self.run_at(session, indices)?;
        self.device_file.get_or_insert(measured.device_file);
        self.keep_blocks(indices, measured.values);
        Ok(())
    }

    /// The dataset of the points measured so far, which a search's flags read.
    pub(super) fn get_dataset(&self) -> Dataset {
        get_coupler_dataset(self.node, self.get_parts())
    }

    /// Each qubit's part of the dataset, and the device file.
    pub(super) fn finish(self) -> (Vec<DatasetElement>, String) {
        let parts = self.get_parts();
        let device_file = self
            .device_file
            .expect("a round measures at least one point");
        (parts, device_file)
    }

    /// The field of a qubit's record that its frequencies are around, if the search follows the qubits.
    pub(super) fn get_followed_field(&self) -> Option<&'static str> {
        self.search?.follows
    }

    /// Whether the round searches its outer sweep, and measures each point of it at every current.
    fn is_outer_search(&self) -> bool {
        matches!(self.search, Some(search) if search.axis == SearchAxis::Outer)
    }

    /// Runs the programs at the points at `indices`: of the outer sweep at every current, or of the currents.
    fn run_at(&self, session: &mut Session, indices: &[usize]) -> Result<Measured, Error> {
        let biases = self.get_biases(indices);
        if let Some(prepared) = &self.prepared {
            return session.run_prepared(self.node, prepared, &biases);
        }
        let outer = self.is_outer_search().then_some(indices);
        session.measure(self.node, &self.records, &self.couplers, &biases, outer)
    }

    /// Each coupler's DAC with the currents a run at `indices` steps it through.
    pub(super) fn get_biases(&self, indices: &[usize]) -> Vec<(SpiDac, Vec<f64>)> {
        let mut biases = Vec::new();
        for plan in self.plans {
            let currents = if self.is_outer_search() {
                plan.currents.clone()
            } else {
                indices.iter().map(|index| plan.currents[*index]).collect()
            };
            biases.push((plan.dac, currents));
        }
        biases
    }

    /// Sorts what a run measured into the block of each point. The runs go current by current: a point of the
    /// outer sweep keeps its values at each current, in their order.
    pub(super) fn keep_blocks(&mut self, indices: &[usize], values: Vec<Vec<Complex64>>) {
        let steps = self.get_block_steps(self.plans[0]);
        for (element, values) in values.into_iter().enumerate() {
            let size = values.len() / (indices.len() * steps);
            for (position, index) in indices.iter().enumerate() {
                let mut block = Vec::with_capacity(steps * size);
                for step in 0..steps {
                    let start = (step * indices.len() + position) * size;
                    block.extend_from_slice(&values[start..start + size]);
                }
                self.blocks[element].insert(*index, block);
            }
        }
    }

    /// Each qubit's part of a coupler node's dataset, of the points measured.
    fn get_parts(&self) -> Vec<DatasetElement> {
        let mut parts = Vec::new();
        for (position, (qubit, record)) in self.records.iter().enumerate() {
            let plan = self.plans[position / 2];
            let (points, values) = self.get_measured_values(position);
            parts.push(DatasetElement::of_coupler_qubit(
                &plan.coupler,
                &plan.record,
                qubit,
                SIDES[position % 2],
                record.clone(),
                points,
                values,
            ));
        }
        parts
    }

    /// One qubit's points, its searched axis cut to those measured, and its values over them.
    fn get_measured_values(&self, position: usize) -> (Vec<Vec<f64>>, Vec<Complex64>) {
        let plan = self.plans[position / 2];
        if self.get_followed_field().is_some() {
            return self.get_followed_values(position);
        }
        let blocks = &self.blocks[position];
        let mut points = vec![plan.currents.clone()];
        points.extend_from_slice(&self.sweeps[position].1);
        // The searched axis among them: the currents, or the outer sweep after them.
        let axis = usize::from(self.is_outer_search());
        points[axis] = blocks.keys().map(|index| points[axis][*index]).collect();
        // A point of the outer sweep keeps its values at each current: the dataset's are current by current.
        let steps = self.get_block_steps(plan);
        let mut values = Vec::new();
        for step in 0..steps {
            for block in blocks.values() {
                let size = block.len() / steps;
                values.extend_from_slice(&block[step * size..(step + 1) * size]);
            }
        }
        (points, values)
    }

    /// How many currents a point's block holds values at.
    fn get_block_steps(&self, plan: &Plan) -> usize {
        if self.is_outer_search() {
            plan.currents.len()
        } else {
            1
        }
    }
}

/// Every `stride`-th index below `count`, and the last.
pub(in super::super) fn get_every(stride: usize, count: usize) -> Vec<usize> {
    (0..count)
        .filter(|index| index % stride == 0 || *index == count - 1)
        .collect()
}

/// The stride of a search's first pass, over `count` points of the grid. A search follows a level from its
/// first pass: one of too few points sees no trend, and finds nothing where the grid finds crossings, so the
/// stride is narrowed to give it enough.
pub(super) fn get_stride(plans: &[&Plan], count: usize) -> usize {
    let widest = (count.saturating_sub(1) / (FIRST_PASS - 1)).max(1);
    plans[0].stride.min(widest)
}

/// Each qubit's record, two to a coupler. A qubit reads its coupler's values under `coupler`, such as
/// `coupler:cz_pulse_frequency`, and its pair's under `control` and `target`.
pub(in super::super) fn get_round_records(
    session: &Session,
    node: &Node,
    plans: &[&Plan],
) -> Result<Vec<(String, Record)>, Error> {
    let mut qubits = Vec::new();
    for plan in plans {
        qubits.extend_from_slice(&plan.roles);
    }
    let mut records = session.get_node_records(node, &qubits)?;
    let pairs: Vec<Record> = records.iter().map(|(_, record)| record.clone()).collect();
    for (position, (_, record)) in records.iter_mut().enumerate() {
        let coupler_record = plans[position / 2].record.clone();
        record.insert(COUPLER.into(), Value::Object(coupler_record));
        for (offset, side) in SIDES.iter().enumerate() {
            let other = pairs[position / 2 * 2 + offset].clone();
            record.insert((*side).into(), Value::Object(other));
        }
    }
    Ok(records)
}

/// The node's search, or `None` where its strategy or its axis leaves the whole grid to measure.
pub(in super::super) fn get_used_search(
    node: &Node,
    plans: &[&Plan],
    search: Option<Search>,
) -> Option<Search> {
    let search = search?;
    if plans[0].strategy == Strategy::Grid {
        return None;
    }
    match search.axis {
        SearchAxis::Currents => Some(search),
        // A search of the outer sweep measures each of its points at every current.
        SearchAxis::Outer if node.outer_sweeps == 1 => Some(search),
        SearchAxis::Outer => None,
    }
}
