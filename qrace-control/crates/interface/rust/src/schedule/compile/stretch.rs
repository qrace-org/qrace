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

//! The solving of the delays with a stretch that a schedule is left with: how long each is,
//! once everything else has its length.
//!
//! A line is what is placed one after another between two `Synchronize`s, or between one and
//! the start or the end of its block. It starts as soon as what is before it allows and ends
//! where the next `Synchronize` is, which is as soon as every line into it allows with
//! nothing waited for a stretch: its delays with a stretch wait what is left.

use std::collections::{BTreeMap, BTreeSet};

use crate::error::{Error, ErrorKind, Result};

use super::timing::{
    Placement, find_group, get_dependency_order, get_placements, get_start, is_at_block_start,
    join_groups,
};
use super::{Block, Node, get_schedule_name};
use crate::schedule::deferred::DeferredOperation;
use crate::schedule::linear::{TOLERANCE_NS, solve_shared};
use crate::schedule::pulse::{HARDWARE_BUFFER_TIME, PulseOperation, get_duration};
use crate::schedule::stepped::get_delay_step;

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
    let values = get_stretch_values(&equations)?;
    set_delays(block, &values)
}

/// The length of each stretch that the equations name, in seconds.
fn get_stretch_values(equations: &[Equation]) -> Result<BTreeMap<String, f64>> {
    // Each stretch once, in the order of its name: a column of the equations.
    let mut unique_names = BTreeSet::new();
    for equation in equations {
        unique_names.extend(equation.terms.keys());
    }
    let names: Vec<&String> = unique_names.into_iter().collect();
    let solution = solve_equations(equations, &names)?;

    let mut values = BTreeMap::new();
    for (name, value) in names.iter().zip(solution) {
        let Some(value) = value else {
            let message = format!(
                "the stretch '{name}' is not determined: more than one choice of lengths fits, \
                 such as different stretches on both sides of a synchronization"
            );
            return Err(get_error(ErrorKind::Unsupported, message));
        };
        check_is_not_negative(name, value)?;
        values.insert((*name).clone(), value.max(0.0) * 1e-9);
    }
    Ok(values)
}

/// Refuses a stretch that comes to less than 0.
fn check_is_not_negative(stretch: &str, nanoseconds: f64) -> Result<()> {
    if nanoseconds < -TOLERANCE_NS {
        let message = format!(
            "the stretch '{stretch}' would be {} ns: what is on its line takes longer than \
             there is",
            (nanoseconds * 1e3).round() / 1e3
        );
        return Err(get_error(ErrorKind::InvalidInput, message));
    }
    Ok(())
}

