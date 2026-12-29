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

//! Conditionals, loops and stepped pulses, and the checks that nothing else is played while
//! one of them is.

use qrace_control_error::{Error, ErrorKind, Result};
use qrace_control_schedule::{
    Complex64, PulseOperation, TimedOperation, get_duration, get_operation_of_pass,
};

use super::super::feedback::{Feedback, LatchReset};
use super::super::program::MIN_TIME_BETWEEN_OPERATIONS;
use super::super::stepped::{MAX_STEPPED_PASSES, Step};
use super::super::time::to_grid_time;
use super::pulses::{RAMP_STITCHING_DURATION, convert_timed, get_pulse_shape, get_stacked_pulses};
use super::{Operation, OperationKind, SCHEDULE_START, UNIT_FACTOR, sort_operations};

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
    let body = get_conditional_body(inner_operations, index, name, port, clock)?;
    if body.is_empty() {
        // Another port and clock play it.
        return Ok(None);
    }
    let start = SCHEDULE_START + to_grid_time(timed.time, &format!("the time of {name}"))?;
    let duration = to_grid_time(
        get_duration(&timed.operation),
        &format!("the duration of {name}"),
    )?;
    let labels = std::iter::once(feedback_trigger_label).chain(other_feedback_trigger_labels);
    let begin = OperationKind::ConditionalBegin {
        mask: feedback.get_mask(labels),
        operator: *feedback_trigger_operator,
    };
    let operations = enclose_in_conditional(begin, body, start, duration);
    Ok(Some((start, start + duration, operations)))
}

/// What the port and clock play of the operations of a conditional.
fn get_conditional_body(
    inner_operations: &[TimedOperation],
    index: usize,
    name: &str,
    port: &str,
    clock: &str,
) -> Result<Vec<Operation>> {
    let mut inside: Vec<(usize, String, &TimedOperation, Complex64)> = Vec::new();
    for (inner_index, inner) in inner_operations.iter().enumerate() {
        let inner_name = format!("operation {inner_index} of {name}");
        inside.push((index, inner_name, inner, UNIT_FACTOR));
    }
    // The pulses of a conditional that overlap are added to one another.
    let stacked = get_stacked_pulses(&inside, port, clock)?;
    let mut body = Vec::new();
    for (_, inner_name, inner, _) in &inside {
        if stacked.is_some() && get_pulse_shape(&inner.operation, port, clock)?.is_some() {
            continue;
        }
        let (_, _, converted) = convert_timed(inner, inner_name, port, clock, UNIT_FACTOR)?;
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
    Ok(body)
}

/// The body of a conditional, between what starts and what ends it.
fn enclose_in_conditional(
    begin: OperationKind,
    body: Vec<Operation>,
    start: i64,
    duration: i64,
) -> Vec<Operation> {
    let mut operations = Vec::with_capacity(body.len() + 2);
    operations.push(Operation {
        time: start,
        kind: begin,
    });
    operations.extend(body);
    // The last nanoseconds are those the sequencer ends the condition in.
    operations.push(Operation {
        time: start + duration - MIN_TIME_BETWEEN_OPERATIONS,
        kind: OperationKind::ConditionalEnd,
    });
    operations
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
    let (start, pass, end) = get_loop_times(timed, *pass_duration, name)?;

    let mut pass_body = get_pass_body(inner_operations, *repetitions, name, port, clock, feedback)?;
    add_pass_latch_resets(&mut pass_body, feedback, port, clock, name, start + pass)?;
    check_pass_body(&pass_body, inner_operations, port, clock, name)?;
    let mut body = pass_body.level.operations;
    let is_idle = body
        .iter()
        .all(|operation| matches!(operation.kind, OperationKind::Idle));
    if is_idle {
        return Ok((start, end, Vec::new()));
    }
    // A delay that steps comes after what else is at its time.
    body.extend(pass_body.waits);

    let begin = OperationKind::RepeatBegin {
        repetitions: *repetitions,
        is_swept: false,
        steps: pass_body.steps,
    };
    let operations = enclose_in_repeat(begin, body, start, pass);
    Ok((start, end, operations))
}

/// When a loop starts, how long a pass of it lasts, and when its last pass ends.
fn get_loop_times(
    timed: &TimedOperation,
    pass_duration: f64,
    name: &str,
) -> Result<(i64, i64, i64)> {
    let start = SCHEDULE_START + to_grid_time(timed.time, &format!("the time of {name}"))?;
    let pass = to_grid_time(pass_duration, &format!("the time a pass of {name} takes"))?;
    let duration = to_grid_time(
        get_duration(&timed.operation),
        &format!("the duration of {name}"),
    )?;
    let Some(end) = duration.checked_add(start) else {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("{name} lasts longer than can be counted in nanoseconds"),
        ));
    };
    Ok((start, pass, end))
}

