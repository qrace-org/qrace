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

//! Conditionals, loops and stepped pulses, and the checks that nothing else is played while\none of them is.

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_schedule::{
    Complex64, PulseOperation, TimedOperation, get_duration, get_operation_of_pass,
};

use super::super::feedback::{Feedback, LatchReset};
use super::super::program::MIN_TIME_BETWEEN_OPERATIONS;
use super::super::stepped::{MAX_STEPPED_PASSES, Step};
use super::super::time::to_grid_time;
use super::pulses::{RAMP_STITCHING_DURATION, convert_timed, get_pulse_shape, get_stacked_pulses};
use super::{ONE, Operation, OperationKind, SCHEDULE_START, sort_operations};

/// A `ConditionalOperation` as the sequencer's operations, with when it starts and when it is
/// over. Nothing if its port and clock play none of it. `index` is its place in what it is in.
pub(super) fn get_conditional(
    timed: &TimedOperation,
    index: usize,
    name: &str,
    port: &str,
    clock: &str,
    feedback: &Feedback,
) -> Result<Option<(i64, i64, Vec<Operation>)>> {
    let PulseOperation::ConditionalOperation {
        feedback_trigger_label,
        other_feedback_trigger_labels,
        feedback_trigger_operator,
        operations: inner_operations,
        ..
    } = &timed.operation
    else {
        return Ok(None);
    };
    let labels = std::iter::once(feedback_trigger_label).chain(other_feedback_trigger_labels);
    let inside: Vec<(usize, String, &TimedOperation, Complex64)> = inner_operations
        .iter()
        .enumerate()
        .map(|(inner_index, inner)| {
            let inner_name = format!("operation {inner_index} of {name}");
            (index, inner_name, inner, ONE)
        })
        .collect();
    // The pulses of a conditional that overlap are added to one another.
    let stacked = get_stacked_pulses(&inside, port, clock)?;
    let mut body = Vec::new();
    for (_, inner_name, inner, _) in &inside {
        if stacked.is_some() && get_pulse_shape(&inner.operation, port, clock)?.is_some() {
            continue;
        }
        let (_, _, converted) = convert_timed(inner, inner_name, port, clock, ONE)?;
        if has_repeat(&converted) {
            return Err(Error::new(
                ErrorKind::Unsupported,
                format!(
                    "{inner_name}: a ramp longer than {RAMP_STITCHING_DURATION} ns in a \
                     ConditionalOperation; it is played in parts by a loop, which a \
                     conditional does not hold yet"
                ),
            ));
        }
        body.extend(converted);
    }
    for (_, _, _, converted) in stacked.into_iter().flatten() {
        body.extend(converted);
    }
    if body.is_empty() {
        // Another port and clock play it.
        return Ok(None);
    }
    let start = SCHEDULE_START + to_grid_time(timed.time, &format!("the time of {name}"))?;
    let duration = to_grid_time(
        get_duration(&timed.operation),
        &format!("the duration of {name}"),
    )?;
    let mut operations = Vec::with_capacity(body.len() + 2);
    operations.push(Operation {
        time: start,
        kind: OperationKind::ConditionalBegin {
            mask: feedback.get_mask(labels),
            operator: *feedback_trigger_operator,
        },
    });
    operations.extend(body);
    // The last nanoseconds are those the sequencer ends the condition in.
    operations.push(Operation {
        time: start + duration - MIN_TIME_BETWEEN_OPERATIONS,
        kind: OperationKind::ConditionalEnd,
    });
    Ok(Some((start, start + duration, operations)))
}

