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

//! The operations of one sequencer, in the order and at the times it runs them.
//!
//! The passes are qblox-scheduler's, in its order, so that the programs come out the same:
//! the schedule is repeated in a loop that resets the clock's phase and idles 4 ns, long
//! square pulses become offsets, pulses with a phase are wrapped in phase shifts, and every
//! parameter that needs it gets an instruction that makes it take effect.

mod flow;
mod parameters;
mod pulses;

use crate::error::{Error, ErrorKind, Result};
use crate::schedule::{
    BASEBAND_CLOCK, Complex64, DIGITAL_CLOCK, PulseOperation, TimeRef, TimeSource, TimedOperation,
    TimedSchedule, TriggerOperator, get_duration,
};

use self::flow::{ScheduleLevel, get_conditional, get_loop, place_resets};
use self::parameters::{
    check_time_between_nco_updates, combine_phase_shifts, insert_parameter_updates,
    wrap_pulses_with_phase_shifts,
};
pub use self::pulses::get_pulse_samples;
use self::pulses::{convert_timed, get_pulse_shape, get_stacked_pulses};
use super::crosstalk::Crosstalk;
use super::feedback::Feedback;
use super::instructions::{AcquisitionProtocol, CountThreshold};
use super::stepped::Step;
use super::time::to_grid_time;
use super::waveforms::Shape;

/// Nanoseconds from the start of a repetition, where the phase of each oscillator is zero, to the
/// start of the schedule.
pub const SCHEDULE_START: i64 = 4;
/// The factor of a pulse that is played with the amplitude it has.
const UNIT_FACTOR: Complex64 = Complex64::new(1.0, 0.0);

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
    let mut level = ScheduleLevel {
        operations: begin_repetition(schedule.repetitions, clock),
        ..ScheduleLevel::default()
    };
    // Where the counts of triggers are set back, which is before what else is at that time.
    let resets_at = level.operations.len();
    // What this port and clock play, with what compensates the crosstalk of others.
    let listed = crosstalk.get_operations(&schedule.operations, port, clock);
    add_listed_operations(&mut level, &listed, port, clock, feedback)?;
    // The conditionals join what a loop or a ramp is checked against only here, after those
    // of the schedule, so that the error names what is listed there first.
    level.add_conditionals_to_blocks();
    add_latch_resets(&mut level, resets_at, schedule, port, clock, feedback)?;
    level.check_conditionals_are_alone(port, clock, "")?;
    level.blocks.check_are_alone(port, clock, "")?;

    let mut operations = level.operations;
    operations.push(Operation {
        time: get_repetition_duration(schedule)?,
        kind: OperationKind::LoopEnd,
    });
    let operations = sort_operations(operations);
    apply_last_passes(operations, port, clock)
}

/// The start of the loop that repeats the schedule, and what resets the clock's phase or, on
/// the baseband, idles at its start.
fn begin_repetition(repetitions: u32, clock: &str) -> Vec<Operation> {
    let mut operations = vec![Operation {
        time: 0,
        kind: OperationKind::LoopBegin { repetitions },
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
    operations
}

/// Adds what the operations of the schedule are on the port and clock. Each comes with its
/// position in the schedule and the factor its pulse is scaled by.
fn add_listed_operations(
    level: &mut ScheduleLevel,
    listed: &[(usize, TimedOperation, Complex64)],
    port: &str,
    clock: &str,
    feedback: &Feedback,
) -> Result<()> {
    let is_stacked = add_stacked_pulses(level, listed, port, clock)?;
    for (index, timed, factor) in listed {
        let (index, factor) = (*index, *factor);
        let name = format!("operation {index}");
        match &timed.operation {
            PulseOperation::LoopOperation { .. } => {
                let (start, end, converted) = get_loop(timed, &name, port, clock, feedback)?;
                level.add_loop(index, start, end, converted);
            }
            PulseOperation::ConditionalOperation { .. } => {
                let conditional = get_conditional(timed, index, &name, port, clock, feedback)?;
                if let Some((start, end, converted)) = conditional {
                    level.add_conditional(index, start, end, converted);
                }
            }
            // A pulse that overlaps others was converted with them.
            operation if is_stacked && get_pulse_shape(operation, port, clock)?.is_some() => {}
            _ => {
                let (start, duration, converted) =
                    convert_timed(timed, &name, port, clock, factor)?;
                level.add_operations(index, start, duration, converted);
            }
        }
    }
    Ok(())
}

/// Adds the pulses of the schedule that overlap, added to one another, and says whether any
/// do. Those of a conditional or a loop are added among themselves, where it is converted.
fn add_stacked_pulses(
    level: &mut ScheduleLevel,
    listed: &[(usize, TimedOperation, Complex64)],
    port: &str,
    clock: &str,
) -> Result<bool> {
    // `&TimedOperation`: what is stacked is borrowed from `listed`, not copied.
    let mut outside: Vec<(usize, String, &TimedOperation, Complex64)> = Vec::new();
    for (index, timed, factor) in listed {
        let is_of_others = matches!(
            timed.operation,
            PulseOperation::ConditionalOperation { .. } | PulseOperation::LoopOperation { .. }
        );
        if !is_of_others {
            outside.push((*index, format!("operation {index}"), timed, *factor));
        }
    }
    let Some(stacked) = get_stacked_pulses(&outside, port, clock)? else {
        return Ok(false);
    };
    level.add_stacked(stacked);
    Ok(true)
}

/// Puts the resets of the feedback latches in the repetition, where they fit.
fn add_latch_resets(
    level: &mut ScheduleLevel,
    position: usize,
    schedule: &TimedSchedule,
    port: &str,
    clock: &str,
    feedback: &Feedback,
) -> Result<()> {
    let resets = place_resets(
        feedback.get_latch_resets(port, clock, ""),
        level,
        get_repetition_duration(schedule)?,
    )?;
    level.insert_latch_resets(position, resets);
    Ok(())
}

/// qblox-scheduler's passes over the sorted operations, which shift phases around pulses and
/// make parameters take effect.
fn apply_last_passes(
    mut operations: Vec<Operation>,
    port: &str,
    clock: &str,
) -> Result<Vec<Operation>> {
    check_markers_are_apart(&operations, port)?;
    wrap_pulses_with_phase_shifts(&mut operations)?;
    let mut operations = combine_phase_shifts(operations);
    check_time_between_nco_updates(&operations, clock)?;
    insert_parameter_updates(&mut operations)?;
    Ok(operations)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::qblox::compile::feedback::get_feedback;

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
