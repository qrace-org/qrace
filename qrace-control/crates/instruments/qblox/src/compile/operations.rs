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

//! The operations of one sequencer, in the order and at the times it runs them.
//!
//! The passes are qblox-scheduler's, in its order, so that the programs come out the same:
//! the schedule is repeated in a loop that resets the clock's phase and idles 4 ns, long
//! square pulses become offsets, pulses with a phase are wrapped in phase shifts, and every
//! parameter that needs it gets an instruction that makes it take effect.

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_schedule::{
    BASEBAND_CLOCK, Complex64, DIGITAL_CLOCK, PulseOperation, TimeRef, TimeSource, TimedOperation,
    TimedSchedule, TriggerOperator, get_duration, get_operation_of_pass,
};

use super::crosstalk::Crosstalk;
use super::feedback::{Feedback, LatchReset};
use super::instructions::{AcquisitionProtocol, CountThreshold};
use super::program::MIN_TIME_BETWEEN_OPERATIONS;
use super::stack::{SourcePulse, stack_pulses};
use super::stepped::{MAX_STEPPED_PASSES, Step};
use super::time::to_grid_time;
use super::waveforms::Shape;

/// Nanoseconds the loop idles before the schedule starts.
const SCHEDULE_START: i64 = 4;
const ONE: Complex64 = Complex64::new(1.0, 0.0);
/// A square pulse this long, in nanoseconds, or longer is played as an offset.
const PULSE_STITCHING_DURATION: i64 = 100;
/// A ramp longer than this, in nanoseconds, is played in parts this long.
const RAMP_STITCHING_DURATION: i64 = 2000;
/// What an amplitude of 1 is in a register.
const REGISTER_AMPLITUDE: f64 = 2_147_483_648.0;
const MIN_TIME_BETWEEN_NCO_OPERATIONS: i64 = 4;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Operation {
    /// Nanoseconds since the start of the repetition.
    pub(crate) time: i64,
    pub(crate) kind: OperationKind,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum OperationKind {
    LoopBegin {
        repetitions: u32,
    },
    LoopEnd,
    ResetPhase,
    ShiftPhase {
        degrees: f64,
    },
    SetFrequency {
        frequency: Option<f64>,
    },
    Offset {
        path_i: f64,
        path_q: f64,
    },
    /// Sets the marker of the sequencer's digital output high, or back to low. A QTM does so
    /// `fine_delay` seconds later, which is less than a step of the nanosecond grid.
    Markers {
        is_on: bool,
        fine_delay: f64,
    },
    /// Marks the instant that the time tags of a QTM are counted from.
    Timestamp,
    UpdateParameters,
    Pulse(Pulse),
    Acquisition(Acquisition),
    /// Plays nothing, but the program waits until it starts.
    Idle,
    /// What follows, up to the end, is played only if the operator holds of the addresses of
    /// the mask, each of which is 1 if a trigger was counted at it.
    ConditionalBegin {
        mask: u32,
        operator: TriggerOperator,
    },
    ConditionalEnd,
    /// Sets the count of triggers at every address back to none.
    LatchReset,
    /// Gives a variable a register of its own, and the value it starts with. A variable is
    /// named by when the ramp that has it starts.
    Assign {
        variable: i64,
        value: u32,
    },
    /// Adds to a variable; a register wraps around, so this also takes away.
    AddToVariable {
        variable: i64,
        amount: u32,
    },
    /// Holds the amplitude a variable has as the offset of path I.
    VariableOffset {
        variable: i64,
    },
    /// Sets the offset back to none where what plays next makes that take effect.
    ClearOffset,
    /// What follows, up to the end, is done this many times, one after the other.
    RepeatBegin {
        repetitions: u32,
        /// Whether the loop has a variable that counts its passes, as qblox-scheduler gives
        /// the loop of a ramp.
        is_swept: bool,
        /// The parameters that step from one pass to the next. What steps names one of the
        /// loop it is directly in by its position here.
        steps: Vec<Step>,
    },
    RepeatEnd,
    /// Sets the offsets to what the gain of a step is in the pass.
    SteppedOffset {
        slot: usize,
    },
    /// Shifts the phase by what a step is in the pass, and `degrees` more.
    SteppedShiftPhase {
        slot: usize,
        degrees: f64,
    },
    SteppedFrequency {
        slot: usize,
    },
    /// Waits as long as a delay of `duration` nanoseconds in the first pass, and as much more
    /// in each pass after as its step grows by.
    SteppedWait {
        slot: usize,
        duration: i64,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Pulse {
    /// The schedule's name for the operation, as the program's comments give it.
    pub(crate) name: &'static str,
    /// Nanoseconds.
    pub(crate) duration: i64,
    pub(crate) duration_seconds: f64,
    pub(crate) shape: Shape,
    /// Degrees the clock is shifted by while the pulse plays.
    pub(crate) phase: f64,
    /// The step whose gain it is played with, if its amplitude steps.
    pub(crate) step: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Acquisition {
    pub(crate) label: String,
    pub(crate) protocol: AcquisitionProtocol,
    /// Nanoseconds.
    pub(crate) duration: i64,
    pub(crate) duration_seconds: f64,
    pub(crate) weights: Option<(Vec<f64>, Vec<f64>)>,
    /// Degrees, and the threshold of the averaged value, of a thresholded acquisition.
    pub(crate) rotation: f64,
    pub(crate) threshold: f64,
    /// Whether every repetition is kept, rather than averaged with the others.
    pub(crate) is_appended: bool,
    /// Whether a count of triggers is kept as a distribution.
    pub(crate) is_distribution: bool,
    /// What count a thresholded count of triggers is 1 for.
    pub(crate) count_threshold: Option<CountThreshold>,
    /// What only a QTM does: none of it for an acquisition that any module makes.
    pub(crate) timing: Timing,
}

/// The finer timing of an acquisition of a QTM, and what its time tags are.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Timing {
    /// Seconds after its start on the nanosecond grid that the window opens, and after its
    /// end that it closes.
    pub(crate) fine_start_delay: f64,
    pub(crate) fine_end_delay: f64,
    /// Which trigger of the window is its time tag, and what its time is counted from.
    pub(crate) time_source: Option<TimeSource>,
    pub(crate) time_ref: Option<TimeRef>,
    pub(crate) time_ref_port: Option<String>,
}

impl Acquisition {
    /// Whether it counts triggers, which a sequencer does on one real input.
    pub(crate) fn is_count(&self) -> bool {
        matches!(
            self.protocol,
            AcquisitionProtocol::TriggerCount | AcquisitionProtocol::ThresholdedTriggerCount
        )
    }

    /// Whether it records times of triggers, which only a QTM does.
    pub(crate) fn is_timetag(&self) -> bool {
        matches!(
            self.protocol,
            AcquisitionProtocol::Timetag | AcquisitionProtocol::TimetagTrace
        )
    }

    /// Whether it has a bin for each time it is done: all but a trace and a distribution.
    pub(crate) fn is_binned(&self) -> bool {
        self.protocol != AcquisitionProtocol::Trace && !self.is_distribution
    }
}

/// Nanoseconds one repetition of the schedule lasts, the idling before it included.
pub(crate) fn get_repetition_duration(schedule: &TimedSchedule) -> Result<i64> {
    let mut end = 0;
    for (index, operation) in schedule.operations.iter().enumerate() {
        let start = to_grid_time(operation.time, &format!("the time of operation {index}"))?;
        let duration = to_grid_time(
            get_duration(&operation.operation),
            &format!("the duration of operation {index}"),
        )?;
        end = end.max(start + duration);
    }
    Ok(SCHEDULE_START + end)
}

/// The operations of the sequencer that drives `port` and `clock`, ready to be written as a
/// program.
pub(crate) fn get_operations(
    schedule: &TimedSchedule,
    port: &str,
    clock: &str,
    feedback: &Feedback,
    crosstalk: &Crosstalk,
) -> Result<Vec<Operation>> {
    let mut operations = vec![Operation {
        time: 0,
        kind: OperationKind::LoopBegin {
            repetitions: schedule.repetitions,
        },
    }];
    if clock == BASEBAND_CLOCK {
        operations.push(Operation {
            time: 0,
            kind: OperationKind::Idle,
        });
    } else if clock != DIGITAL_CLOCK {
        operations.push(Operation {
            time: 0,
            kind: OperationKind::ResetPhase,
        });
    }
    // When each conditional starts and is over, and when what is not in one starts and ends.
    let mut conditional_spans = Vec::new();
    let mut blocks = Blocks::default();
    let mut other_spans = Vec::new();
    // Where the counts of triggers are set back, which is before what else is at that time.
    let resets_at = operations.len();
    // What this port and clock play, with what compensates the crosstalk of others.
    let listed = crosstalk.get_operations(&schedule.operations, port, clock);
    // Pulses that overlap are added to one another; those of a conditional among themselves.
    let outside: Vec<(usize, String, &TimedOperation, Complex64)> = listed
        .iter()
        .filter(|(_, timed, _)| {
            !matches!(
                timed.operation,
                PulseOperation::ConditionalOperation { .. } | PulseOperation::LoopOperation { .. }
            )
        })
        .map(|(index, timed, factor)| (*index, format!("operation {index}"), timed, *factor))
        .collect();
    let stacked = get_stacked_pulses(&outside, port, clock)?;
    let is_stacked = stacked.is_some();
    for (start, end, index, converted) in stacked.into_iter().flatten() {
        other_spans.push((start, end, Some(index)));
        blocks.others.push((start, end, Some(index)));
        operations.extend(converted);
    }
    for (index, timed, factor) in &listed {
        let (index, factor) = (*index, *factor);
        let name = format!("operation {index}");
        if matches!(timed.operation, PulseOperation::LoopOperation { .. }) {
            let (start, end, converted) = get_loop(timed, &name, port, clock, feedback)?;
            if !converted.is_empty() {
                other_spans.push((start, end, Some(index)));
                blocks.others.push((start, end, Some(index)));
                blocks.loops.push((start, end, index));
                operations.extend(converted);
            }
            continue;
        }
        if matches!(timed.operation, PulseOperation::ConditionalOperation { .. }) {
            let conditional = get_conditional(timed, index, &name, port, clock, feedback)?;
            if let Some((start, end, converted)) = conditional {
                conditional_spans.push((start, end, index));
                operations.extend(converted);
            }
            continue;
        }
        if is_stacked && get_pulse_shape(&timed.operation, port, clock)?.is_some() {
            continue;
        }
        let (start, duration, converted) = convert_timed(timed, &name, port, clock, factor)?;
        if !converted.is_empty() {
            other_spans.push((start, start + duration, Some(index)));
        }
        blocks.add(index, start, start + duration, &converted);
        operations.extend(converted);
    }
    let resets = place_resets(
        feedback.get_latch_resets(port, clock, ""),
        &operations,
        &conditional_spans,
        &blocks,
        get_repetition_duration(schedule)?,
    )?;
    for &(start, end, index) in &conditional_spans {
        blocks.others.push((start, end, Some(index)));
    }
    for reset in &resets {
        let span = (reset.time, reset.time + MIN_TIME_BETWEEN_OPERATIONS, None);
        other_spans.push(span);
        blocks.others.push(span);
    }
    operations.splice(resets_at..resets_at, resets);
    check_conditionals_are_alone(&conditional_spans, &other_spans, port, clock, "")?;
    blocks.check_are_alone(port, clock, "")?;
    operations.push(Operation {
        time: get_repetition_duration(schedule)?,
        kind: OperationKind::LoopEnd,
    });
    let mut operations = sort_operations(operations);
    check_markers_are_apart(&operations, port)?;

    wrap_pulses_with_phase_shifts(&mut operations)?;
    let mut operations = combine_phase_shifts(operations);
    check_time_between_nco_updates(&operations, clock)?;
    insert_parameter_updates(&mut operations)?;
    Ok(operations)
}

/// The `latch_rst` of each count that is set back, at the first time from when it can be that
/// the sequencer is free: not in a conditional, a loop or a ramp that is played in parts, and
/// 4 ns or more from what else it does before `end`. One that nothing is in the way of stays
/// right after its acquisition starts.
fn place_resets(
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

/// Checks that a marker is not set high while it is: a sequencer has one marker for a port,
/// which the end of the first of two pulses would set low.
fn check_markers_are_apart(operations: &[Operation], port: &str) -> Result<()> {
    let mut high_since = None;
    for operation in operations {
        let OperationKind::Markers { is_on, .. } = operation.kind else {
            continue;
        };
        if let (true, Some(since)) = (is_on, high_since) {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "port '{port}': a MarkerPulse starts at {} ns, while the one from {} ns lasts; \
                     the marker pulses of a port are one after the other",
                    operation.time - SCHEDULE_START,
                    since - SCHEDULE_START
                ),
            ));
        }
        high_since = is_on.then_some(operation.time);
    }
    Ok(())
}

/// Sorts operations by when they start. Those at the same time stay in the order the
/// schedule has them, and what a loop in the repetition repeats stays together, where the
/// loop starts.
fn sort_operations(operations: Vec<Operation>) -> Vec<Operation> {
    let mut depth = 0_usize;
    let mut loop_start = 0;
    let mut keyed: Vec<(i64, Operation)> = Vec::with_capacity(operations.len());
    for operation in operations {
        if matches!(operation.kind, OperationKind::RepeatBegin { .. }) {
            if depth == 0 {
                loop_start = operation.time;
            }
            depth += 1;
        }
        let key = if depth == 0 {
            operation.time
        } else {
            loop_start
        };
        if matches!(operation.kind, OperationKind::RepeatEnd) {
            depth = depth.saturating_sub(1);
        }
        keyed.push((key, operation));
    }
    // A marker goes low before what else is at that time, so one that follows it at once
    // goes high after.
    keyed.sort_by_key(|(key, operation)| {
        let is_marker_end = matches!(operation.kind, OperationKind::Markers { is_on: false, .. });
        (*key, !is_marker_end || operation.time != *key)
    });
    keyed.into_iter().map(|(_, operation)| operation).collect()
}

/// A `ConditionalOperation` as the sequencer's operations, with when it starts and when it is
/// over. Nothing if its port and clock play none of it. `index` is its place in what it is in.
fn get_conditional(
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
fn get_loop(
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

    let mut steps = Vec::new();
    // When the pulses that step start and end, and when the delays that step start.
    let mut stepped_spans = Vec::new();
    let mut waits = Vec::new();
    let leaves: Vec<(usize, String, &TimedOperation, Complex64)> = inner_operations
        .iter()
        .enumerate()
        .filter(|(_, inner)| {
            !matches!(
                inner.operation,
                PulseOperation::ConditionalOperation { .. }
                    | PulseOperation::LoopOperation { .. }
                    | PulseOperation::SteppedOperation { .. }
            )
        })
        .map(|(index, inner)| (index, format!("operation {index} of {name}"), inner, ONE))
        .collect();
    let stacked = get_stacked_pulses(&leaves, port, clock)?;
    let is_stacked = stacked.is_some();
    let parent = format!(" of {name}");
    let mut blocks = Blocks::default();
    // When each conditional of a pass starts and is over, and what is not in one.
    let mut conditional_spans = Vec::new();
    let mut other_spans = Vec::new();
    let mut body = Vec::new();
    for (stacked_start, stacked_end, index, converted) in stacked.into_iter().flatten() {
        other_spans.push((stacked_start, stacked_end, Some(index)));
        blocks
            .others
            .push((stacked_start, stacked_end, Some(index)));
        body.extend(converted);
    }
    for (index, inner) in inner_operations.iter().enumerate() {
        let inner_name = format!("operation {index} of {name}");
        if matches!(inner.operation, PulseOperation::LoopOperation { .. }) {
            let (inner_start, inner_end, converted) =
                get_loop(inner, &inner_name, port, clock, feedback)?;
            if !converted.is_empty() {
                other_spans.push((inner_start, inner_end, Some(index)));
                blocks.others.push((inner_start, inner_end, Some(index)));
                blocks.loops.push((inner_start, inner_end, index));
                body.extend(converted);
            }
            continue;
        }
        if matches!(inner.operation, PulseOperation::ConditionalOperation { .. }) {
            let conditional = get_conditional(inner, index, &inner_name, port, clock, feedback)?;
            if let Some((inner_start, inner_end, converted)) = conditional {
                conditional_spans.push((inner_start, inner_end, index));
                blocks.others.push((inner_start, inner_end, Some(index)));
                body.extend(converted);
            }
            continue;
        }
        if is_stacked && get_pulse_shape(&inner.operation, port, clock)?.is_some() {
            continue;
        }
        if let PulseOperation::SteppedOperation { step, operation } = &inner.operation {
            let stepped = get_stepped(
                inner,
                *step,
                operation,
                *repetitions,
                &mut steps,
                &inner_name,
                port,
                clock,
            )?;
            match stepped {
                Stepped::Wait(wait) => waits.push(wait),
                Stepped::Operations(inner_start, duration, converted) => {
                    if !converted.is_empty() {
                        other_spans.push((inner_start, inner_start + duration, Some(index)));
                        if duration > 0 {
                            stepped_spans.push((inner_start, inner_start + duration, index));
                        }
                    }
                    blocks.add(index, inner_start, inner_start + duration, &converted);
                    body.extend(converted);
                }
            }
            continue;
        }
        let (inner_start, duration, converted) =
            convert_timed(inner, &inner_name, port, clock, ONE)?;
        if !converted.is_empty() {
            other_spans.push((inner_start, inner_start + duration, Some(index)));
        }
        blocks.add(index, inner_start, inner_start + duration, &converted);
        body.extend(converted);
    }
    let resets = place_resets(
        feedback.get_latch_resets(port, clock, name),
        &body,
        &conditional_spans,
        &blocks,
        start + pass,
    )?;
    for reset in &resets {
        let span = (reset.time, reset.time + MIN_TIME_BETWEEN_OPERATIONS, None);
        other_spans.push(span);
        blocks.others.push(span);
    }
    body.splice(0..0, resets);
    check_conditionals_are_alone(&conditional_spans, &other_spans, port, clock, &parent)?;
    check_stepped_pulses_are_alone(&stepped_spans, inner_operations, port, clock, &parent)?;
    blocks.check_are_alone(port, clock, &parent)?;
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

/// What an operation of which a parameter steps is in a sequencer's loop.
enum Stepped {
    /// A wait that steps, which every port and clock of the loop has.
    Wait(Operation),
    /// When it starts, how long it lasts, and what it is on this port and clock.
    Operations(i64, i64, Vec<Operation>),
}

/// An operation of a loop of which a parameter steps, with its step added to `steps` if it is
/// this port and clock's.
#[allow(clippy::too_many_arguments)]
fn get_stepped(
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
struct Blocks {
    /// When each ramp that is played in parts starts and ends, and each `LoopOperation`.
    ramps: Vec<(i64, i64, usize)>,
    loops: Vec<(i64, i64, usize)>,
    /// When everything that is not idling starts and ends.
    others: Vec<(i64, i64, Option<usize>)>,
}

impl Blocks {
    /// Notes what an operation of the schedule became, unless it only idles.
    fn add(&mut self, index: usize, start: i64, end: i64, converted: &[Operation]) {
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
    fn check_are_alone(&self, port: &str, clock: &str, parent: &str) -> Result<()> {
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

fn has_repeat(operations: &[Operation]) -> bool {
    operations
        .iter()
        .any(|operation| matches!(operation.kind, OperationKind::RepeatBegin { .. }))
}

/// One operation of the schedule as the sequencer's, with when it starts and how long it
/// lasts, in nanoseconds.
fn convert_timed(
    timed: &TimedOperation,
    name: &str,
    port: &str,
    clock: &str,
    factor: Complex64,
) -> Result<(i64, i64, Vec<Operation>)> {
    let start = SCHEDULE_START + to_grid_time(timed.time, &format!("the time of {name}"))?;
    let duration_seconds = get_duration(&timed.operation);
    let duration = to_grid_time(duration_seconds, &format!("the duration of {name}"))?;
    let converted = convert(
        &timed.operation,
        port,
        clock,
        start,
        duration,
        duration_seconds,
        factor,
    )
    .map_err(|error| Error::new(error.kind, format!("{name}: {}", error.message)))?;
    Ok((start, duration, converted))
}

/// Checks that nothing else happens on the port and clock while a conditional is played: the
/// sequencer would play that on the condition too. `parent` is what an operation is of, if it
/// is in another.
fn check_conditionals_are_alone(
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

/// Whether the operation plays or acquires, which makes parameters set before it take effect.
pub(crate) fn is_real_time(kind: &OperationKind) -> bool {
    matches!(
        kind,
        OperationKind::Pulse(_) | OperationKind::Acquisition(_) | OperationKind::UpdateParameters
    )
}

/// Whether the operation sets a parameter that only takes effect at the next instruction that
/// plays, acquires or updates.
pub(crate) fn is_parameter(kind: &OperationKind) -> bool {
    matches!(
        kind,
        OperationKind::ResetPhase
            | OperationKind::ShiftPhase { .. }
            | OperationKind::SetFrequency { .. }
            | OperationKind::Offset { .. }
            | OperationKind::SteppedOffset { .. }
            | OperationKind::SteppedShiftPhase { .. }
            | OperationKind::SteppedFrequency { .. }
            | OperationKind::Markers { .. }
            | OperationKind::Timestamp
    )
}

/// What a pulse of the port and clock is called, its shape, and the degrees the clock is
/// shifted by while it plays; none for what is not a pulse of theirs.
fn get_pulse_shape(
    operation: &PulseOperation,
    port: &str,
    clock: &str,
) -> Result<Option<(&'static str, Shape, f64)>> {
    let is_here = |operation_port: &str, operation_clock: &str| {
        operation_port == port && operation_clock == clock
    };
    let pulse = match operation {
        PulseOperation::SquarePulse {
            amplitude,
            port,
            clock,
            phase,
            ..
        } if is_here(port, clock) => {
            let shape = Shape::Square {
                amplitude: *amplitude,
            };
            ("SquarePulse", shape, *phase)
        }
        PulseOperation::DragPulse {
            amplitude,
            beta,
            sigma,
            phase,
            port,
            clock,
            ..
        } if is_here(port, clock) => {
            let shape = Shape::Drag {
                amplitude: *amplitude,
                beta: *beta,
                sigma: *sigma,
                phase: *phase,
            };
            // The phase turns the waveform, not the clock.
            ("DRAGPulse", shape, 0.0)
        }
        PulseOperation::GaussPulse {
            amplitude,
            sigma,
            phase,
            port,
            clock,
            ..
        } if is_here(port, clock) => {
            let shape = Shape::Drag {
                amplitude: *amplitude,
                beta: 0.0,
                sigma: *sigma,
                phase: *phase,
            };
            ("GaussPulse", shape, 0.0)
        }
        PulseOperation::RampPulse {
            amplitude,
            phase,
            port,
            clock,
            ..
        } if is_here(port, clock) => {
            let shape = Shape::Ramp {
                amplitude: *amplitude,
            };
            ("RampPulse", shape, *phase)
        }
        PulseOperation::SoftSquarePulse {
            amplitude,
            phase,
            port,
            clock,
            ..
        } if is_here(port, clock) => {
            let shape = Shape::SoftSquare {
                amplitude: *amplitude,
            };
            ("SoftSquarePulse", shape, *phase)
        }
        PulseOperation::NumericalPulse {
            samples,
            t_samples,
            amplitude,
            interpolation,
            phase,
            port,
            clock,
        } if is_here(port, clock) => {
            let shape = Shape::Numerical {
                samples: samples.clone(),
                t_samples: t_samples.clone(),
                amplitude: *amplitude,
                interpolation: *interpolation,
            };
            ("NumericalPulse", shape, *phase)
        }
        _ => return Ok(None),
    };
    Ok(Some(pulse))
}

/// The pulses of the port and clock among operations, each with its position in the schedule
/// and what an error calls it, added to one another where they overlap: when each stacked
/// pulse starts and ends, the position of the first it is made of, and the operations of the
/// sequencer it is. None if no two overlap.
#[allow(clippy::type_complexity)]
fn get_stacked_pulses(
    timed_operations: &[(usize, String, &TimedOperation, Complex64)],
    port: &str,
    clock: &str,
) -> Result<Option<Vec<(i64, i64, usize, Vec<Operation>)>>> {
    let mut pulses = Vec::new();
    for (index, name, timed, factor) in timed_operations {
        let shape = get_pulse_shape(&timed.operation, port, clock)
            .map_err(|error| Error::new(error.kind, format!("{name}: {}", error.message)))?;
        let Some((_, shape, phase)) = shape else {
            continue;
        };
        let duration_seconds = get_duration(&timed.operation);
        pulses.push(SourcePulse {
            index: *index,
            name: name.clone(),
            start: to_grid_time(timed.time, &format!("the time of {name}"))?,
            duration: to_grid_time(duration_seconds, &format!("the duration of {name}"))?,
            duration_seconds,
            shape: shape.scaled_by(*factor),
            phase,
        });
    }
    let Some(stacked) = stack_pulses(&pulses, port, clock)? else {
        return Ok(None);
    };
    let mut converted_pulses = Vec::with_capacity(stacked.len());
    for pulse in stacked {
        let name = format!(
            "what plays on port '{port}' and clock '{clock}' from {} ns on, of pulses that overlap",
            (pulse.timed.time * 1e9).round()
        );
        let (start, duration, mut converted) =
            convert_timed(&pulse.timed, &name, port, clock, ONE)?;
        if pulse.is_numerical {
            for operation in &mut converted {
                if let OperationKind::Pulse(played) = &mut operation.kind {
                    played.name = "SimpleNumericalPulse";
                }
            }
        }
        converted_pulses.push((start, start + duration, pulse.index, converted));
    }
    Ok(Some(converted_pulses))
}

/// One operation of the schedule as the sequencer's operations, none if it is another's.
fn convert(
    operation: &PulseOperation,
    port: &str,
    clock: &str,
    start: i64,
    duration: i64,
    duration_seconds: f64,
    factor: Complex64,
) -> Result<Vec<Operation>> {
    let at = |time: i64, kind: OperationKind| Operation { time, kind };
    let is_here = |operation_port: &str, operation_clock: &str| {
        operation_port == port && operation_clock == clock
    };
    let get_pulse = |name: &'static str, shape: Shape, phase: f64| {
        OperationKind::Pulse(Pulse {
            name,
            duration,
            duration_seconds,
            shape,
            phase,
            step: None,
        })
    };
    if let Some((name, shape, phase)) = get_pulse_shape(operation, port, clock)? {
        return match shape.scaled_by(factor) {
            Shape::Square { amplitude } if duration >= PULSE_STITCHING_DURATION => {
                Ok(get_long_square_pulse(amplitude, phase, start, duration))
            }
            Shape::Ramp { amplitude } if duration > RAMP_STITCHING_DURATION => {
                // What is left after the last whole part is a pulse of its own.
                let rest = duration % RAMP_STITCHING_DURATION;
                if (1..MIN_TIME_BETWEEN_OPERATIONS).contains(&rest) {
                    return Err(Error::new(
                        ErrorKind::InvalidInput,
                        format!(
                            "a ramp of {duration} ns is played in parts of \
                             {RAMP_STITCHING_DURATION} ns, and {rest} ns would be left for \
                             its last part; a part lasts {MIN_TIME_BETWEEN_OPERATIONS} ns or \
                             more. Make the ramp {rest} ns shorter, or {} ns longer",
                            MIN_TIME_BETWEEN_OPERATIONS - rest
                        ),
                    ));
                }
                Ok(get_long_ramp_pulse(amplitude, phase, start, duration))
            }
            shape => Ok(vec![at(start, get_pulse(name, shape, phase))]),
        };
    }
    let operations = match operation {
        PulseOperation::IdlePulse { .. } if clock == BASEBAND_CLOCK => {
            vec![at(start, OperationKind::Idle)]
        }
        PulseOperation::VoltageOffset {
            offset_path_i,
            offset_path_q,
            port,
            clock,
        } if is_here(port, clock) => {
            vec![at(
                start,
                OperationKind::Offset {
                    path_i: *offset_path_i,
                    path_q: *offset_path_q,
                },
            )]
        }
        PulseOperation::ShiftClockPhase {
            phase_shift,
            clock: shifted,
        } if shifted == clock => {
            vec![at(
                start,
                OperationKind::ShiftPhase {
                    degrees: *phase_shift,
                },
            )]
        }
        PulseOperation::ResetClockPhase { clock: reset } if reset == clock => {
            vec![at(start, OperationKind::ResetPhase)]
        }
        PulseOperation::SetClockFrequency {
            clock: set,
            frequency,
        } if set == clock => {
            vec![at(
                start,
                OperationKind::SetFrequency {
                    frequency: *frequency,
                },
            )]
        }
        PulseOperation::IqIntegration {
            port,
            clock,
            acq_label,
            weights_a,
            weights_b,
            average_segment_repetitions,
            ..
        } if is_here(port, clock) => {
            let weights = match (weights_a, weights_b) {
                (Some(weights_a), Some(weights_b)) => Some((weights_a.clone(), weights_b.clone())),
                (None, None) => None,
                _ => {
                    return Err(Error::new(
                        ErrorKind::InvalidInput,
                        "an IQIntegration with weights for one path only; give both or neither"
                            .to_owned(),
                    ));
                }
            };
            let protocol = if weights.is_some() {
                AcquisitionProtocol::NumericalSeparatedWeightedIntegration
            } else {
                AcquisitionProtocol::SsbIntegrationComplex
            };
            vec![at(
                start,
                OperationKind::Acquisition(Acquisition {
                    label: acq_label.clone(),
                    protocol,
                    duration,
                    duration_seconds,
                    weights,
                    rotation: 0.0,
                    threshold: 0.0,
                    is_appended: !average_segment_repetitions,
                    is_distribution: false,
                    count_threshold: None,
                    timing: Timing::default(),
                }),
            )]
        }
        PulseOperation::ThresholdedIqIntegration {
            port,
            clock,
            acq_label,
            acq_rotation,
            acq_threshold,
            average_segment_repetitions,
            ..
        } if is_here(port, clock) => {
            vec![at(
                start,
                OperationKind::Acquisition(Acquisition {
                    label: acq_label.clone(),
                    protocol: AcquisitionProtocol::ThresholdedIqIntegration,
                    duration,
                    duration_seconds,
                    weights: None,
                    rotation: *acq_rotation,
                    threshold: *acq_threshold,
                    is_appended: !average_segment_repetitions,
                    is_distribution: false,
                    count_threshold: None,
                    timing: Timing::default(),
                }),
            )]
        }
        PulseOperation::Trace {
            port,
            clock,
            acq_label,
            ..
        } if is_here(port, clock) => {
            vec![at(
                start,
                OperationKind::Acquisition(Acquisition {
                    label: acq_label.clone(),
                    protocol: AcquisitionProtocol::Trace,
                    duration,
                    duration_seconds,
                    weights: None,
                    rotation: 0.0,
                    threshold: 0.0,
                    is_appended: false,
                    is_distribution: false,
                    count_threshold: None,
                    timing: Timing::default(),
                }),
            )]
        }
        PulseOperation::MarkerPulse {
            port,
            clock,
            fine_start_delay,
            fine_end_delay,
            ..
        } if is_here(port, clock) => {
            if duration < MIN_TIME_BETWEEN_OPERATIONS {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "a MarkerPulse lasts {duration} ns; it lasts \
                         {MIN_TIME_BETWEEN_OPERATIONS} ns or longer"
                    ),
                ));
            }
            vec![
                at(
                    start,
                    OperationKind::Markers {
                        is_on: true,
                        fine_delay: *fine_start_delay,
                    },
                ),
                at(
                    start + duration,
                    OperationKind::Markers {
                        is_on: false,
                        fine_delay: *fine_end_delay,
                    },
                ),
            ]
        }
        PulseOperation::TriggerCount {
            port,
            clock,
            acq_label,
            average_segment_repetitions,
            fine_start_delay,
            fine_end_delay,
            ..
        } if is_here(port, clock) => {
            let is_appended = !average_segment_repetitions;
            vec![at(
                start,
                get_count(
                    acq_label,
                    duration,
                    duration_seconds,
                    is_appended,
                    false,
                    None,
                    (*fine_start_delay, *fine_end_delay),
                ),
            )]
        }
        PulseOperation::TriggerCountDistribution {
            port,
            clock,
            acq_label,
            fine_start_delay,
            fine_end_delay,
            ..
        } if is_here(port, clock) => {
            vec![at(
                start,
                get_count(
                    acq_label,
                    duration,
                    duration_seconds,
                    false,
                    true,
                    None,
                    (*fine_start_delay, *fine_end_delay),
                ),
            )]
        }
        PulseOperation::ThresholdedTriggerCount {
            port,
            clock,
            acq_label,
            threshold,
            feedback_trigger_condition,
            average_segment_repetitions,
            ..
        } if is_here(port, clock) => {
            let count_threshold = CountThreshold {
                threshold: *threshold,
                condition: *feedback_trigger_condition,
            };
            vec![at(
                start,
                get_count(
                    acq_label,
                    duration,
                    duration_seconds,
                    !average_segment_repetitions,
                    false,
                    Some(count_threshold),
                    (0.0, 0.0),
                ),
            )]
        }
        PulseOperation::Timestamp { port, clock } if is_here(port, clock) => {
            vec![at(start, OperationKind::Timestamp)]
        }
        PulseOperation::Timetag {
            port,
            clock,
            acq_label,
            average_segment_repetitions,
            time_source,
            time_ref,
            time_ref_port,
            fine_start_delay,
            fine_end_delay,
            ..
        } if is_here(port, clock) => {
            let timing = Timing {
                fine_start_delay: *fine_start_delay,
                fine_end_delay: *fine_end_delay,
                time_source: Some(*time_source),
                time_ref: Some(*time_ref),
                time_ref_port: time_ref_port.clone(),
            };
            let protocol = AcquisitionProtocol::Timetag;
            let is_appended = !average_segment_repetitions;
            vec![at(
                start,
                get_timetag(
                    acq_label,
                    protocol,
                    duration,
                    duration_seconds,
                    is_appended,
                    timing,
                ),
            )]
        }
        PulseOperation::TimetagTrace {
            port,
            clock,
            acq_label,
            time_ref,
            time_ref_port,
            fine_start_delay,
            fine_end_delay,
            ..
        } if is_here(port, clock) => {
            // Every trigger of the window is recorded, from the first on.
            let timing = Timing {
                fine_start_delay: *fine_start_delay,
                fine_end_delay: *fine_end_delay,
                time_source: Some(TimeSource::First),
                time_ref: Some(*time_ref),
                time_ref_port: time_ref_port.clone(),
            };
            let protocol = AcquisitionProtocol::TimetagTrace;
            vec![at(
                start,
                get_timetag(
                    acq_label,
                    protocol,
                    duration,
                    duration_seconds,
                    true,
                    timing,
                ),
            )]
        }
        _ => Vec::new(),
    };
    Ok(operations)
}

/// A count of the triggers on an input.
fn get_count(
    label: &str,
    duration: i64,
    duration_seconds: f64,
    is_appended: bool,
    is_distribution: bool,
    count_threshold: Option<CountThreshold>,
    fine_delays: (f64, f64),
) -> OperationKind {
    let protocol = if count_threshold.is_some() {
        AcquisitionProtocol::ThresholdedTriggerCount
    } else {
        AcquisitionProtocol::TriggerCount
    };
    OperationKind::Acquisition(Acquisition {
        label: label.to_owned(),
        protocol,
        duration,
        duration_seconds,
        weights: None,
        rotation: 0.0,
        threshold: 0.0,
        is_appended,
        is_distribution,
        count_threshold,
        timing: Timing {
            fine_start_delay: fine_delays.0,
            fine_end_delay: fine_delays.1,
            ..Timing::default()
        },
    })
}

/// An acquisition of the times of triggers.
fn get_timetag(
    label: &str,
    protocol: AcquisitionProtocol,
    duration: i64,
    duration_seconds: f64,
    is_appended: bool,
    timing: Timing,
) -> OperationKind {
    OperationKind::Acquisition(Acquisition {
        label: label.to_owned(),
        protocol,
        duration,
        duration_seconds,
        weights: None,
        rotation: 0.0,
        threshold: 0.0,
        is_appended,
        is_distribution: false,
        count_threshold: None,
        timing,
    })
}

/// A long square pulse as an offset that is held, and a pulse over its last 4 ns.
fn get_long_square_pulse(
    amplitude: Complex64,
    phase: f64,
    start: i64,
    duration: i64,
) -> Vec<Operation> {
    let at = |time: i64, kind: OperationKind| Operation { time, kind };
    let tail_start = start + duration - MIN_TIME_BETWEEN_OPERATIONS;
    let mut operations = Vec::new();
    if phase != 0.0 {
        operations.push(at(start, OperationKind::ShiftPhase { degrees: phase }));
    }
    operations.push(at(
        start,
        OperationKind::Offset {
            path_i: amplitude.re,
            path_q: amplitude.im,
        },
    ));
    operations.push(at(
        tail_start,
        OperationKind::Offset {
            path_i: 0.0,
            path_q: 0.0,
        },
    ));
    operations.push(at(
        tail_start,
        OperationKind::Pulse(Pulse {
            name: "SquarePulse",
            duration: MIN_TIME_BETWEEN_OPERATIONS,
            duration_seconds: MIN_TIME_BETWEEN_OPERATIONS as f64 * 1e-9,
            shape: Shape::Square { amplitude },
            phase: 0.0,
            step: None,
        }),
    ));
    if phase != 0.0 {
        operations.push(at(
            start + duration,
            OperationKind::ShiftPhase { degrees: -phase },
        ));
    }
    operations
}

/// A long ramp as ramps of [`RAMP_STITCHING_DURATION`], each from nothing, on an offset that
/// a register steps up from one to the next, and a last ramp of what is left.
///
fn get_long_ramp_pulse(amplitude: f64, phase: f64, start: i64, duration: i64) -> Vec<Operation> {
    let at = |time: i64, kind: OperationKind| Operation { time, kind };
    let get_ramp = |duration: i64, amplitude: f64| {
        OperationKind::Pulse(Pulse {
            name: "RampPulse",
            duration,
            duration_seconds: duration as f64 * 1e-9,
            shape: Shape::Ramp { amplitude },
            phase: 0.0,
            step: None,
        })
    };
    let whole_parts = (duration - 1) / RAMP_STITCHING_DURATION;
    let rest = duration - whole_parts * RAMP_STITCHING_DURATION;
    let part_amplitude = RAMP_STITCHING_DURATION as f64 / duration as f64 * amplitude;
    let rest_amplitude = rest as f64 / duration as f64 * amplitude;
    let rest_start = start + whole_parts * RAMP_STITCHING_DURATION;
    let part_end = start + RAMP_STITCHING_DURATION;
    let variable = start;

    let mut operations = Vec::new();
    if phase != 0.0 {
        operations.push(at(start, OperationKind::ShiftPhase { degrees: phase }));
    }
    operations.extend([
        at(start, OperationKind::Assign { variable, value: 0 }),
        at(
            start,
            OperationKind::RepeatBegin {
                repetitions: u32::try_from(whole_parts).unwrap_or(u32::MAX),
                is_swept: true,
                steps: Vec::new(),
            },
        ),
        at(start, OperationKind::VariableOffset { variable }),
        at(start, get_ramp(RAMP_STITCHING_DURATION, part_amplitude)),
        at(part_end, OperationKind::ClearOffset),
        at(
            part_end,
            OperationKind::AddToVariable {
                variable,
                amount: get_register_amplitude(part_amplitude),
            },
        ),
        at(part_end, OperationKind::RepeatEnd),
        at(rest_start, OperationKind::VariableOffset { variable }),
        at(rest_start, get_ramp(rest, rest_amplitude)),
        at(
            start + duration,
            OperationKind::Offset {
                path_i: 0.0,
                path_q: 0.0,
            },
        ),
    ]);
    if phase != 0.0 {
        operations.push(at(
            start + duration,
            OperationKind::ShiftPhase { degrees: -phase },
        ));
    }
    operations
}

/// An amplitude as a register holds it: 32 bits, of which an offset takes the upper 16.
fn get_register_amplitude(amplitude: f64) -> u32 {
    let value = (amplitude * REGISTER_AMPLITUDE)
        .round_ties_even()
        .clamp(-REGISTER_AMPLITUDE, REGISTER_AMPLITUDE - 1.0);
    // A negative value wraps around, as the register does.
    (value as i64).rem_euclid(1_i64 << 32) as u32
}

/// Shifts the clock's phase for the time of each pulse that has a phase.
fn wrap_pulses_with_phase_shifts(operations: &mut Vec<Operation>) -> Result<()> {
    let mut index = 0;
    while index < operations.len() {
        let (start, end, phase) = match &operations[index] {
            Operation {
                time,
                kind: OperationKind::Pulse(pulse),
            } if pulse.phase != 0.0 => (*time, time + pulse.duration, pulse.phase),
            _ => {
                index += 1;
                continue;
            }
        };
        let acquires_during_pulse = operations[index + 1..]
            .iter()
            .take_while(|operation| operation.time <= end)
            .any(|operation| matches!(operation.kind, OperationKind::Acquisition(_)));
        if acquires_during_pulse {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "a pulse with a phase of {phase} degrees plays from {} ns to {} ns, and an \
                     acquisition on the same port and clock starts before it ends; the phase shift \
                     would change what is acquired",
                    start - SCHEDULE_START,
                    end - SCHEDULE_START
                ),
            ));
        }
        // The shift back goes right after the pulse, whatever else starts before the pulse
        // ends: as qblox-scheduler has it, and it then refuses what cannot be played so.
        operations.insert(
            index + 1,
            Operation {
                time: end,
                kind: OperationKind::ShiftPhase { degrees: -phase },
            },
        );
        operations.insert(
            index,
            Operation {
                time: start,
                kind: OperationKind::ShiftPhase { degrees: phase },
            },
        );
        index += 3;
    }
    Ok(())
}

/// Adds up phase shifts that follow one another at the same time: one that steps takes in
/// those that do not.
fn combine_phase_shifts(operations: Vec<Operation>) -> Vec<Operation> {
    let mut combined: Vec<Operation> = Vec::with_capacity(operations.len());
    for operation in operations {
        if let Some(last) = combined.last_mut()
            && last.time == operation.time
        {
            match (&mut last.kind, &operation.kind) {
                (
                    OperationKind::ShiftPhase { degrees: total }
                    | OperationKind::SteppedShiftPhase { degrees: total, .. },
                    OperationKind::ShiftPhase { degrees },
                ) => {
                    *total += degrees;
                    continue;
                }
                (
                    OperationKind::ShiftPhase { degrees: total },
                    OperationKind::SteppedShiftPhase { slot, degrees },
                ) => {
                    last.kind = OperationKind::SteppedShiftPhase {
                        slot: *slot,
                        degrees: *total + degrees,
                    };
                    continue;
                }
                _ => {}
            }
        }
        combined.push(operation);
    }
    combined
}

/// Checks that updates of the phase, and of the frequency, are far enough apart.
fn check_time_between_nco_updates(operations: &[Operation], clock: &str) -> Result<()> {
    let mut last_frequency_update: Option<i64> = None;
    let mut last_phase_update: Option<i64> = None;
    for operation in operations {
        let (last_update, what) = match operation.kind {
            OperationKind::SetFrequency { .. } | OperationKind::SteppedFrequency { .. } => {
                (&mut last_frequency_update, "frequency")
            }
            OperationKind::ShiftPhase { .. }
            | OperationKind::SteppedShiftPhase { .. }
            | OperationKind::ResetPhase => (&mut last_phase_update, "phase"),
            _ => continue,
        };
        if let Some(last) = *last_update
            && operation.time - last < MIN_TIME_BETWEEN_NCO_OPERATIONS
        {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "the {what} of the clock '{clock}' is updated at {} ns and again at {} ns; \
                     updates of the {what} are at least {MIN_TIME_BETWEEN_NCO_OPERATIONS} ns apart, \
                     so there is a delay between them",
                    last - SCHEDULE_START,
                    operation.time - SCHEDULE_START
                ),
            ));
        }
        *last_update = Some(operation.time);
    }
    Ok(())
}