/// Solves the equations, in ns, for the stretch of each column; none for one that they do
/// not determine.
fn solve_equations(equations: &[Equation], names: &[&String]) -> Result<Vec<Option<f64>>> {
    let unknowns = names.len();
    let mut rows = Vec::with_capacity(equations.len());
    let mut lines = Vec::with_capacity(equations.len());
    for equation in equations {
        // The last number of a row is what its terms come to together.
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
    match solve_shared(rows, unknowns, &lines) {
        Some(solution) => Ok(solution),
        None => Err(get_error(
            ErrorKind::InvalidInput,
            "no lengths of the stretches fit: the lines between two synchronizations cannot \
             all be made to end together"
                .to_owned(),
        )),
    }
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

/// Adds the equations of the lines of a block and of the blocks in it, and returns how long
/// the block lasts with nothing waited for a stretch.
fn add_equations(block: &Block, equations: &mut Vec<Equation>) -> Result<f64> {
    check_loop_can_stretch(block)?;
    let mut durations = Vec::with_capacity(block.items.len());
    for item in &block.items {
        durations.push(get_unstretched_duration(&item.node, equations)?);
    }
    let placements = get_placements(block)?;
    let Some(order) = get_dependency_order(&placements) else {
        let name = get_schedule_name(&block.name);
        let message = format!("operations of {name} are placed against each other in a circle");
        return Err(get_error(ErrorKind::InvalidInput, message));
    };

    let times = get_early_times(&placements, &order, &durations);
    let mut end = 0.0_f64;
    for (time, duration) in times.iter().zip(&durations) {
        end = end.max(time + duration);
    }
    let length = match block.duration {
        Some(given) => given.max(end),
        None => end,
    };

    let has_deferred = block
        .items
        .iter()
        .any(|item| matches!(item.node, Node::Deferred(_)));
    if has_deferred {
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

fn check_loop_can_stretch(block: &Block) -> Result<()> {
    let has_stepped_delay = block.items.iter().any(|item| {
        matches!(&item.node, Node::Operation(operation) if get_delay_step(operation).is_some())
    });
    if block.is_loop && has_stepped_delay && has_stretch_delay(block) {
        return Err(get_error(
            ErrorKind::Unsupported,
            "a stretch in a loop with a delay that steps differs from pass to pass: write the \
             loop out"
                .to_owned(),
        ));
    }
    Ok(())
}

/// How long a node lasts with nothing waited for a stretch. Adds the equations of what is in
/// it on the way.
fn get_unstretched_duration(node: &Node, equations: &mut Vec<Equation>) -> Result<f64> {
    Ok(match node {
        Node::Operation(operation) => get_duration(operation),
        Node::Deferred(DeferredOperation::StretchDelay { duration, .. }) => *duration,
        Node::Deferred(_) => 0.0,
        Node::Block(inner) => add_equations(inner, equations)?,
        Node::Conditional { body, .. } => {
            get_unstretched_duration(body, equations)? + HARDWARE_BUFFER_TIME
        }
    })
}

/// The time of each item as soon as possible, the earliest of them at 0.
fn get_early_times(placements: &[Vec<Placement>], order: &[usize], durations: &[f64]) -> Vec<f64> {
    let mut times = vec![0.0_f64; durations.len()];
    for &index in order {
        // The latest of the places the item may go.
        let mut latest = f64::NEG_INFINITY;
        for placement in &placements[index] {
            let (time, duration) = match placement.reference {
                Some(other) => (times[other], durations[other]),
                None => (0.0, 0.0),
            };
            let start = get_start(placement, time, duration, durations[index]);
            latest = latest.max(start);
        }
        times[index] = latest;
    }
    let mut first = 0.0_f64;
    for &time in &times {
        first = first.min(time);
    }
    for time in &mut times {
        *time -= first;
    }
    times
}

/// What of the items of one block follows what, for the lines between its synchronizations.
struct Lines {
    /// For each item, those that follow it, and how long after its start each starts.
    followers: Vec<Vec<(usize, f64)>>,
    /// The delays with a stretch of each group of what follows one another, in order.
    delays: BTreeMap<usize, Vec<usize>>,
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
    let lines = get_lines(block, placements, order, durations);
    for delays in lines.delays.values() {
        let reach = get_reach(block, &lines.followers, order, times, delays);
        check_are_in_line(block, &lines.followers, delays)?;
        let left = get_time_left(block, &lines.followers, &reach, times, durations, length);
        equations.push(get_equation(block, delays, left));
    }
    Ok(())
}

fn is_point(block: &Block, index: usize) -> bool {
    matches!(
        block.items[index].node,
        Node::Deferred(DeferredOperation::Synchronize {})
    )
}

fn get_lines(
    block: &Block,
    placements: &[Vec<Placement>],
    order: &[usize],
    durations: &[f64],
) -> Lines {
    let followers = get_followers(placements, durations);
    let delays = get_delays_by_group(block, &followers, order);
    Lines { followers, delays }
}

/// For each item, those that follow it, and how long after its start each starts.
fn get_followers(placements: &[Vec<Placement>], durations: &[f64]) -> Vec<Vec<(usize, f64)>> {
    let mut followers = vec![Vec::new(); durations.len()];
    for (index, of_item) in placements.iter().enumerate() {
        for placement in of_item {
            let Some(other) = placement.reference else {
                continue;
            };
            // What is against the start of the block follows nothing.
            if is_at_block_start(placement, placements) && !placement.is_exact {
                continue;
            }
            let after = get_start(placement, 0.0, durations[other], durations[index]);
            followers[other].push((index, after));
        }
    }
    followers
}

/// The delays with a stretch of each group of what follows one another, in order.
fn get_delays_by_group(
    block: &Block,
    followers: &[Vec<(usize, f64)>],
    order: &[usize],
) -> BTreeMap<usize, Vec<usize>> {
    // Each item starts as a group of its own; those that follow one another are joined, but
    // not through a `Synchronize`.
    let mut groups: Vec<usize> = (0..block.items.len()).collect();
    for (index, after_it) in followers.iter().enumerate() {
        for &(follower, _) in after_it {
            if !is_point(block, follower) && !is_point(block, index) {
                join_groups(&mut groups, follower, index);
            }
        }
    }
    let mut delays: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for &index in order {
        if matches!(
            block.items[index].node,
            Node::Deferred(DeferredOperation::StretchDelay { .. })
        ) {
            delays
                .entry(find_group(&mut groups, index))
                .or_default()
                .push(index);
        }
    }
    delays
}

/// The longest way from the start of the block through all of the delays of a group, to
/// each item: minus infinity for what is not reached.
fn get_reach(
    block: &Block,
    followers: &[Vec<(usize, f64)>],
    order: &[usize],
    times: &[f64],
    delays: &[usize],
) -> Vec<f64> {
    let mut reach = vec![f64::NEG_INFINITY; block.items.len()];
    reach[delays[0]] = times[delays[0]];
    for &index in order {
        if reach[index] == f64::NEG_INFINITY {
            continue;
        }
        for &(follower, after) in &followers[index] {
            if !is_point(block, follower) {
                reach[follower] = reach[follower].max(reach[index] + after);
            }
        }
    }
    reach
}

/// Fails unless each delay of a group follows the one before it.
fn check_are_in_line(
    block: &Block,
    followers: &[Vec<(usize, f64)>],
    delays: &[usize],
) -> Result<()> {
    for pair in delays.windows(2) {
        if !is_after(block, followers, pair[0], pair[1]) {
            return Err(get_error(
                ErrorKind::Unsupported,
                "delays with a stretch side by side between two synchronizations, as on two \
                 frames of a qubit, are not implemented: put a Synchronize, a 'barrier', \
                 between them"
                    .to_owned(),
            ));
        }
    }
    Ok(())
}

/// What is left until where the line ends, in seconds.
fn get_time_left(
    block: &Block,
    followers: &[Vec<(usize, f64)>],
    reach: &[f64],
    times: &[f64],
    durations: &[f64],
    length: f64,
) -> f64 {
    let mut left = f64::INFINITY;
    for index in 0..block.items.len() {
        if reach[index] <= f64::NEG_INFINITY {
            continue;
        }
        if followers[index].is_empty() {
            left = left.min(length - (reach[index] + durations[index]));
        }
        for &(follower, after) in &followers[index] {
            if is_point(block, follower) {
                left = left.min(times[follower] - (reach[index] + after));
            }
        }
    }
    left
}

/// The stretches of the delays of a line, added up, against the time that is left for them.
fn get_equation(block: &Block, delays: &[usize], left: f64) -> Equation {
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
    let nanoseconds = if left.is_finite() { left * 1e9 } else { 0.0 };
    Equation { terms, nanoseconds }
}

/// Whether `later` follows `earlier` without a `Synchronize` between them.
fn is_after(block: &Block, followers: &[Vec<(usize, f64)>], earlier: usize, later: usize) -> bool {
    let mut seen = BTreeSet::new();
    let mut found = vec![earlier];
    while let Some(index) = found.pop() {
        if index == later {
            return true;
        }
        for &(follower, _) in &followers[index] {
            if !is_point(block, follower) && seen.insert(follower) {
                found.push(follower);
            }
        }
    }
    false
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
            let duration = get_stretched_duration(*duration, stretches, values)?;
            *node = Node::Operation(PulseOperation::IdlePulse { duration });
        }
        Node::Deferred(_) | Node::Operation(_) => {}
        Node::Block(inner) => set_delays(inner, values)?,
        Node::Conditional { body, .. } => set_node_delays(body, values)?,
    }
    Ok(())
}

/// Seconds a delay lasts: its own duration and each of its stretches times its factor.
fn get_stretched_duration(
    duration: f64,
    stretches: &BTreeMap<String, f64>,
    values: &BTreeMap<String, f64>,
) -> Result<f64> {
    let mut seconds = duration;
    for (name, factor) in stretches {
        seconds += *factor * values.get(name).copied().unwrap_or(0.0);
    }
    if seconds * 1e9 < -TOLERANCE_NS {
        let message = format!(
            "a delay with a stretch comes to {} ns, and a duration cannot be negative",
            seconds * 1e9
        );
        return Err(get_error(ErrorKind::InvalidInput, message));
    }
    // To the attosecond, as a duration in 'dt' is.
    Ok((seconds.max(0.0) * 1e18).round() / 1e18)
}

fn get_error(kind: ErrorKind, message: String) -> Error {
    Error::new(kind, message)
}
