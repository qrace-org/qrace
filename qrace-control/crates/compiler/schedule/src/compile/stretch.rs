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

//! The solving of the delays with a stretch that a schedule is left with: how long each is,
//! once everything else has its length.
//!
//! A line is what is placed one after another between two `Synchronize`s, or between one and
//! the start or the end of its block. It starts as soon as what is before it allows and ends
//! where the next `Synchronize` is, which is as soon as every line into it allows with
//! nothing waited for a stretch: its delays with a stretch wait what is left.

use std::collections::{BTreeMap, BTreeSet};

use rfqontrol_error::{Error, ErrorKind, Result};

use super::timing::{Placement, get_order, get_placements, get_start};
use super::{Block, Node, get_schedule_name};
use crate::deferred::DeferredOperation;
use crate::linear::{TOLERANCE_NS, solve_shared};
use crate::pulse::{HARDWARE_BUFFER_TIME, PulseOperation, get_duration};
use crate::schedule::ReferencePoint;

/// The stretches that the delays of one line wait, each times its factor, and what they
/// come to together, in ns.
struct Equation {
    terms: BTreeMap<String, f64>,
    nanoseconds: f64,
}

/// Solves the stretches of a block and of the blocks in it together, and makes each delay
/// with a stretch the wait it then is.
pub(super) fn solve(block: &mut Block) -> Result<()> {
    if !has_stretch_delay(block) {
        return Ok(());
    }
    let mut equations = Vec::new();
    add_equations(block, &mut equations)?;
    let names: Vec<&String> = equations
        .iter()
        .flat_map(|equation| equation.terms.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let unknowns = names.len();
    let mut rows = Vec::with_capacity(equations.len());
    let mut lines = Vec::with_capacity(equations.len());
    for equation in &equations {
        let mut row = vec![0.0; unknowns + 1];
        let mut line = Vec::new();
        for (name, factor) in &equation.terms {
            let column = names.binary_search(&name).unwrap_or(0);
            row[column] = *factor;
            line.push(column);
        }
        row[unknowns] = equation.nanoseconds;
        rows.push(row);
        lines.push(line);
    }
    let solution = solve_shared(rows, unknowns, &lines).ok_or_else(|| {
        get_error(
            ErrorKind::InvalidInput,
            "no lengths of the stretches fit: the lines between two synchronizations cannot \
             all be made to end together"
                .to_owned(),
        )
    })?;
    let mut values = BTreeMap::new();
    for (name, value) in names.iter().zip(solution) {
        let Some(value) = value else {
            let message = format!(
                "the stretch '{name}' is not determined: more than one choice of lengths fits, \
                 such as different stretches on both sides of a synchronization"
            );
            return Err(get_error(ErrorKind::Unsupported, message));
        };
        if value < -TOLERANCE_NS {
            let message = format!(
                "the stretch '{name}' would be {} ns: what is on its line takes longer than \
                 there is",
                (value * 1e3).round() / 1e3
            );
            return Err(get_error(ErrorKind::InvalidInput, message));
        }
        values.insert((*name).clone(), value.max(0.0) * 1e-9);
    }
    set_delays(block, &values)
}

fn has_stretch_delay(block: &Block) -> bool {
    block.items.iter().any(|item| is_stretched(&item.node))
}

/// Whether a node is, or has in it, a delay with a stretch.
fn is_stretched(node: &Node) -> bool {
    match node {
        Node::Deferred(DeferredOperation::StretchDelay { .. }) => true,
        Node::Deferred(_) | Node::Operation(_) => false,
        Node::Block(inner) => has_stretch_delay(inner),
        Node::Conditional { body, .. } => is_stretched(body),
    }
}

/// How long a node lasts with nothing waited for a stretch, and the equations of what is in
/// it.
fn get_length(node: &Node, equations: &mut Vec<Equation>) -> Result<f64> {
    Ok(match node {
        Node::Operation(operation) => get_duration(operation),
        Node::Deferred(DeferredOperation::StretchDelay { duration, .. }) => *duration,
        Node::Deferred(_) => 0.0,
        Node::Block(inner) => add_equations(inner, equations)?,
        Node::Conditional { body, .. } => get_length(body, equations)? + HARDWARE_BUFFER_TIME,
    })
}

/// Adds the equations of the lines of a block and of the blocks in it, and returns how long
/// the block lasts with nothing waited for a stretch.
fn add_equations(block: &Block, equations: &mut Vec<Equation>) -> Result<f64> {
    let steps = block.items.iter().any(|item| {
        matches!(
            &item.node,
            Node::Operation(PulseOperation::SteppedOperation { operation, .. })
                if matches!(**operation, PulseOperation::IdlePulse { .. })
        )
    });
    if block.is_loop && steps && has_stretch_delay(block) {
        return Err(get_error(
            ErrorKind::Unsupported,
            "a stretch in a loop with a delay that steps differs from pass to pass: write the \
             loop out"
                .to_owned(),
        ));
    }
    let mut durations = Vec::with_capacity(block.items.len());
    for item in &block.items {
        durations.push(get_length(&item.node, equations)?);
    }
    let placements = get_placements(block)?;
    let order = get_order(&placements).ok_or_else(|| {
        let name = get_schedule_name(&block.name);
        let message = format!("operations of {name} are placed against each other in a circle");
        get_error(ErrorKind::InvalidInput, message)
    })?;
    // As soon as possible.
    let mut times = vec![0.0_f64; block.items.len()];
    for &index in &order {
        times[index] = placements[index]
            .iter()
            .map(|placement| {
                let (time, duration) = placement
                    .reference
                    .map_or((0.0, 0.0), |other| (times[other], durations[other]));
                get_start(placement, time, duration, durations[index])
            })
            .fold(f64::NEG_INFINITY, f64::max);
    }
    let first = times.iter().copied().fold(0.0, f64::min);
    times.iter_mut().for_each(|time| *time -= first);
    let end = times
        .iter()
        .zip(&durations)
        .fold(0.0_f64, |end, (time, duration)| end.max(time + duration));
    let length = block.duration.map_or(end, |given| given.max(end));
    if block
        .items
        .iter()
        .any(|item| matches!(item.node, Node::Deferred(_)))
    {
        add_line_equations(
            block,
            &placements,
            &order,
            &times,
            &durations,
            length,
            equations,
        )?;
    }
    let passes = f64::from(block.repetitions);
    Ok(length * passes)
}

/// Adds the equations of the lines of one block.
fn add_line_equations(
    block: &Block,
    placements: &[Vec<Placement>],
    order: &[usize],
    times: &[f64],
    durations: &[f64],
    length: f64,
    equations: &mut Vec<Equation>,
) -> Result<()> {
    let count = block.items.len();
    let is_point = |index: usize| {
        matches!(
            block.items[index].node,
            Node::Deferred(DeferredOperation::Synchronize {})
        )
    };
    // The start of the first operation is the start of the block: what is placed against it
    // follows nothing.
    let starts_block =
        matches!(placements.first().map(Vec::as_slice), Some([only]) if only.reference.is_none());
    // What follows each item: the item, and how long after its start the other starts.
    let mut followers = vec![Vec::new(); count];
    let mut groups: Vec<usize> = (0..count).collect();
    for (index, of_item) in placements.iter().enumerate() {
        for placement in of_item {
            let Some(other) = placement.reference else {
                continue;
            };
            if starts_block
                && other == 0
                && placement.ref_pt == ReferencePoint::Start
                && !placement.is_exact
            {
                continue;
            }
            let after = get_start(placement, 0.0, durations[other], durations[index]);
            followers[other].push((index, after));
            if !is_point(index) && !is_point(other) {
                let (first, second) = (find(&mut groups, index), find(&mut groups, other));
                groups[first.max(second)] = first.min(second);
            }
        }
    }
    // The delays with a stretch of each group of what follows one another, in order.
    let mut delays: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for &index in order {
        if matches!(
            block.items[index].node,
            Node::Deferred(DeferredOperation::StretchDelay { .. })
        ) {
            delays
                .entry(find(&mut groups, index))
                .or_default()
                .push(index);
        }
    }
    for delays in delays.values() {
        // The longest way from the start of the block through all of them.
        let mut reach = vec![f64::NEG_INFINITY; count];
        reach[delays[0]] = times[delays[0]];
        let mut next = 1;
        for &index in order {
            if reach[index] == f64::NEG_INFINITY {
                continue;
            }
            if delays.get(next) == Some(&index) {
                next += 1;
            }
            for &(follower, after) in &followers[index] {
                if !is_point(follower) {
                    reach[follower] = reach[follower].max(reach[index] + after);
                }
            }
        }
        // Each is reached from the one before it, or they are side by side.
        if delays
            .windows(2)
            .any(|pair| !is_after(&followers, &is_point, pair[0], pair[1]))
        {
            return Err(get_error(
                ErrorKind::Unsupported,
                "delays with a stretch side by side between two synchronizations, as on two \
                 frames of a qubit, are not implemented: put a Synchronize, a 'barrier', \
                 between them"
                    .to_owned(),
            ));
        }
        // What is left until where the line ends.
        let mut left = f64::INFINITY;
        for index in (0..count).filter(|&index| reach[index] > f64::NEG_INFINITY) {
            if followers[index].is_empty() {
                left = left.min(length - (reach[index] + durations[index]));
            }
            for &(follower, after) in &followers[index] {
                if is_point(follower) {
                    left = left.min(times[follower] - (reach[index] + after));
                }
            }
        }
        let mut terms: BTreeMap<String, f64> = BTreeMap::new();
        for &index in delays {
            let Node::Deferred(DeferredOperation::StretchDelay { stretches, .. }) =
                &block.items[index].node
            else {
                continue;
            };
            for (name, factor) in stretches {
                *terms.entry(name.clone()).or_default() += factor;
            }
        }
        terms.retain(|_, factor| *factor != 0.0);
        equations.push(Equation {
            terms,
            nanoseconds: if left.is_finite() { left * 1e9 } else { 0.0 },
        });
    }
    Ok(())
}

/// Whether `later` follows `earlier` without a `Synchronize` between them.
fn is_after(
    followers: &[Vec<(usize, f64)>],
    is_point: &impl Fn(usize) -> bool,
    earlier: usize,
    later: usize,
) -> bool {
    let mut seen = BTreeSet::new();
    let mut found = vec![earlier];
    while let Some(index) = found.pop() {
        if index == later {
            return true;
        }
        for &(follower, _) in &followers[index] {
            if !is_point(follower) && seen.insert(follower) {
                found.push(follower);
            }
        }
    }
    false
}

/// The first item of the group an item is in, with the way to it made shorter.
fn find(groups: &mut [usize], mut index: usize) -> usize {
    while groups[index] != index {
        groups[index] = groups[groups[index]];
        index = groups[index];
    }
    index
}

/// Makes each delay with a stretch the wait it is with these values of the stretches.
fn set_delays(block: &mut Block, values: &BTreeMap<String, f64>) -> Result<()> {
    for item in &mut block.items {
        set_node_delays(&mut item.node, values)?;
    }
    Ok(())
}

fn set_node_delays(node: &mut Node, values: &BTreeMap<String, f64>) -> Result<()> {
    match node {
        Node::Deferred(DeferredOperation::StretchDelay {
            duration,
            stretches,
        }) => {
            let seconds = stretches.iter().fold(*duration, |sum, (name, factor)| {
                sum + factor * values.get(name).copied().unwrap_or(0.0)
            });
            if seconds * 1e9 < -TOLERANCE_NS {
                let message = format!(
                    "a delay with a stretch comes to {} ns, and a duration cannot be negative",
                    seconds * 1e9
                );
                return Err(get_error(ErrorKind::InvalidInput, message));
            }
            // To the attosecond, as a duration in 'dt' is.
            let duration = (seconds.max(0.0) * 1e18).round() / 1e18;
            *node = Node::Operation(PulseOperation::IdlePulse { duration });
        }
        Node::Deferred(_) | Node::Operation(_) => {}
        Node::Block(inner) => set_delays(inner, values)?,
        Node::Conditional { body, .. } => set_node_delays(body, values)?,
    }
    Ok(())
}

fn get_error(kind: ErrorKind, message: String) -> Error {
    Error::new(kind, message)
}