/// A `LoopOperation` as the sequencer's operations: a loop around what its first pass does on
/// the port and clock, with when the loop starts and when its last pass ends. Nothing if the
/// port and clock do nothing in it: they then wait for as long.
pub(super) fn get_loop(
    timed: &TimedOperation,
    name: &str,
    port: &str,
    clock: &str,
    feedback: &Feedback,
) -> Result<(i64, i64, Vec<Operation>)> {
    let PulseOperation::LoopOperation {
        repetitions,
        pass_duration,
        operations: inner_operations,
    } = &timed.operation
    else {
        return Ok((0, 0, Vec::new()));
    };
    let start = SCHEDULE_START + to_grid_time(timed.time, &format!("the time of {name}"))?;
    let pass = to_grid_time(*pass_duration, &format!("the time a pass of {name} takes"))?;
    let duration = to_grid_time(
        get_duration(&timed.operation),
        &format!("the duration of {name}"),
    )?;
    let end = duration.checked_add(start).ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidInput,
            format!("{name} lasts longer than can be counted in nanoseconds"),
        )
    })?;

    let mut pass_body = get_pass_body(inner_operations, *repetitions, name, port, clock, feedback)?;
    add_latch_resets(&mut pass_body, feedback, port, clock, name, start + pass)?;
    check_pass_body(&pass_body, inner_operations, port, clock, name)?;
    let PassBody {
        mut body,
        steps,
        waits,
        ..
    } = pass_body;
    if body
        .iter()
        .all(|operation| matches!(operation.kind, OperationKind::Idle))
    {
        return Ok((start, end, Vec::new()));
    }
    // A delay that steps comes after what else is at its time.
    body.extend(waits);

    let mut operations = Vec::with_capacity(body.len() + 2);
    operations.push(Operation {
        time: start,
        kind: OperationKind::RepeatBegin {
            repetitions: *repetitions,
            is_swept: false,
            steps,
        },
    });
    operations.extend(sort_operations(body));
    operations.push(Operation {
        time: start + pass,
        kind: OperationKind::RepeatEnd,
    });
    Ok((start, end, operations))
}

/// What one pass of a loop does on a port and clock, and what is checked about it.
#[derive(Default)]
struct PassBody {
    body: Vec<Operation>,
    /// The parameters that step from pass to pass.
    steps: Vec<Step>,
    /// The delays that step.
    waits: Vec<Operation>,
    /// When the pulses that step start and end.
    stepped_spans: Vec<(i64, i64, usize)>,
    /// When each conditional of a pass starts and is over, and what is not in one.
    conditional_spans: Vec<(i64, i64, usize)>,
    other_spans: Vec<(i64, i64, Option<usize>)>,
    blocks: Blocks,
}

/// Converts the operations of a loop: its first pass.
fn get_pass_body(
    inner_operations: &[TimedOperation],
    repetitions: u32,
    name: &str,
    port: &str,
    clock: &str,
    feedback: &Feedback,
) -> Result<PassBody> {
    let mut pass = PassBody::default();
    let is_stacked = add_stacked_pulses(&mut pass, inner_operations, name, port, clock)?;
    for (index, inner) in inner_operations.iter().enumerate() {
        let inner_name = format!("operation {index} of {name}");
        match &inner.operation {
            PulseOperation::LoopOperation { .. } => {
                let (start, end, converted) = get_loop(inner, &inner_name, port, clock, feedback)?;
                if !converted.is_empty() {
                    pass.other_spans.push((start, end, Some(index)));
                    pass.blocks.others.push((start, end, Some(index)));
                    pass.blocks.loops.push((start, end, index));
                    pass.body.extend(converted);
                }
            }
            PulseOperation::ConditionalOperation { .. } => {
                let conditional =
                    get_conditional(inner, index, &inner_name, port, clock, feedback)?;
                if let Some((start, end, converted)) = conditional {
                    pass.conditional_spans.push((start, end, index));
                    pass.blocks.others.push((start, end, Some(index)));
                    pass.body.extend(converted);
                }
            }
            // A pulse that overlaps others was converted with them.
            operation if is_stacked && get_pulse_shape(operation, port, clock)?.is_some() => {}
            PulseOperation::SteppedOperation { step, operation } => {
                let stepped = get_stepped(
                    inner,
                    *step,
                    operation,
                    repetitions,
                    &mut pass.steps,
                    &inner_name,
                    port,
                    clock,
                )?;
                match stepped {
                    Stepped::Wait(wait) => pass.waits.push(wait),
                    Stepped::Operations(start, duration, converted) => {
                        if !converted.is_empty() && duration > 0 {
                            pass.stepped_spans.push((start, start + duration, index));
                        }
                        add_operations(&mut pass, index, start, duration, converted);
                    }
                }
            }
            _ => {
                let (start, duration, converted) =
                    convert_timed(inner, &inner_name, port, clock, ONE)?;
                add_operations(&mut pass, index, start, duration, converted);
            }
        }
    }
    Ok(pass)
}