/// Adds an update after each parameter that nothing playing or acquiring at the same time
/// makes take effect.
///
/// What a conditional sets at its very end has no time left in it: it takes effect right
/// after the conditional.
fn insert_parameter_updates(operations: &mut Vec<Operation>) -> Result<()> {
    let end_time = operations.last().map_or(0, |operation| operation.time);
    let mut index = 0;
    while index < operations.len() {
        if is_parameter(&operations[index].kind) {
            let time = operations[index].time;
            if let Some(end) = get_conditional_end(operations, index) {
                let after = time + MIN_TIME_BETWEEN_OPERATIONS;
                if after == end_time {
                    insert_parameter_update(operations, 0, 0)?;
                    while !is_parameter(&operations[index].kind) || operations[index].time != time {
                        index += 1;
                    }
                } else {
                    insert_parameter_update(operations, end + 1, after)?;
                }
            } else if time == end_time {
                // It takes effect at the start of the next repetition.
                insert_parameter_update(operations, 0, 0)?;
                // What was inserted is before this operation.
                while !is_parameter(&operations[index].kind) || operations[index].time != time {
                    index += 1;
                }
            } else {
                insert_parameter_update(operations, index, time)?;
            }
        }
        index += 1;
    }
    Ok(())
}

/// The position of the end of the conditional that the parameter at `index` is the last thing
/// of, if it is: nothing after it in the conditional makes it take effect.
fn get_conditional_end(operations: &[Operation], index: usize) -> Option<usize> {
    let time = operations[index].time;
    for (position, operation) in operations.iter().enumerate().skip(index + 1) {
        if operation.time != time || is_real_time(&operation.kind) {
            return None;
        }
        if matches!(operation.kind, OperationKind::ConditionalEnd) {
            return Some(position);
        }
    }
    None
}

