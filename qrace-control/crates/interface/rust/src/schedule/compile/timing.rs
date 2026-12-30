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

//! The time of every operation, from what each is placed against.

use std::collections::BTreeMap;

use crate::error::{Error, ErrorKind, Result};

use super::{Block, Node, Reference, get_block_stretch, get_schedule_name};
use crate::schedule::pulse::{HARDWARE_BUFFER_TIME, get_duration};
use crate::schedule::untimed::ReferencePoint;

/// How much longer than the length it is given a block's operations may take, in seconds.
const TOLERANCE: f64 = 1e-11;

/// Sets the time of every item of the block and of the blocks inside it, and returns how long
/// the block lasts: all its passes.
///
/// An item starts as soon as what it is placed against allows, or as late as it allows in a
/// block that is late. If one would start before the start of its block, the whole block is
/// moved so that it does not; in a late block that is given a length, so that the last ends with
/// the block. In a block that is in order, each item is then moved as late as what follows it
/// allows.
pub(super) fn set_times(block: &mut Block) -> Result<f64> {
    block.pass_duration = set_pass_times(block)?;
    // Added up pass by pass, as the passes themselves are placed.
    let stretch = get_block_stretch(block);
    let mut duration = 0.0;
    for pass in 0..block.repetitions {
        duration += block.pass_duration + stretch * f64::from(pass);
    }
    Ok(duration)
}

/// Sets the times of what a node is made of, and returns how long the node lasts.
fn set_node_times(node: &mut Node) -> Result<f64> {
    Ok(match node {
        Node::Operation(operation) => get_duration(operation),
        // A delay with a stretch is solved, and is a pulse, before the times are set.
        Node::Deferred(_) => 0.0,
        Node::Block(inner) => set_times(inner)?,
        Node::Conditional { body, duration, .. } => {
            *duration = set_node_times(body)? + HARDWARE_BUFFER_TIME;
            *duration
        }
    })
}

/// Sets the time of every item in one pass of the block, and returns how long the pass lasts.
fn set_pass_times(block: &mut Block) -> Result<f64> {
    check_has_operations(block)?;
    // What each item is made of gets its times first: how long the item lasts follows.
    let mut durations = Vec::with_capacity(block.items.len());
    for item in &mut block.items {
        durations.push(set_node_times(&mut item.node)?);
    }
    let placements = get_placements(block)?;
    let Some(order) = get_dependency_order(&placements) else {
        return Err(get_error(format!(
            "operations of {} are placed against each other in a circle",
            get_schedule_name(&block.name)
        )));
    };

    set_early_times(block, &placements, &order, &durations);
    move_after_start(block);
    let mut end = 0.0_f64;
    for (item, duration) in block.items.iter().zip(&durations) {
        end = end.max(item.time + duration);
    }
    let length = apply_given_duration(block, end)?;
    if block.is_in_order {
        set_late_times(block, &placements, &durations, length)?;
    }
    Ok(length)
}

/// Refuses a schedule with no operations.
fn check_has_operations(block: &Block) -> Result<()> {
    if block.items.is_empty() {
        return Err(get_error(format!(
            "{} has no operations",
            get_schedule_name(&block.name)
        )));
    }
    Ok(())
}