/// The body of a loop, sorted, between what starts and what ends it.
fn enclose_in_repeat(
    begin: OperationKind,
    body: Vec<Operation>,
    start: i64,
    pass: i64,
) -> Vec<Operation> {
    let mut operations = Vec::with_capacity(body.len() + 2);
    operations.push(Operation {
        time: start,
        kind: begin,
    });
    operations.extend(sort_operations(body));
    operations.push(Operation {
        time: start + pass,
        kind: OperationKind::RepeatEnd,
    });
    operations
}

/// What a port and clock do at one level of a schedule, the whole of it or a pass of a loop,
/// and when. A span is a start, an end and the position of the operation it is of.
#[derive(Default)]
pub(super) struct ScheduleLevel {
    pub(super) operations: Vec<Operation>,
    /// When each conditional starts and is over.
    pub(super) conditional_spans: Vec<(i64, i64, usize)>,
    /// When what is not in a conditional starts and ends; a reset of a latch has no position.
    pub(super) other_spans: Vec<(i64, i64, Option<usize>)>,
    pub(super) blocks: Blocks,
}

impl ScheduleLevel {
    /// Adds pulses that overlap, which were added to one another.
    pub(super) fn add_stacked(&mut self, stacked: Vec<(i64, i64, usize, Vec<Operation>)>) {
        for (start, end, index, converted) in stacked {
            self.other_spans.push((start, end, Some(index)));
            self.blocks.others.push((start, end, Some(index)));
            self.operations.extend(converted);
        }
    }

    /// Adds a loop of the schedule, unless the port and clock do nothing in it.
    pub(super) fn add_loop(
        &mut self,
        index: usize,
        start: i64,
        end: i64,
        converted: Vec<Operation>,
    ) {
        if converted.is_empty() {
            return;
        }
        self.other_spans.push((start, end, Some(index)));
        self.blocks.others.push((start, end, Some(index)));
        self.blocks.loops.push((start, end, index));
        self.operations.extend(converted);
    }

    /// Adds a conditional. The caller adds it to `blocks`, which is when it does so that
    /// decides which of two faults is reported.
    pub(super) fn add_conditional(
        &mut self,
        index: usize,
        start: i64,
        end: i64,
        converted: Vec<Operation>,
    ) {
        self.conditional_spans.push((start, end, index));
        self.operations.extend(converted);
    }

    /// Adds every conditional to what a loop or a ramp is checked against.
    pub(super) fn add_conditionals_to_blocks(&mut self) {
        for &(start, end, index) in &self.conditional_spans {
            self.blocks.others.push((start, end, Some(index)));
        }
    }

    /// Adds what one operation of the schedule is on the port and clock.
    pub(super) fn add_operations(
        &mut self,
        index: usize,
        start: i64,
        duration: i64,
        converted: Vec<Operation>,
    ) {
        if !converted.is_empty() {
            self.other_spans
                .push((start, start + duration, Some(index)));
        }
        self.blocks.add(index, start, start + duration, &converted);
        self.operations.extend(converted);
    }