/// Converts the pulses of a pass that overlap, if any do, and says whether it did.
fn add_stacked_pulses(
    pass: &mut PassBody,
    inner_operations: &[TimedOperation],
    name: &str,
    port: &str,
    clock: &str,
) -> Result<bool> {
    // Each operation that is made of no other, with its index, its name and its gain.
    let mut leaves: Vec<(usize, String, &TimedOperation, Complex64)> = Vec::new();
    for (index, inner) in inner_operations.iter().enumerate() {
        let is_of_others = matches!(
            inner.operation,
            PulseOperation::ConditionalOperation { .. }
                | PulseOperation::LoopOperation { .. }
                | PulseOperation::SteppedOperation { .. }
        );
        if !is_of_others {
            let inner_name = format!("operation {index} of {name}");
            leaves.push((index, inner_name, inner, ONE));
        }
    }
    let Some(stacked) = get_stacked_pulses(&leaves, port, clock)? else {
        return Ok(false);
    };
    for (start, end, index, converted) in stacked {
        pass.other_spans.push((start, end, Some(index)));
        pass.blocks.others.push((start, end, Some(index)));
        pass.body.extend(converted);
    }
    Ok(true)
}

/// Adds what one operation of a pass is on the port and clock.
fn add_operations(
    pass: &mut PassBody,
    index: usize,
    start: i64,
    duration: i64,
    converted: Vec<Operation>,
) {
    if !converted.is_empty() {
        pass.other_spans
            .push((start, start + duration, Some(index)));
    }
    pass.blocks.add(index, start, start + duration, &converted);
    pass.body.extend(converted);
}

/// Puts the resets of the feedback latches in front of a pass, where they fit.
fn add_latch_resets(
    pass: &mut PassBody,
    feedback: &Feedback,
    port: &str,
    clock: &str,
    name: &str,
    end: i64,
) -> Result<()> {
    let resets = place_resets(
        feedback.get_latch_resets(port, clock, name),
        &pass.body,
        &pass.conditional_spans,
        &pass.blocks,
        end,
    )?;
    for reset in &resets {
        let span = (reset.time, reset.time + MIN_TIME_BETWEEN_OPERATIONS, None);
        pass.other_spans.push(span);
        pass.blocks.others.push(span);
    }
    pass.body.splice(0..0, resets);
    Ok(())
}

/// Checks that what cannot be done at the same time as other things is not.
fn check_pass_body(
    pass: &PassBody,
    inner_operations: &[TimedOperation],
    port: &str,
    clock: &str,
    name: &str,
) -> Result<()> {
    let parent = format!(" of {name}");
    check_conditionals_are_alone(
        &pass.conditional_spans,
        &pass.other_spans,
        port,
        clock,
        &parent,
    )?;
    check_stepped_pulses_are_alone(&pass.stepped_spans, inner_operations, port, clock, &parent)?;
    pass.blocks.check_are_alone(port, clock, &parent)
}

/// What an operation of which a parameter steps is in a sequencer's loop.
pub(super) enum Stepped {
    /// A wait that steps, which every port and clock of the loop has.
    Wait(Operation),
    /// When it starts, how long it lasts, and what it is on this port and clock.
    Operations(i64, i64, Vec<Operation>),
}

