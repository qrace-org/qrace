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

//! qblox-scheduler's last passes: phase shifts around pulses that have a phase, and the
//! instructions that make a changed parameter take effect.

use qrace_control_error::{Error, ErrorKind, Result};

use super::super::program::MIN_TIME_BETWEEN_OPERATIONS;
use super::{Operation, OperationKind, SCHEDULE_START, is_parameter, is_real_time};

const MIN_TIME_BETWEEN_NCO_OPERATIONS: i64 = 4;

/// Shifts the clock's phase for the time of each pulse that has a phase.
pub(super) fn wrap_pulses_with_phase_shifts(operations: &mut Vec<Operation>) -> Result<()> {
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
        check_no_acquisition_during(&operations[index + 1..], start, end, phase)?;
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

/// Checks that nothing is acquired while a pulse with a phase plays: `after` are the
/// operations after the pulse.
fn check_no_acquisition_during(
    after: &[Operation],
    start: i64,
    end: i64,
    phase: f64,
) -> Result<()> {
    let acquires_during_pulse = after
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
    Ok(())
}

/// Adds up phase shifts that follow one another at the same time: one that steps takes in
/// those that do not.
pub(super) fn combine_phase_shifts(operations: Vec<Operation>) -> Vec<Operation> {
    let mut combined: Vec<Operation> = Vec::with_capacity(operations.len());
    for operation in operations {
        let is_taken_in = match combined.last_mut() {
            Some(last) if last.time == operation.time => {
                add_phase_shift(&mut last.kind, &operation.kind)
            }
            _ => false,
        };
        if !is_taken_in {
            combined.push(operation);
        }
    }
    combined
}

/// Adds the phase shift of `next` into `last`, the operation before it at the same time, and
/// says whether it did: not if one of the two is no phase shift, or if both step.
fn add_phase_shift(last: &mut OperationKind, next: &OperationKind) -> bool {
    match (&mut *last, next) {
        (
            OperationKind::ShiftPhase { degrees: total }
            | OperationKind::SteppedShiftPhase { degrees: total, .. },
            OperationKind::ShiftPhase { degrees },
        ) => {
            *total += degrees;
            true
        }
        (
            OperationKind::ShiftPhase { degrees: total },
            OperationKind::SteppedShiftPhase { slot, degrees },
        ) => {
            *last = OperationKind::SteppedShiftPhase {
                slot: *slot,
                degrees: *total + degrees,
            };
            true
        }
        _ => false,
    }
}

/// Checks that updates of the phase, and of the frequency, are far enough apart.
pub(super) fn check_time_between_nco_updates(operations: &[Operation], clock: &str) -> Result<()> {
    let mut last_frequency_update: Option<i64> = None;
    let mut last_phase_update: Option<i64> = None;
    for operation in operations {
        // `&mut`: which of the two times above the operation reads and writes.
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
pub(super) fn insert_parameter_updates(operations: &mut Vec<Operation>) -> Result<()> {
    let end_time = operations.last().map_or(0, |operation| operation.time);
    let mut index = 0;
    while index < operations.len() {
        if is_parameter(&operations[index].kind) {
            let time = operations[index].time;
            if let Some(end) = get_conditional_end(operations, index) {
                let after = time + MIN_TIME_BETWEEN_OPERATIONS;
                if after == end_time {
                    index = insert_update_at_start(operations, index)?;
                } else {
                    insert_parameter_update(operations, end + 1, after)?;
                }
            } else if time == end_time {
                // It takes effect at the start of the next repetition.
                index = insert_update_at_start(operations, index)?;
            } else {
                insert_parameter_update(operations, index, time)?;
            }
        }
        index += 1;
    }
    Ok(())
}

/// Adds the update for the parameter at `index` at the start of the repetition, and returns
/// where the parameter then is.
fn insert_update_at_start(operations: &mut Vec<Operation>, index: usize) -> Result<usize> {
    let time = operations[index].time;
    insert_parameter_update(operations, 0, 0)?;
    // What was inserted is before this operation.
    let mut index = index;
    while !is_parameter(&operations[index].kind) || operations[index].time != time {
        index += 1;
    }
    Ok(index)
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
        let is_end = matches!(
            operation.kind,
            OperationKind::RepeatEnd | OperationKind::LoopEnd
        );
        if operation.time != time || is_end {
            check_update_fits(operation, time)?;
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

/// Checks that there is time for an update at `time` before `next`, the first operation that
/// is later, or that ends a loop.
fn check_update_fits(next: &Operation, time: i64) -> Result<()> {
    if matches!(next.kind, OperationKind::RepeatEnd) && next.time == time {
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
    if next.time - time < MIN_TIME_BETWEEN_OPERATIONS {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "a parameter is set at {} ns and the next operation on the same port and \
                 clock is at {} ns; it must be at the same time or at least \
                 {MIN_TIME_BETWEEN_OPERATIONS} ns later",
                time - SCHEDULE_START,
                next.time - SCHEDULE_START
            ),
        ));
    }
    Ok(())
}