    /// Puts the resets of the latches, placed by [`place_resets`], at a position.
    pub(super) fn insert_latch_resets(&mut self, position: usize, resets: Vec<Operation>) {
        for reset in &resets {
            let span = (reset.time, reset.time + MIN_TIME_BETWEEN_OPERATIONS, None);
            self.other_spans.push(span);
            self.blocks.others.push(span);
        }
        self.operations.splice(position..position, resets);
    }

    /// Checks that nothing else happens on the port and clock while a conditional is played:
    /// the sequencer would play that on the condition too. `parent` is what an operation is
    /// of, if it is in another.
    pub(super) fn check_conditionals_are_alone(
        &self,
        port: &str,
        clock: &str,
        parent: &str,
    ) -> Result<()> {
        for &(start, end, index) in &self.conditional_spans {
            for &(other_start, other_end, other) in &self.other_spans {
                // What is set at the instant a conditional starts, and is before it in the
                // schedule, is set before it.
                let is_listed_first = other.is_none_or(|other| other < index);
                let is_instant_at_start = other_start == start && other_end == start;
                let is_before = other_end <= start && (!is_instant_at_start || is_listed_first);
                let is_apart = is_before || other_start >= end;
                if is_apart {
                    continue;
                }
                let what = describe_other(other, parent);
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "{what} on port '{port}' and clock '{clock}' from {} ns to {} ns, while \
                         operation {index}{parent}, a ConditionalOperation, has them from {} ns \
                         to {} ns; \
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
}

/// What one pass of a loop does on a port and clock, and what of it steps.
#[derive(Default)]
struct PassBody {
    level: ScheduleLevel,
    /// The parameters that step from pass to pass.
    steps: Vec<Step>,
    /// The delays that step.
    waits: Vec<Operation>,
    /// When the pulses that step start and end.
    stepped_spans: Vec<(i64, i64, usize)>,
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
    let is_stacked = add_stacked_pulses(&mut pass.level, inner_operations, name, port, clock)?;
    for (index, inner) in inner_operations.iter().enumerate() {
        let inner_name = format!("operation {index} of {name}");
        match &inner.operation {
            PulseOperation::LoopOperation { .. } => {
                let (start, end, converted) = get_loop(inner, &inner_name, port, clock, feedback)?;
                pass.level.add_loop(index, start, end, converted);
            }
            PulseOperation::ConditionalOperation { .. } => {
                let conditional =
                    get_conditional(inner, index, &inner_name, port, clock, feedback)?;
                if let Some((start, end, converted)) = conditional {
                    pass.level.add_conditional(index, start, end, converted);
                    pass.level.blocks.others.push((start, end, Some(index)));
                }
            }
            // A pulse that overlaps others was converted with them.
            operation if is_stacked && get_pulse_shape(operation, port, clock)?.is_some() => {}
            PulseOperation::SteppedOperation { step, operation } => {
                let source = SteppedSource {
                    timed: inner,
                    step: *step,
                    operation,
                    repetitions,
                    name: &inner_name,
                    port,
                    clock,
                };
                let stepped = get_stepped(&source, &mut pass.steps)?;
                add_stepped(&mut pass, index, stepped);
            }
            _ => {
                let (start, duration, converted) =
                    convert_timed(inner, &inner_name, port, clock, UNIT_FACTOR)?;
                pass.level.add_operations(index, start, duration, converted);
            }
        }
    }
    Ok(pass)
}

/// Converts the pulses of a pass that overlap, if any do, and says whether it did.
fn add_stacked_pulses(
    level: &mut ScheduleLevel,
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
            leaves.push((index, inner_name, inner, UNIT_FACTOR));
        }
    }
    let Some(stacked) = get_stacked_pulses(&leaves, port, clock)? else {
        return Ok(false);
    };
    level.add_stacked(stacked);
    Ok(true)
}

/// Adds what an operation of which a parameter steps is in a pass.
fn add_stepped(pass: &mut PassBody, index: usize, stepped: Stepped) {
    match stepped {
        Stepped::Wait(wait) => pass.waits.push(wait),
        Stepped::Operations(start, duration, converted) => {
            if !converted.is_empty() && duration > 0 {
                pass.stepped_spans.push((start, start + duration, index));
            }
            pass.level.add_operations(index, start, duration, converted);
        }
    }
}

/// Puts the resets of the feedback latches in front of a pass, where they fit.
fn add_pass_latch_resets(
    pass: &mut PassBody,
    feedback: &Feedback,
    port: &str,
    clock: &str,
    name: &str,
    end: i64,
) -> Result<()> {
    let resets = place_resets(
        feedback.get_latch_resets(port, clock, name),
        &pass.level,
        end,
    )?;
    pass.level.insert_latch_resets(0, resets);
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
    pass.level
        .check_conditionals_are_alone(port, clock, &parent)?;
    check_stepped_pulses_are_alone(&pass.stepped_spans, inner_operations, port, clock, &parent)?;
    pass.level.blocks.check_are_alone(port, clock, &parent)
}

/// What an operation of which a parameter steps is in a sequencer's loop.
enum Stepped {
    /// A wait that steps, which every port and clock of the loop has.
    Wait(Operation),
    /// When it starts, how long it lasts, and what it is on this port and clock.
    Operations(i64, i64, Vec<Operation>),
}

/// A `SteppedOperation` of a loop, and whose it is.
// `'a`: what it holds is borrowed from the schedule and the caller rather than copied.
struct SteppedSource<'a> {
    /// The `SteppedOperation` itself, with its time.
    timed: &'a TimedOperation,
    /// What its parameter grows by from pass to pass.
    step: f64,
    /// The operation whose parameter steps.
    operation: &'a PulseOperation,
    /// The passes of its loop.
    repetitions: u32,
    name: &'a str,
    port: &'a str,
    clock: &'a str,
}