/// An operation of a loop of which a parameter steps, with its step added to `steps` if it is
/// this port and clock's.
#[allow(clippy::too_many_arguments)]
pub(super) fn get_stepped(
    timed: &TimedOperation,
    step: f64,
    operation: &PulseOperation,
    repetitions: u32,
    steps: &mut Vec<Step>,
    name: &str,
    port: &str,
    clock: &str,
) -> Result<Stepped> {
    let at_pass = |pass: u32| TimedOperation {
        time: timed.time,
        operation: get_operation_of_pass(&timed.operation, pass),
    };
    let invalid = |message: String| Error::new(ErrorKind::InvalidInput, message);
    if let PulseOperation::IdlePulse { duration } = operation {
        let start = SCHEDULE_START + to_grid_time(timed.time, &format!("the time of {name}"))?;
        let duration = to_grid_time(*duration, &format!("the duration of {name}"))?;
        let step = to_grid_time(step.abs(), &format!("the step of {name}"))?
            * if step < 0.0 { -1 } else { 1 };
        steps.push(Step::Wait { step });
        return Ok(Stepped::Wait(Operation {
            time: start,
            kind: OperationKind::SteppedWait {
                slot: steps.len() - 1,
                duration,
            },
        }));
    }
    if step == 0.0 {
        let (start, duration, converted) = convert_timed(&at_pass(0), name, port, clock, ONE)?;
        return Ok(Stepped::Operations(start, duration, converted));
    }
    let last = repetitions.saturating_sub(1);
    let get_amplitude = |pass: u32| match get_operation_of_pass(&timed.operation, pass) {
        PulseOperation::SquarePulse { amplitude, .. } => Some(amplitude.re),
        PulseOperation::DragPulse { amplitude, .. }
        | PulseOperation::GaussPulse { amplitude, .. }
        | PulseOperation::SoftSquarePulse { amplitude, .. }
        | PulseOperation::RampPulse { amplitude, .. } => Some(amplitude),
        _ => None,
    };
    // The waveforms are those of the pass with the largest amplitude.
    let (largest, amplitude) = match (get_amplitude(0), get_amplitude(last)) {
        (Some(first), Some(end)) if end.abs() > first.abs() => (last, Some(end)),
        (first, _) => (0, first),
    };
    let (start, duration, mut converted) =
        convert_timed(&at_pass(largest), name, port, clock, ONE)?;
    if converted.is_empty() {
        return Ok(Stepped::Operations(start, duration, converted));
    }
    let slot = steps.len();
    if let Some(full) = amplitude {
        if has_repeat(&converted) {
            return Err(Error::new(
                ErrorKind::Unsupported,
                format!(
                    "{name}: the amplitude of a ramp longer than {RAMP_STITCHING_DURATION} ns \
                     steps, which is not implemented"
                ),
            ));
        }
        let first = get_amplitude(0).unwrap_or_default();
        if repetitions > MAX_STEPPED_PASSES {
            return Err(invalid(format!(
                "{name}: an amplitude steps over {repetitions} passes; it steps over \
                 {MAX_STEPPED_PASSES} or less"
            )));
        }
        steps.push(Step::Gain { first, step, full });
        for converted in &mut converted {
            match &mut converted.kind {
                OperationKind::Pulse(pulse) => pulse.step = Some(slot),
                OperationKind::Offset { path_i, path_q } if *path_i != 0.0 || *path_q != 0.0 => {
                    converted.kind = OperationKind::SteppedOffset { slot };
                }
                _ => {}
            }
        }
    } else {
        for converted in &mut converted {
            match converted.kind {
                OperationKind::SetFrequency { .. } => {
                    let PulseOperation::SetClockFrequency {
                        frequency: Some(first),
                        ..
                    } = *operation
                    else {
                        continue;
                    };
                    steps.push(Step::Frequency { first, step });
                    converted.kind = OperationKind::SteppedFrequency { slot };
                }
                OperationKind::ShiftPhase { degrees } => {
                    if repetitions > MAX_STEPPED_PASSES {
                        return Err(invalid(format!(
                            "{name}: a phase shift steps over {repetitions} passes; it steps \
                             over {MAX_STEPPED_PASSES} or less"
                        )));
                    }
                    steps.push(Step::Phase {
                        first: degrees,
                        step,
                    });
                    converted.kind = OperationKind::SteppedShiftPhase { slot, degrees: 0.0 };
                }
                _ => {}
            }
        }
    }
    Ok(Stepped::Operations(start, duration, converted))
}