/// Adds an update at `time` after the operations at that time, from `index` on, unless one of
/// them makes parameters take effect.
fn insert_parameter_update(operations: &mut Vec<Operation>, index: usize, time: i64) -> Result<()> {
    let update = Operation {
        time,
        kind: OperationKind::UpdateParameters,
    };
    // Where a loop in the repetition opens at this time: an update is not in it.
    let mut loop_start = None;
    for position in index..operations.len() {
        let operation = &operations[position];
        // Nor is it after a delay that steps and starts at this time.
        let is_barrier = matches!(
            operation.kind,
            OperationKind::RepeatBegin { .. } | OperationKind::SteppedWait { .. }
        );
        if is_barrier && operation.time == time {
            loop_start.get_or_insert(position);
        }
        // A loop's end is not part of what it repeats: an update goes before it.
        let is_pass_end = matches!(operation.kind, OperationKind::RepeatEnd);
        let is_end = is_pass_end || matches!(operation.kind, OperationKind::LoopEnd);
        if operation.time != time || is_end {
            if is_pass_end && operation.time == time {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "a parameter is set at {} ns, as a pass of a loop ends, and nothing \
                         plays then to make it take effect; leave \
                         {MIN_TIME_BETWEEN_OPERATIONS} ns or more after it in the pass",
                        time - SCHEDULE_START
                    ),
                ));
            }
            if operation.time - time < MIN_TIME_BETWEEN_OPERATIONS {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "a parameter is set at {} ns and the next operation on the same port and \
                         clock is at {} ns; it must be at the same time or at least \
                         {MIN_TIME_BETWEEN_OPERATIONS} ns later",
                        time - SCHEDULE_START,
                        operation.time - SCHEDULE_START
                    ),
                ));
            }
            operations.insert(loop_start.unwrap_or(position), update);
            return Ok(());
        }
        if is_real_time(&operation.kind) {
            return Ok(());
        }
    }
    operations.push(update);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compile::feedback::get_feedback;

    const PORT: &str = "q0:mw";
    const CLOCK: &str = "q0.01";

    /// The operations of the test port and clock for a schedule with these operations, as JSON.
    fn get_test_operations(operations: &str) -> Result<Vec<Operation>> {
        let schedule = TimedSchedule::from_json(&format!(
            r#"{{"name": "test", "repetitions": 3, "clocks": {{"q0.01": 5e7, "q0.12": 6e7}}, "operations": [{operations}]}}"#
        ))?;
        let feedback = get_feedback(&schedule, &[(PORT.to_owned(), CLOCK.to_owned())])?;
        get_operations(&schedule, PORT, CLOCK, &feedback, &Crosstalk::default())
    }

    /// Each operation's time, and a word for its kind.
    fn summarize(operations: &[Operation]) -> Vec<(i64, String)> {
        operations
            .iter()
            .map(|operation| {
                let kind = match &operation.kind {
                    OperationKind::LoopBegin { repetitions } => format!("begin {repetitions}"),
                    OperationKind::LoopEnd => "end".to_owned(),
                    OperationKind::ResetPhase => "reset".to_owned(),
                    OperationKind::ShiftPhase { degrees } => format!("shift {degrees}"),
                    OperationKind::SetFrequency { .. } => "frequency".to_owned(),
                    OperationKind::Offset { path_i, path_q } => format!("offset {path_i} {path_q}"),
                    OperationKind::Markers { is_on, .. } => format!("markers {is_on}"),
                    OperationKind::Timestamp => "timestamp".to_owned(),
                    OperationKind::UpdateParameters => "update".to_owned(),
                    OperationKind::Pulse(pulse) => format!("pulse {}", pulse.duration),
                    OperationKind::Acquisition(acquisition) => {
                        format!("acquire {}", acquisition.label)
                    }
                    OperationKind::Idle => "idle".to_owned(),
                    OperationKind::ConditionalBegin { mask, .. } => format!("if {mask}"),
                    OperationKind::ConditionalEnd => "end if".to_owned(),
                    OperationKind::LatchReset => "latch reset".to_owned(),
                    OperationKind::Assign { value, .. } => format!("assign {value}"),
                    OperationKind::AddToVariable { amount, .. } => format!("add {amount}"),
                    OperationKind::VariableOffset { .. } => "variable offset".to_owned(),
                    OperationKind::ClearOffset => "clear offset".to_owned(),
                    OperationKind::RepeatBegin { repetitions, .. } => {
                        format!("repeat {repetitions}")
                    }
                    OperationKind::RepeatEnd => "end repeat".to_owned(),
                    OperationKind::SteppedOffset { .. } => "stepped offset".to_owned(),
                    OperationKind::SteppedShiftPhase { .. } => "stepped shift".to_owned(),
                    OperationKind::SteppedFrequency { .. } => "stepped frequency".to_owned(),
                    OperationKind::SteppedWait { .. } => "stepped wait".to_owned(),
                };
                (operation.time, kind)
            })
            .collect()
    }

    fn assert_operations(operations: &str, expected: &[(i64, &str)]) {
        let summary = summarize(&get_test_operations(operations).unwrap());
        let expected: Vec<(i64, String)> = expected
            .iter()
            .map(|(time, kind)| (*time, (*kind).to_owned()))
            .collect();
        assert_eq!(summary, expected);
    }

    #[test]
    fn the_schedule_runs_in_a_loop_that_resets_the_phase_and_idles_4_ns() {
        assert_operations(
            r#"{"time": 0, "name": "GaussPulse", "amplitude": 0.5, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"},
               {"time": 1e-7, "name": "IdlePulse", "duration": 1e-7}"#,
            &[
                (0, "begin 3"),
                (0, "reset"),
                (0, "update"),
                (4, "pulse 20"),
                (204, "end"),
            ],
        );
    }

    #[test]
    fn operations_of_other_ports_and_clocks_are_left_out() {
        assert_operations(
            r#"{"time": 0, "name": "GaussPulse", "amplitude": 0.5, "duration": 2e-8, "port": "q1:mw", "clock": "q0.01"},
               {"time": 0, "name": "GaussPulse", "amplitude": 0.5, "duration": 2e-8, "port": "q0:mw", "clock": "q0.12"},
               {"time": 0, "name": "ShiftClockPhase", "phase_shift": 90, "clock": "q0.12"}"#,
            &[(0, "begin 3"), (0, "reset"), (0, "update"), (24, "end")],
        );
    }

    #[test]
    fn a_long_square_pulse_is_an_offset_and_a_pulse_over_its_last_4_ns() {
        assert_operations(
            r#"{"time": 0, "name": "SquarePulse", "amplitude": [0.25, -0.5], "duration": 1e-7, "port": "q0:mw", "clock": "q0.01"}"#,
            &[
                (0, "begin 3"),
                (0, "reset"),
                (0, "update"),
                (4, "offset 0.25 -0.5"),
                (4, "update"),
                (100, "offset 0 0"),
                (100, "pulse 4"),
                (104, "end"),
            ],
        );
    }

    #[test]
    fn a_square_pulse_shorter_than_100_ns_is_played_whole() {
        assert_operations(
            r#"{"time": 0, "name": "SquarePulse", "amplitude": 0.25, "duration": 9.9e-8, "port": "q0:mw", "clock": "q0.01"}"#,
            &[
                (0, "begin 3"),
                (0, "reset"),
                (0, "update"),
                (4, "pulse 99"),
                (103, "end"),
            ],
        );
    }

    #[test]
    fn a_pulse_with_a_phase_is_wrapped_in_shifts_that_add_up_between_pulses() {
        assert_operations(
            r#"{"time": 0, "name": "SquarePulse", "amplitude": 0.25, "duration": 2e-8, "phase": 90, "port": "q0:mw", "clock": "q0.01"},
               {"time": 2e-8, "name": "RampPulse", "amplitude": 0.25, "duration": 2e-8, "phase": 30, "port": "q0:mw", "clock": "q0.01"},
               {"time": 1e-7, "name": "GaussPulse", "amplitude": 0.25, "duration": 2e-8, "phase": 45, "port": "q0:mw", "clock": "q0.01"}"#,
            &[
                (0, "begin 3"),
                (0, "reset"),
                (0, "update"),
                (4, "shift 90"),
                (4, "pulse 20"),
                (24, "shift -60"),
                (24, "pulse 20"),
                (44, "shift -30"),
                (44, "update"),
                // A Gaussian's phase turns its waveform instead.
                (104, "pulse 20"),
                (124, "end"),
            ],
        );
    }

    #[test]
    fn a_parameter_set_with_a_pulse_needs_no_update() {
        assert_operations(
            r#"{"time": 0, "name": "VoltageOffset", "offset_path_I": 0.1, "offset_path_Q": 0, "port": "q0:mw", "clock": "q0.01"},
               {"time": 0, "name": "ShiftClockPhase", "phase_shift": 10, "clock": "q0.01"},
               {"time": 0, "name": "GaussPulse", "amplitude": 0.5, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"}"#,
            &[
                (0, "begin 3"),
                (0, "reset"),
                (0, "update"),
                (4, "offset 0.1 0"),
                (4, "shift 10"),
                (4, "pulse 20"),
                (24, "end"),
            ],
        );
    }

    #[test]
    fn a_parameter_set_at_the_end_takes_effect_with_the_next_repetitions_reset() {
        assert_operations(
            r#"{"time": 0, "name": "GaussPulse", "amplitude": 0.5, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"},
               {"time": 2e-8, "name": "ShiftClockPhase", "phase_shift": 10, "clock": "q0.01"}"#,
            &[
                (0, "begin 3"),
                (0, "reset"),
                (0, "update"),
                (4, "pulse 20"),
                (24, "shift 10"),
                (24, "end"),
            ],
        );
    }

    #[test]
    fn a_baseband_clock_is_not_reset_and_idles_with_the_schedule() {
        let schedule = TimedSchedule::from_json(
            r#"{"name": "test", "operations": [
                {"time": 0, "name": "SquarePulse", "amplitude": 0.5, "duration": 2e-8, "port": "q0:fl"},
                {"time": 4e-8, "name": "IdlePulse", "duration": 2e-8},
                {"time": 6e-8, "name": "VoltageOffset", "offset_path_I": 0.1, "offset_path_Q": 0, "port": "q0:fl"}
            ]}"#,
        )
        .unwrap();

        let operations = get_operations(
            &schedule,
            "q0:fl",
            BASEBAND_CLOCK,
            &Feedback::default(),
            &Crosstalk::default(),
        )
        .unwrap();

        assert_eq!(
            summarize(&operations),
            [
                (0, "begin 1".to_owned()),
                (0, "idle".to_owned()),
                // The offset set at the end takes effect here, at the next repetition.
                (0, "update".to_owned()),
                (4, "pulse 20".to_owned()),
                (44, "idle".to_owned()),
                (64, "offset 0.1 0".to_owned()),
                (64, "end".to_owned())
            ]
        );
    }

    #[test]
    fn an_integration_keeps_its_kind_and_whether_repetitions_are_kept() {
        let operations = get_test_operations(
            r#"{"time": 0, "name": "IQIntegration", "duration": 3e-7, "acq_label": "m0",
                "weights_a": [0.5, 0.5], "weights_b": [0, 1], "average_segment_repetitions": false,
                "port": "q0:mw", "clock": "q0.01"}"#,
        )
        .unwrap();

        let OperationKind::Acquisition(acquisition) = &operations[3].kind else {
            panic!("{:?} is not an acquisition", operations[3]);
        };
        assert_eq!(
            acquisition.protocol,
            AcquisitionProtocol::NumericalSeparatedWeightedIntegration
        );
        assert_eq!(acquisition.duration, 300);
        assert!(acquisition.is_appended);
        assert_eq!(acquisition.weights, Some((vec![0.5, 0.5], vec![0.0, 1.0])));
    }

    #[test]
    fn what_cannot_be_played_is_invalid_input() {
        let cases = [
            // An operation 2 ns after a parameter is set.
            r#"{"time": 0, "name": "ShiftClockPhase", "phase_shift": 10, "clock": "q0.01"},
               {"time": 2e-9, "name": "GaussPulse", "amplitude": 0.5, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"}"#,
            // Two phase updates 2 ns apart, and one at the time of the loop's reset.
            r#"{"time": 2e-8, "name": "ShiftClockPhase", "phase_shift": 10, "clock": "q0.01"},
               {"time": 2.2e-8, "name": "ResetClockPhase", "clock": "q0.01"}"#,
            r#"{"time": 2e-8, "name": "SetClockFrequency", "frequency": 1e6, "clock": "q0.01"},
               {"time": 2.2e-8, "name": "SetClockFrequency", "frequency": 2e6, "clock": "q0.01"}"#,
            // An acquisition while a pulse's phase shift is in effect.
            r#"{"time": 0, "name": "SquarePulse", "amplitude": 0.25, "duration": 8e-8, "phase": 90, "port": "q0:mw", "clock": "q0.01"},
               {"time": 8e-8, "name": "IQIntegration", "duration": 3e-7, "acq_label": "m0", "port": "q0:mw", "clock": "q0.01"}"#,
            // Weights for one path only.
            r#"{"time": 0, "name": "IQIntegration", "weights_a": [0.5, 0.5], "acq_label": "m0", "port": "q0:mw", "clock": "q0.01"}"#,
            // A time off the grid.
            r#"{"time": 1.5e-9, "name": "GaussPulse", "amplitude": 0.5, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"}"#,
            r#"{"time": 0, "name": "GaussPulse", "amplitude": 0.5, "duration": 2.05e-8, "port": "q0:mw", "clock": "q0.01"}"#,
        ];
        for case in cases {
            let error = get_test_operations(case).unwrap_err();

            assert_eq!(
                error.kind,
                ErrorKind::InvalidInput,
                "{case}: {}",
                error.message
            );
        }
    }

    #[test]
    fn a_long_ramp_that_leaves_less_than_a_part_can_be_is_invalid_input() {
        let ramp = |duration: &str| {
            format!(
                r#"{{"time": 2e-8, "name": "RampPulse", "amplitude": 0.5, "duration": {duration},
                    "port": "q0:mw", "clock": "q0.01"}}, {{"time": 1e-5, "name": "IdlePulse", "duration": 4e-9}}"#
            )
        };

        let error = get_test_operations(&ramp("2.001e-6")).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput);
        let message = error.to_string();
        assert!(
            message.contains(
                "a ramp of 2001 ns is played in parts of 2000 ns, and 1 ns would be \
                 left for its last part; a part lasts 4 ns or more. Make the ramp 1 ns shorter, \
                 or 3 ns longer"
            ),
            "{message}"
        );
        assert!(get_test_operations(&ramp("2.004e-6")).is_ok());
        assert!(get_test_operations(&ramp("4e-6")).is_ok());
    }

    #[test]
    fn a_long_ramp_is_a_loop_of_parts_and_what_is_left() {
        let ramp = |duration: &str, extra: &str| {
            format!(
                r#"{{"time": 2e-8, "name": "RampPulse", "amplitude": -0.5, "duration": {duration}{extra},
                    "port": "q0:mw", "clock": "q0.01"}}"#
            )
        };
        let end = r#"{"time": 1e-5, "name": "IdlePulse", "duration": 4e-9}"#;

        let short = get_test_operations(&format!("{}, {end}", ramp("2e-6", ""))).unwrap();
        let long = get_test_operations(&format!("{}, {end}", ramp("5e-6", ""))).unwrap();
        let turned =
            get_test_operations(&format!("{}, {end}", ramp("4e-6", r#", "phase": 90"#))).unwrap();

        let kinds = |operations: &[Operation]| -> Vec<(i64, String)> {
            let summary = summarize(operations);
            summary[2..summary.len() - 1]
                .iter()
                .filter(|(time, _)| *time > 0)
                .cloned()
                .collect()
        };
        let word = |time: i64, kind: &str| (time, kind.to_owned());
        assert_eq!(kinds(&short), [word(24, "pulse 2000")]);
        // Two fifths of -0.5 a part, of the 2^31 that is 1, wrapped around.
        assert_eq!(
            kinds(&long),
            [
                word(24, "assign 0"),
                word(24, "repeat 2"),
                word(24, "variable offset"),
                word(24, "pulse 2000"),
                word(2024, "clear offset"),
                word(2024, "add 3865470566"),
                word(2024, "end repeat"),
                word(4024, "variable offset"),
                word(4024, "pulse 1000"),
                word(5024, "offset 0 0"),
                word(5024, "update"),
            ]
        );
        // A ramp of a whole number of parts has the last of them left.
        let turned = kinds(&turned);
        assert_eq!(turned[0], word(24, "shift 90"));
        assert_eq!(turned[2], word(24, "repeat 1"));
        assert_eq!(
            turned[8..],
            [
                word(2024, "variable offset"),
                word(2024, "pulse 2000"),
                word(4024, "offset 0 0"),
                word(4024, "shift -90"),
                word(4024, "update"),
            ]
        );
    }

    #[test]
    fn a_register_holds_an_amplitude_in_32_bits() {
        assert_eq!(get_register_amplitude(0.0), 0);
        assert_eq!(get_register_amplitude(0.2), 429_496_730);
        assert_eq!(get_register_amplitude(1.0), 2_147_483_647);
        assert_eq!(get_register_amplitude(-1.0), 2_147_483_648);
        assert_eq!(get_register_amplitude(-0.2), 3_865_470_566);
    }

    #[test]
    fn what_is_not_implemented_is_unsupported() {
        let cases = [
            // Something else during a ramp that is played in parts.
            r#"{"time": 0, "name": "RampPulse", "amplitude": 0.5, "duration": 4.1e-6, "port": "q0:mw", "clock": "q0.01"},
               {"time": 2e-6, "name": "ShiftClockPhase", "phase_shift": 90, "clock": "q0.01"}"#,
            r#"{"time": 1e-6, "name": "IQIntegration", "duration": 3e-7, "acq_label": "m0", "port": "q0:mw", "clock": "q0.01"},
               {"time": 0, "name": "RampPulse", "amplitude": 0.5, "duration": 4.1e-6, "port": "q0:mw", "clock": "q0.01"}"#,
            // A phase shifted as the ramp starts, and listed after it.
            r#"{"time": 0, "name": "RampPulse", "amplitude": 0.5, "duration": 4.1e-6, "port": "q0:mw", "clock": "q0.01"},
               {"time": 0, "name": "ShiftClockPhase", "phase_shift": 90, "clock": "q0.01"}"#,
        ];
        for case in cases {
            let error = get_test_operations(case).unwrap_err();

            assert_eq!(
                error.kind,
                ErrorKind::Unsupported,
                "{case}: {}",
                error.message
            );
        }
    }

    #[test]
    fn pulses_that_touch_do_not_overlap() {
        let operations = get_test_operations(
            r#"{"time": 0, "name": "GaussPulse", "amplitude": 0.5, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"},
               {"time": 2e-8, "name": "RampPulse", "amplitude": 0.5, "duration": 2e-6, "port": "q0:mw", "clock": "q0.01"}"#,
        );

        assert!(operations.is_ok(), "{operations:?}");
    }
}