/// An operation of a loop of which a parameter steps, with its step added to `steps` if it is
/// this port and clock's.
fn get_stepped(source: &SteppedSource, steps: &mut Vec<Step>) -> Result<Stepped> {
    let &SteppedSource {
        timed,
        step,
        operation,
        repetitions,
        name,
        port,
        clock,
    } = source;
    if let PulseOperation::IdlePulse { duration } = operation {
        let wait = get_stepped_wait(source, *duration, steps)?;
        return Ok(Stepped::Wait(wait));
    }
    // The operation as it is in a pass, counted from 0.
    let at_pass = |pass: u32| TimedOperation {
        time: timed.time,
        operation: get_operation_of_pass(&timed.operation, pass),
    };
    if step == 0.0 {
        let (start, duration, converted) =
            convert_timed(&at_pass(0), name, port, clock, UNIT_FACTOR)?;
        return Ok(Stepped::Operations(start, duration, converted));
    }
    let last = repetitions.saturating_sub(1);
    let first_amplitude = get_amplitude(&at_pass(0).operation);
    let last_amplitude = get_amplitude(&at_pass(last).operation);
    // The waveforms are those of the pass with the largest amplitude.
    let (largest, amplitude) = match (first_amplitude, last_amplitude) {
        (Some(first), Some(end)) if end.abs() > first.abs() => (last, Some(end)),
        (first, _) => (0, first),
    };
    let (start, duration, mut converted) =
        convert_timed(&at_pass(largest), name, port, clock, UNIT_FACTOR)?;
    if converted.is_empty() {
        return Ok(Stepped::Operations(start, duration, converted));
    }
    if let Some(full) = amplitude {
        let first = first_amplitude.unwrap_or_default();
        step_amplitude(&mut converted, source, first, full, steps)?;
    } else {
        step_clock(&mut converted, source, steps)?;
    }
    Ok(Stepped::Operations(start, duration, converted))
}