/// Checks that no other pulse of the port and clock plays while one whose amplitude steps
/// does: pulses that overlap are added as samples, which a gain in a register cannot be.
pub(super) fn check_stepped_pulses_are_alone(
    stepped: &[(i64, i64, usize)],
    operations: &[TimedOperation],
    port: &str,
    clock: &str,
    parent: &str,
) -> Result<()> {
    for &(start, end, index) in stepped {
        for (other_index, other) in operations.iter().enumerate() {
            let operation = match &other.operation {
                PulseOperation::SteppedOperation { operation, .. } => operation,
                operation => operation,
            };
            if other_index == index || get_pulse_shape(operation, port, clock)?.is_none() {
                continue;
            }
            let other_start =
                SCHEDULE_START + to_grid_time(other.time, "the time of an operation")?;
            let other_end = other_start
                + to_grid_time(get_duration(operation), "the duration of an operation")?;
            if other_start < end && start < other_end {
                return Err(Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "operation {other_index}{parent} overlaps operation {index}{parent}, a \
                         pulse whose amplitude steps, on port '{port}' and clock '{clock}', \
                         which is not implemented"
                    ),
                ));
            }
        }
    }
    Ok(())
}

/// What a loop of the program repeats at one level of a schedule, and what else its port and
/// clock do there.
#[derive(Default)]
pub(super) struct Blocks {
    /// When each ramp that is played in parts starts and ends, and each `LoopOperation`.
    ramps: Vec<(i64, i64, usize)>,
    pub(super) loops: Vec<(i64, i64, usize)>,
    /// When everything that is not idling starts and ends.
    pub(super) others: Vec<(i64, i64, Option<usize>)>,
}

impl Blocks {
    /// Notes what an operation of the schedule became, unless it only idles.
    pub(super) fn add(&mut self, index: usize, start: i64, end: i64, converted: &[Operation]) {
        let is_idle = converted
            .iter()
            .all(|operation| matches!(operation.kind, OperationKind::Idle));
        if !is_idle {
            self.others.push((start, end, Some(index)));
        }
        if has_repeat(converted) {
            self.ramps.push((start, end, index));
        }
    }

    /// Checks that nothing else happens on the port and clock while a loop of the program
    /// runs: the sequencer would do that in every pass. `parent` is what an operation is of,
    /// if it is in another.
    pub(super) fn check_are_alone(&self, port: &str, clock: &str, parent: &str) -> Result<()> {
        let ramp = format!("a ramp longer than {RAMP_STITCHING_DURATION} ns");
        let kinds = [
            (
                &self.ramps,
                ErrorKind::Unsupported,
                ramp.as_str(),
                "such a ramp is played in parts by a loop, and nothing else is done during it",
            ),
            (
                &self.loops,
                ErrorKind::InvalidInput,
                "a LoopOperation",
                "what a port and clock do during a loop that the instrument runs is in the \
                 loop. A loop that is written out pass after pass, as one of a schedule \
                 without the strategy 'realtime' is, has no such limit",
            ),
        ];
        for (spans, kind, what, reason) in kinds {
            for &(start, end, index) in spans {
                for &(other_start, other_end, other) in &self.others {
                    if other == Some(index) {
                        continue;
                    }
                    // What is set at the instant the loop starts, and is before it in the
                    // schedule, is set before the loop.
                    let is_listed_first = other.is_none_or(|other| other < index);
                    let is_instant = other_start == other_end;
                    let is_apart = if is_instant {
                        other_start < start
                            || (other_start == start && is_listed_first)
                            || other_start >= end
                    } else {
                        other_end <= start || other_start >= end
                    };
                    if is_apart {
                        continue;
                    }
                    let who = other.map_or_else(
                        || "the count of triggers is set back for an acquisition".to_owned(),
                        |other| format!("operation {other}{parent} is"),
                    );
                    return Err(Error::new(
                        kind,
                        format!(
                            "{who} on port '{port}' and clock '{clock}' from {} ns to {} ns, \
                             while operation {index}{parent}, {what}, has them from {} ns to {} \
                             ns; {reason}",
                            other_start - SCHEDULE_START,
                            other_end - SCHEDULE_START,
                            start - SCHEDULE_START,
                            end - SCHEDULE_START
                        ),
                    ));
                }
            }
        }
        Ok(())
    }
}