/// Puts each item as soon as what it is placed against allows.
fn set_early_times(
    block: &mut Block,
    placements: &[Vec<Placement>],
    order: &[usize],
    durations: &[f64],
) {
    for &index in order {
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
}

/// Moves the whole block later, if an item of it would start before it does.
fn move_after_start(block: &mut Block) {
    let mut first = f64::INFINITY;
    for item in &block.items {
        first = first.min(item.time);
    }
    if first < 0.0 {
        for item in &mut block.items {
            item.time -= first;
        }
    }
}

/// How long a pass of the block lasts, its operations ending at `end`: its given length, if it
/// has one. In a block that is late, the items are moved to end with it.
fn apply_given_duration(block: &mut Block, end: f64) -> Result<f64> {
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

/// Moves each item of a block that is in order, timed as soon as possible, as late as what is
/// placed after it allows, within the `length` of the block: an item that nothing is placed
/// after ends with the block, which is no longer for it.
///
/// A placement only says what an item follows, except one that names the point of the item
/// it places: the two items then stay where they are against each other, and move as one. So
/// does an item against the start of the block, which then stays where it is. A placement
/// against the start of the first item, which starts the block, holds nothing back: it is a
/// placement against the start of the block, which is what a converted program means by it.
fn set_late_times(
    block: &mut Block,
    placements: &[Vec<Placement>],
    durations: &[f64],
    length: f64,
) -> Result<()> {
    let groups = get_groups(block, placements);
    let mut latest = get_latest_starts(&groups, durations, length);
    let precedences = get_precedences(&groups, placements, durations);
    push_back_starts(block, &precedences, &mut latest)?;

    for (index, item) in block.items.iter_mut().enumerate() {
        let group = groups.group_of[index];
        // A group that cannot move stays where it is to the last bit.
        if latest[group] > groups.firsts[group] {
            item.time = latest[group] + groups.get_offset(index);
        }
    }
    Ok(())
}

/// The items of a block that move as one, each group named by the first of them.
struct Groups {
    /// The group of each item.
    group_of: Vec<usize>,
    /// The time of each item as soon as possible.
    soon: Vec<f64>,
    /// Where each group starts as soon as possible.
    firsts: Vec<f64>,
    /// Whether an item holds its group where it is: it names a point against the start of
    /// the block.
    is_pinned: Vec<bool>,
}

impl Groups {
    /// Seconds from the start of an item's group to the start of the item.
    fn get_offset(&self, index: usize) -> f64 {
        self.soon[index] - self.firsts[self.group_of[index]]
    }
}

fn get_groups(block: &Block, placements: &[Vec<Placement>]) -> Groups {
    let count = block.items.len();
    let soon: Vec<f64> = block.items.iter().map(|item| item.time).collect();
    // Each item starts as a group of its own.
    let mut groups: Vec<usize> = (0..count).collect();
    let mut is_pinned = vec![false; count];
    for (index, of_item) in placements.iter().enumerate() {
        for placement in of_item.iter().filter(|placement| placement.is_exact) {
            match placement.reference {
                Some(reference) => join_groups(&mut groups, index, reference),
                None => is_pinned[index] = true,
            }
        }
    }
    let group_of: Vec<usize> = (0..count)
        .map(|index| find_group(&mut groups, index))
        .collect();
    let mut firsts = vec![f64::INFINITY; count];
    for (index, &group) in group_of.iter().enumerate() {
        firsts[group] = firsts[group].min(soon[index]);
    }
    Groups {
        group_of,
        soon,
        firsts,
        is_pinned,
    }
}

/// The latest each group may start so that all of it ends within the block.
fn get_latest_starts(groups: &Groups, durations: &[f64], length: f64) -> Vec<f64> {
    let mut latest = vec![f64::INFINITY; groups.group_of.len()];
    for (index, &group) in groups.group_of.iter().enumerate() {
        let bound = length - durations[index] - groups.get_offset(index);
        latest[group] = latest[group].min(bound);
    }
    for (index, &group) in groups.group_of.iter().enumerate() {
        if groups.is_pinned[index] {
            latest[group] = groups.firsts[group];
        }
    }
    latest
}

/// An order between two groups: the group `earlier` starts no later than the start of the
/// group `later` plus `gap`.
struct Precedence {
    earlier: usize,
    later: usize,
    gap: f64,
}

/// The orders that the placements give between groups.
fn get_precedences(
    groups: &Groups,
    placements: &[Vec<Placement>],
    durations: &[f64],
) -> Vec<Precedence> {
    let group_of = &groups.group_of;
    let mut precedences = Vec::new();
    for (index, of_item) in placements.iter().enumerate().rev() {
        for placement in of_item {
            let Some(reference) = placement.reference else {
                continue;
            };
            if placement.is_exact
                || is_at_block_start(placement, placements)
                || group_of[reference] == group_of[index]
            {
                continue;
            }
            let point = groups.get_offset(reference)
                + get_point_offset(placement.ref_pt, durations[reference]);
            let new_point =
                groups.get_offset(index) + get_point_offset(placement.ref_pt_new, durations[index]);
            precedences.push(Precedence {
                earlier: group_of[reference],
                later: group_of[index],
                gap: new_point - point - placement.rel_time,
            });
        }
    }
    precedences
}

/// Pushes the latest starts back from the end, until each order is kept.
fn push_back_starts(block: &Block, precedences: &[Precedence], latest: &mut [f64]) -> Result<()> {
    // As many rounds as there are groups at most, as each round settles one more of them at
    // least.
    let count = block.items.len();
    let mut rounds = 0;
    loop {
        let mut is_settled = true;
        for precedence in precedences {
            let bound = latest[precedence.later] + precedence.gap;
            if bound < latest[precedence.earlier] {
                latest[precedence.earlier] = bound;
                is_settled = false;
            }
        }
        if is_settled {
            return Ok(());
        }
        rounds += 1;
        if rounds > count {
            return Err(get_error(format!(
                "operations of {} are placed against each other so that they cannot all be \
                 placed as late as possible",
                get_schedule_name(&block.name)
            )));
        }
    }
}

/// Whether a placement is against the start of the first item, when that item starts the
/// block: nothing is placed before it, so this is the start of the block.
pub(super) fn is_at_block_start(placement: &Placement, placements: &[Vec<Placement>]) -> bool {
    let is_first_at_start =
        matches!(placements.first().map(Vec::as_slice), Some([only]) if only.reference.is_none());
    is_first_at_start && placement.reference == Some(0) && placement.ref_pt == ReferencePoint::Start
}

/// Puts the groups two items are in together, under the first item of both. `groups` holds,
/// for each item, one before it in its group, or itself.
pub(super) fn join_groups(groups: &mut [usize], one: usize, other: usize) {
    let (first, second) = (find_group(groups, one), find_group(groups, other));
    groups[first.max(second)] = first.min(second);
}

/// The first item of the group an item is in, with the way to it made shorter.
pub(super) fn find_group(groups: &mut [usize], mut index: usize) -> usize {
    while groups[index] != index {
        groups[index] = groups[groups[index]];
        index = groups[index];
    }
    index
}

/// Seconds from the start of an item that lasts `duration` to one of its points.
fn get_point_offset(point: ReferencePoint, duration: f64) -> f64 {
    match point {
        ReferencePoint::Start => 0.0,
        ReferencePoint::Center => duration / 2.0,
        ReferencePoint::End => duration,
    }
}

/// When an item that lasts `duration` starts, at a place it may go.
///
/// The arithmetic is qblox-scheduler's, term by term, so that the times are the same to the
/// last bit.
pub(super) fn get_start(
    placement: &Placement,
    reference_time: f64,
    reference_duration: f64,
    duration: f64,
) -> f64 {
    let reference_point = match placement.ref_pt {
        ReferencePoint::Start => reference_time,
        ReferencePoint::Center => reference_time + reference_duration / 2.0,
        ReferencePoint::End => reference_time + reference_duration,
    };
    match placement.ref_pt_new {
        ReferencePoint::Start => reference_point + placement.rel_time,
        ReferencePoint::Center => reference_point + placement.rel_time - duration / 2.0,
        ReferencePoint::End => reference_point + placement.rel_time - duration,
    }
}

/// A place an item may go, with the item it is placed against found.
pub(super) struct Placement {
    /// The index of the item it is placed against; none for the start of the block.
    pub(super) reference: Option<usize>,
    pub(super) ref_pt: ReferencePoint,
    ref_pt_new: ReferencePoint,
    rel_time: f64,
    /// Whether it names the point of the item it places.
    pub(super) is_exact: bool,
}

/// For each item, the places it may go: its own first.
pub(super) fn get_placements(block: &Block) -> Result<Vec<Vec<Placement>>> {
    let positions = get_label_positions(block)?;
    let mut placements = Vec::with_capacity(block.items.len());
    for (index, item) in block.items.iter().enumerate() {
        let reference = match &item.reference {
            // The last item of a late block has none after it: it goes at the end.
            Reference::Neighbour if block.is_late => {
                Some(index + 1).filter(|&next| next < block.items.len())
            }
            Reference::Neighbour => index.checked_sub(1),
            Reference::Index(reference) => Some(*reference),
            Reference::Label(label) => Some(get_labelled_index(block, &positions, label)?),
        };
        let mut of_item = vec![Placement {
            reference,
            ref_pt: item.ref_pt,
            ref_pt_new: item.ref_pt_new,
            rel_time: item.rel_time,
            is_exact: item.is_exact,
        }];
        for constraint in &item.constraints {
            let reference = match &constraint.reference {
                Some(label) => Some(get_labelled_index(block, &positions, label)?),
                None => None,
            };
            of_item.push(Placement {
                reference,
                ref_pt: constraint.ref_pt,
                ref_pt_new: constraint.ref_pt_new,
                rel_time: constraint.rel_time,
                is_exact: constraint.is_exact,
            });
        }
        placements.push(of_item);
    }
    Ok(placements)
}

/// The index of the item that has each label.
fn get_label_positions(block: &Block) -> Result<BTreeMap<&str, usize>> {
    let mut positions = BTreeMap::new();
    for (index, item) in block.items.iter().enumerate() {
        if let Some(label) = &item.label
            && positions.insert(label.as_str(), index).is_some()
        {
            return Err(get_error(format!(
                "two operations of {} have the label '{label}'",
                get_schedule_name(&block.name)
            )));
        }
    }
    Ok(positions)
}

/// The index of the operation of the block that has the label.
fn get_labelled_index(
    block: &Block,
    positions: &BTreeMap<&str, usize>,
    label: &str,
) -> Result<usize> {
    let Some(&index) = positions.get(label) else {
        return Err(get_error(format!(
            "an operation of {} is placed against '{label}', a label no operation of it has",
            get_schedule_name(&block.name)
        )));
    };
    Ok(index)
}

/// The items, each after all it is placed against; none if that cannot be.
pub(super) fn get_dependency_order(placements: &[Vec<Placement>]) -> Option<Vec<usize>> {
    let mut followers = vec![Vec::new(); placements.len()];
    // How many of what each item is placed against are not in the order yet.
    let mut waiting = vec![0_usize; placements.len()];
    for (index, of_item) in placements.iter().enumerate() {
        for placement in of_item {
            if let Some(reference) = placement.reference {
                followers[reference].push(index);
                waiting[index] += 1;
            }
        }
    }
    let mut order: Vec<usize> = (0..placements.len())
        .filter(|&index| waiting[index] == 0)
        .collect();
    // The order grows while it is gone through, which a `for` loop over it cannot do.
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

fn get_error(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