/// A delay of `duration` seconds that grows from pass to pass, with its step added to
/// `steps`.
fn get_stepped_wait(
    source: &SteppedSource,
    duration: f64,
    steps: &mut Vec<Step>,
) -> Result<Operation> {
    let &SteppedSource {
        timed, step, name, ..
    } = source;
    let start = SCHEDULE_START + to_grid_time(timed.time, &format!("the time of {name}"))?;
    let duration = to_grid_time(duration, &format!("the duration of {name}"))?;
    let sign = if step < 0.0 { -1 } else { 1 };
    let step = to_grid_time(step.abs(), &format!("the step of {name}"))? * sign;
    steps.push(Step::Wait { step });
    Ok(Operation {
        time: start,
        kind: OperationKind::SteppedWait {
            slot: steps.len() - 1,
            duration,
        },
    })
}

/// The amplitude of a pulse whose amplitude can step.
fn get_amplitude(operation: &PulseOperation) -> Option<f64> {
    match operation {
        PulseOperation::SquarePulse { amplitude, .. } => Some(amplitude.re),
        PulseOperation::DragPulse { amplitude, .. }
        | PulseOperation::GaussPulse { amplitude, .. }
        | PulseOperation::SoftSquarePulse { amplitude, .. }
        | PulseOperation::RampPulse { amplitude, .. } => Some(*amplitude),
        _ => None,
    }
}

/// Has the pulses and offsets of an operation play with the gain of a step of its amplitude,
/// which goes from `first` to what `full`, the largest, is played with.
fn step_amplitude(
    converted: &mut [Operation],
    source: &SteppedSource,
    first: f64,
    full: f64,
    steps: &mut Vec<Step>,
) -> Result<()> {
    let &SteppedSource {
        step,
        repetitions,
        name,
        ..
    } = source;
    if has_repeat(converted) {
        return Err(Error::new(
            ErrorKind::Unsupported,
            format!(
                "{name}: the amplitude of a ramp longer than {RAMP_STITCHING_DURATION} ns \
                 steps, which is not implemented"
            ),
        ));
    }
    check_stepped_passes(repetitions, "an amplitude", name)?;
    let slot = steps.len();
    steps.push(Step::Gain { first, step, full });
    for converted in converted {
        match &mut converted.kind {
            OperationKind::Pulse(pulse) => pulse.step = Some(slot),
            OperationKind::Offset { path_i, path_q } if *path_i != 0.0 || *path_q != 0.0 => {
                converted.kind = OperationKind::SteppedOffset { slot };
            }
            _ => {}
        }
    }
    Ok(())
}

/// Has the frequency or the phase shift of an operation step.
fn step_clock(
    converted: &mut [Operation],
    source: &SteppedSource,
    steps: &mut Vec<Step>,
) -> Result<()> {
    let &SteppedSource {
        step,
        operation,
        repetitions,
        name,
        ..
    } = source;
    let slot = steps.len();
    for converted in converted {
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
                check_stepped_passes(repetitions, "a phase shift", name)?;
                steps.push(Step::Phase {
                    first: degrees,
                    step,
                });
                converted.kind = OperationKind::SteppedShiftPhase { slot, degrees: 0.0 };
            }
            _ => {}
        }
    }
    Ok(())
}

/// Checks that what steps does not step over more passes than it can.
fn check_stepped_passes(repetitions: u32, what: &str, name: &str) -> Result<()> {
    if repetitions > MAX_STEPPED_PASSES {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "{name}: {what} steps over {repetitions} passes; it steps over \
                 {MAX_STEPPED_PASSES} or less"
            ),
        ));
    }
    Ok(())
}