pub(super) fn has_repeat(operations: &[Operation]) -> bool {
    operations
        .iter()
        .any(|operation| matches!(operation.kind, OperationKind::RepeatBegin { .. }))
}

/// Checks that nothing else happens on the port and clock while a conditional is played: the
/// sequencer would play that on the condition too. `parent` is what an operation is of, if it
/// is in another.
pub(super) fn check_conditionals_are_alone(
    conditionals: &[(i64, i64, usize)],
    others: &[(i64, i64, Option<usize>)],
    port: &str,
    clock: &str,
    parent: &str,
) -> Result<()> {
    for &(start, end, index) in conditionals {
        for &(other_start, other_end, other) in others {
            // What is set at the instant a conditional starts, and is before it in the
            // schedule, is set before it.
            let is_listed_first = other.is_none_or(|other| other < index);
            let is_instant_at_start = other_start == start && other_end == start;
            let is_before = other_end <= start && (!is_instant_at_start || is_listed_first);
            let is_apart = is_before || other_start >= end;
            if is_apart {
                continue;
            }
            let what = other.map_or_else(
                || "the count of triggers is set back for an acquisition".to_owned(),
                |other| format!("operation {other}{parent} is"),
            );
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "{what} on port '{port}' and clock '{clock}' from {} ns to {} ns, while \
                     operation {index}{parent}, a ConditionalOperation, has them from {} ns to \
                     {} ns; \
                     what a port and clock do during a conditional is in it",
                    other_start - SCHEDULE_START,
                    other_end - SCHEDULE_START,
                    start - SCHEDULE_START,
                    end - SCHEDULE_START
                ),
            ));
        }
    }
    Ok(())
}

/// The `latch_rst` of each count that is set back, at the first time from when it can be that
/// the sequencer is free: not in a conditional, a loop or a ramp that is played in parts, and
/// 4 ns or more from what else it does before `end`. One that nothing is in the way of stays
/// right after its acquisition starts.
pub(super) fn place_resets(
    resets: Vec<LatchReset>,
    operations: &[Operation],
    conditionals: &[(i64, i64, usize)],
    blocks: &Blocks,
    end: i64,
) -> Result<Vec<Operation>> {
    let mut placed: Vec<i64> = resets
        .iter()
        .filter(|reset| reset.earliest <= reset.time)
        .map(|reset| SCHEDULE_START + reset.time)
        .collect();
    let spans: Vec<(i64, i64)> = conditionals
        .iter()
        .chain(&blocks.loops)
        .chain(&blocks.ramps)
        .map(|&(start, end, _)| (start, end))
        .collect();
    let points: Vec<i64> = operations
        .iter()
        .filter(|operation| {
            !matches!(
                operation.kind,
                OperationKind::Idle | OperationKind::LoopBegin { .. }
            )
        })
        .map(|operation| operation.time)
        .collect();
    let apart = MIN_TIME_BETWEEN_OPERATIONS;
    for reset in resets.iter().filter(|reset| reset.earliest > reset.time) {
        let earliest = SCHEDULE_START + reset.earliest;
        let latest = (SCHEDULE_START + reset.latest).min(end - apart);
        let mut time = earliest;
        // A count that is set back at the same time is set back by one instruction.
        while time <= latest && !placed.contains(&time) {
            let span = spans
                .iter()
                .find(|(start, stop)| time + apart > *start && time < *stop);
            let near = points
                .iter()
                .chain(&placed)
                .find(|&&point| point != time && (point - time).abs() < apart);
            match (span, near) {
                (Some((_, stop)), _) => time = *stop,
                (None, Some(point)) => time = point + apart,
                (None, None) => break,
            }
        }
        if time > latest {
            return Err(reset.get_error(time - latest));
        }
        placed.push(time);
    }
    placed.sort_unstable();
    placed.dedup();
    let operations = placed.into_iter().map(|time| Operation {
        time,
        kind: OperationKind::LatchReset,
    });
    Ok(operations.collect())
}
