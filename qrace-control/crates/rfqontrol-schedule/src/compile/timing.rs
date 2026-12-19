// This code is part of rfqontrol.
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

//! The time of every operation, from what each is placed against.

use std::collections::BTreeMap;

use rfqontrol_error::{Error, ErrorKind, Result};

use super::{Block, Item, Node, Reference, get_schedule_name};
use crate::pulse::get_duration;
use crate::schedule::ReferencePoint;

/// Sets the time of every item of the block and of the blocks inside it, and returns how long
/// the block lasts.
///
/// An item starts as soon as what it is placed against allows. If one would start before the
/// start of its block, the whole block is moved so that it does not.
pub(super) fn set_times(block: &mut Block) -> Result<f64> {
    if block.items.is_empty() {
        return Err(get_error(format!(
            "{} has no operations",
            get_schedule_name(&block.name)
        )));
    }
    let mut durations = Vec::with_capacity(block.items.len());
    for item in &mut block.items {
        durations.push(match &mut item.node {
            Node::Operation(operation) => get_duration(operation),
            Node::Block(inner) => set_times(inner)?,
        });
    }
    let references = get_references(block)?;
    let order = get_order(&references).ok_or_else(|| {
        get_error(format!(
            "operations of {} are placed against each other in a circle",
            get_schedule_name(&block.name)
        ))
    })?;

    for index in order {
        let (reference_time, reference_duration) = match references[index] {
            Some(reference) => (block.items[reference].time, durations[reference]),
            None => (0.0, 0.0),
        };
        let item = &mut block.items[index];
        item.time = get_start(item, reference_time, reference_duration, durations[index]);
    }
    let first = get_least(block.items.iter().map(|item| item.time));
    if first < 0.0 {
        for item in &mut block.items {
            item.time -= first;
        }
    }
    let ends = block.items.iter().zip(&durations);
    Ok(ends.fold(0.0, |end, (item, duration)| end.max(item.time + duration)))
}

/// The arithmetic is qblox-scheduler's, term by term, so that the times are the same to the
/// last bit.
fn get_start(item: &Item, reference_time: f64, reference_duration: f64, duration: f64) -> f64 {
    let reference_point = match item.ref_pt {
        ReferencePoint::Start => reference_time,
        ReferencePoint::Center => reference_time + reference_duration / 2.0,
        ReferencePoint::End => reference_time + reference_duration,
    };
    match item.ref_pt_new {
        ReferencePoint::Start => reference_point + item.rel_time,
        ReferencePoint::Center => reference_point + item.rel_time - duration / 2.0,
        ReferencePoint::End => reference_point + item.rel_time - duration,
    }
}

/// For each item, the index of the one it is placed against.
fn get_references(block: &Block) -> Result<Vec<Option<usize>>> {
    let mut labels = BTreeMap::new();
    for (index, item) in block.items.iter().enumerate() {
        if let Some(label) = &item.label
            && labels.insert(label.as_str(), index).is_some()
        {
            return Err(get_error(format!(
                "two operations of {} have the label '{label}'",
                get_schedule_name(&block.name)
            )));
        }
    }
    let get_reference = |(index, item): (usize, &Item)| match &item.reference {
        Reference::Previous => Ok(index.checked_sub(1)),
        Reference::Index(reference) => Ok(Some(*reference)),
        Reference::Label(label) => match labels.get(label.as_str()) {
            Some(&reference) => Ok(Some(reference)),
            None => Err(get_error(format!(
                "an operation of {} is placed against '{label}', a label no operation of it \
                 has",
                get_schedule_name(&block.name)
            ))),
        },
    };
    block.items.iter().enumerate().map(get_reference).collect()
}

/// The items, each after the one it is placed against; none if that cannot be.
fn get_order(references: &[Option<usize>]) -> Option<Vec<usize>> {
    let mut followers = vec![Vec::new(); references.len()];
    let mut order = Vec::with_capacity(references.len());
    for (index, reference) in references.iter().enumerate() {
        match reference {
            Some(reference) => followers[*reference].push(index),
            None => order.push(index),
        }
    }
    let mut next = 0;
    while let Some(&index) = order.get(next) {
        order.extend(&followers[index]);
        next += 1;
    }
    (order.len() == references.len()).then_some(order)
}

fn get_least(times: impl Iterator<Item = f64>) -> f64 {
    times.fold(f64::INFINITY, f64::min)
}

fn get_error(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