/// Checks that no other pulse of the port and clock plays while one whose amplitude steps
/// does: pulses that overlap are added as samples, which a gain in a register cannot be.
fn check_stepped_pulses_are_alone(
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
                let Some((other_start, other_end, other)) = self.find_during(start, end, index)
                else {
                    continue;
                };
                let who = describe_other(other, parent);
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
        Ok(())
    }

    /// The first of what else the port and clock do while operation `index` has them, from
    /// `start` to `end`.
    fn find_during(&self, start: i64, end: i64, index: usize) -> Option<(i64, i64, Option<usize>)> {
        for &(other_start, other_end, other) in &self.others {
            if other == Some(index) {
                continue;
            }
            // What is set at the instant the loop starts, and is before it in the schedule,
            // is set before the loop.
            let is_listed_first = other.is_none_or(|other| other < index);
            let is_instant = other_start == other_end;
            let is_apart = if is_instant {
                other_start < start
                    || (other_start == start && is_listed_first)
                    || other_start >= end
            } else {
                other_end <= start || other_start >= end
            };
            if !is_apart {
                return Some((other_start, other_end, other));
            }
        }
        None
    }
}

/// How an error names what else a port and clock do: an operation, or, without a position, a
/// reset of a latch.
fn describe_other(other: Option<usize>, parent: &str) -> String {
    match other {
        Some(other) => format!("operation {other}{parent} is"),
        None => "the count of triggers is set back for an acquisition".to_owned(),
    }
}

/// Whether the operations have a loop, which a long ramp is played by.
pub(super) fn has_repeat(operations: &[Operation]) -> bool {
    operations
        .iter()
        .any(|operation| matches!(operation.kind, OperationKind::RepeatBegin { .. }))
}

/// The `latch_rst` of each count that is set back, at the first time from when it can be that
/// the sequencer is free: not in a conditional, a loop or a ramp that is played in parts, and
/// 4 ns or more from what else it does before `end`. One that nothing is in the way of stays
/// right after its acquisition starts.
pub(super) fn place_resets(
    resets: Vec<LatchReset>,
    level: &ScheduleLevel,
    end: i64,
) -> Result<Vec<Operation>> {
    let mut placed = Vec::new();
    for reset in &resets {
        if reset.earliest <= reset.time {
            placed.push(SCHEDULE_START + reset.time);
        }
    }
    let spans = get_busy_spans(level);
    let points = get_busy_points(&level.operations);
    for reset in resets.iter().filter(|reset| reset.earliest > reset.time) {
        let time = find_free_time(reset, end, &spans, &points, &placed)?;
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

/// When the sequencer is in what nothing else can be done during.
fn get_busy_spans(level: &ScheduleLevel) -> Vec<(i64, i64)> {
    let blocks = &level.blocks;
    level
        .conditional_spans
        .iter()
        .chain(&blocks.loops)
        .chain(&blocks.ramps)
        .map(|&(start, end, _)| (start, end))
        .collect()
}

/// When the sequencer is given something to do.
fn get_busy_points(operations: &[Operation]) -> Vec<i64> {
    let mut points = Vec::new();
    for operation in operations {
        let is_nothing = matches!(
            operation.kind,
            OperationKind::Idle | OperationKind::LoopBegin { .. }
        );
        if !is_nothing {
            points.push(operation.time);
        }
    }
    points
}

/// The first time a latch can be reset that is outside the busy spans, and 4 ns or more from
/// the busy points and the resets placed before it.
fn find_free_time(
    reset: &LatchReset,
    end: i64,
    spans: &[(i64, i64)],
    points: &[i64],
    placed: &[i64],
) -> Result<i64> {
    let apart = MIN_TIME_BETWEEN_OPERATIONS;
    let latest = (SCHEDULE_START + reset.latest).min(end - apart);
    let mut time = SCHEDULE_START + reset.earliest;
    // A count that is set back at the same time is set back by one instruction.
    while time <= latest && !placed.contains(&time) {
        let span = spans
            .iter()
            .find(|(start, stop)| time + apart > *start && time < *stop);
        if let Some(&(_, stop)) = span {
            time = stop;
            continue;
        }
        let near = points
            .iter()
            .chain(placed)
            .find(|&&point| point != time && (point - time).abs() < apart);
        let Some(&point) = near else {
            break;
        };
        time = point + apart;
    }
    if time > latest {
        return Err(reset.get_error(time - latest));
    }
    Ok(time)
}
