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

use super::{Block, Node, Reference, get_schedule_name};
use crate::pulse::{HARDWARE_BUFFER_TIME, get_duration};
use crate::schedule::ReferencePoint;

/// How much longer than the length it is given a block's operations may take, in seconds.
const TOLERANCE: f64 = 1e-11;

/// Sets the time of every item of the block and of the blocks inside it, and returns how long
/// the block lasts: all its passes.
///
/// An item starts as soon as what it is placed against allows, or as late as it allows in a
/// block that is late. If one would start before the start of its block, the whole block is
/// moved so that it does not; in a late block that is given a length, so that the last ends with
/// the block.
pub(super) fn set_times(block: &mut Block) -> Result<f64> {
    block.pass_duration = set_pass_times(block)?;
    // Added up pass by pass, as the passes themselves are placed.
    Ok((0..block.repetitions).fold(0.0, |duration, _| duration + block.pass_duration))
}

/// Sets the times of what a node is made of, and returns how long the node lasts.
fn set_node_times(node: &mut Node) -> Result<f64> {
    Ok(match node {
        Node::Operation(operation) => get_duration(operation),
        Node::Block(inner) => set_times(inner)?,
        Node::Conditional { body, duration, .. } => {
            *duration = set_node_times(body)? + HARDWARE_BUFFER_TIME;
            *duration
        }
    })
}

/// Sets the time of every item in one pass of the block, and returns how long the pass lasts.
fn set_pass_times(block: &mut Block) -> Result<f64> {
    if block.items.is_empty() {
        return Err(get_error(format!(
            "{} has no operations",
            get_schedule_name(&block.name)
        )));
    }
    let mut durations = Vec::with_capacity(block.items.len());
    for item in &mut block.items {
        durations.push(set_node_times(&mut item.node)?);
    }
    let placements = get_placements(block)?;
    let order = get_order(&placements).ok_or_else(|| {
        get_error(format!(
            "operations of {} are placed against each other in a circle",
            get_schedule_name(&block.name)
        ))
    })?;

    for index in order {
        // The latest of the places the item may go, as qblox-scheduler takes it.
        let mut time = f64::NEG_INFINITY;
        for placement in &placements[index] {
            let (reference_time, reference_duration) = match placement.reference {
                Some(reference) => (block.items[reference].time, durations[reference]),
                None => (0.0, 0.0),
            };
            let start = get_start(
                placement,
                reference_time,
                reference_duration,
                durations[index],
            );
            time = time.max(start);
        }
        block.items[index].time = time;
    }
    let first = get_least(block.items.iter().map(|item| item.time));
    if first < 0.0 {
        for item in &mut block.items {
            item.time -= first;
        }
    }
    let ends = block.items.iter().zip(&durations);
    let end = ends.fold(0.0_f64, |end, (item, duration)| {
        end.max(item.time + duration)
    });
    let Some(given) = block.duration else {
        return Ok(end);
    };
    if !given.is_finite() || given < 0.0 {
        return Err(get_error(format!(
            "{} is given a duration of {given} s; a duration is a number, zero or more",
            get_schedule_name(&block.name)
        )));
    }
    if block.is_late && end < given {
        for item in &mut block.items {
            item.time += given - end;
        }
        return Ok(given);
    }
    // Past a hundredth of a nanosecond, which no sum of durations is off by.
    if end > given + TOLERANCE {
        return Err(get_error(format!(
            "{} is given {} ns and its operations take {} ns",
            get_schedule_name(&block.name),
            get_nanoseconds(given),
            get_nanoseconds(end)
        )));
    }
    Ok(given)
}

/// The arithmetic is qblox-scheduler's, term by term, so that the times are the same to the
/// last bit.
fn get_start(
    placement: &Placement,
    reference_time: f64,
    reference_duration: f64,
    duration: f64,
) -> f64 {
    let item = placement;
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

/// A place an item may go, with the item it is placed against found.
struct Placement {
    /// The index of the item it is placed against; none for the start of the block.
    reference: Option<usize>,
    ref_pt: ReferencePoint,
    ref_pt_new: ReferencePoint,
    rel_time: f64,
}

/// For each item, the places it may go: its own first.
fn get_placements(block: &Block) -> Result<Vec<Vec<Placement>>> {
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
    let get_index = |label: &str| {
        labels.get(label).copied().ok_or_else(|| {
            get_error(format!(
                "an operation of {} is placed against '{label}', a label no operation of it \
                 has",
                get_schedule_name(&block.name)
            ))
        })
    };
    let mut placements = Vec::with_capacity(block.items.len());
    for (index, item) in block.items.iter().enumerate() {
        let reference = match &item.reference {
            Reference::Neighbour if block.is_late => {
                Some(index + 1).filter(|&next| next < block.items.len())
            }
            Reference::Neighbour => index.checked_sub(1),
            Reference::Index(reference) => Some(*reference),
            Reference::Label(label) => Some(get_index(label)?),
        };
        let mut of_item = vec![Placement {
            reference,
            ref_pt: item.ref_pt,
            ref_pt_new: item.ref_pt_new,
            rel_time: item.rel_time,
        }];
        for constraint in &item.more {
            of_item.push(Placement {
                reference: constraint.reference.as_deref().map(get_index).transpose()?,
                ref_pt: constraint.ref_pt,
                ref_pt_new: constraint.ref_pt_new,
                rel_time: constraint.rel_time,
            });
        }
        placements.push(of_item);
    }
    Ok(placements)
}

/// The items, each after all it is placed against; none if that cannot be.
fn get_order(placements: &[Vec<Placement>]) -> Option<Vec<usize>> {
    let mut followers = vec![Vec::new(); placements.len()];
    let mut waiting = vec![0_usize; placements.len()];
    for (index, of_item) in placements.iter().enumerate() {
        for reference in of_item.iter().filter_map(|placement| placement.reference) {
            followers[reference].push(index);
            waiting[index] += 1;
        }
    }
    let mut order: Vec<usize> = (0..placements.len())
        .filter(|&index| waiting[index] == 0)
        .collect();
    let mut next = 0;
    while let Some(&index) = order.get(next) {
        for &follower in &followers[index] {
            waiting[follower] -= 1;
            if waiting[follower] == 0 {
                order.push(follower);
            }
        }
        next += 1;
    }
    (order.len() == placements.len()).then_some(order)
}

/// A number of seconds as nanoseconds, to the thousandth.
fn get_nanoseconds(seconds: f64) -> f64 {
    (seconds * 1e12).round() / 1e3
}

fn get_least(times: impl Iterator<Item = f64>) -> f64 {
    times.fold(f64::INFINITY, f64::min)
}

fn get_error(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
