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

//! A schedule built from operations, one at a time.

use std::ffi::c_char;
use std::panic::AssertUnwindSafe;

use qrace_control::Result;
use qrace_control::schedule::{Schedulable, Schedule, TimingConstraint};

use super::documents::{QraceControlSchedule, free, get, put};
use super::error::{QraceControlStatus, run};
use super::operations::{
    QraceControlOperation, QraceControlPlacement, QraceControlTimingConstraint, REFERENCE_POINTS,
    get_invalid, get_optional, get_string, get_variant,
};
use super::text::{get_array, get_null_error};

/// A schedule being built: operations are added to it one by one.
pub struct QraceControlScheduleBuilder(pub(crate) Schedule);

/// Starts a schedule called `name`, which may be null for none, run `repetitions` times.
///
/// On success `*builder` is a handle to free with `qrace_control_schedule_builder_free`; on failure it is
/// null.
///
/// # Safety
///
/// `name` must be null or a zero-terminated string, and `builder` point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_schedule_builder_new(
    name: *const c_char,
    repetitions: u32,
    builder: *mut *mut QraceControlScheduleBuilder,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(builder, "builder", || {
            let name = get_optional(name, "name")?.unwrap_or_default();
            let schedule = Schedule::new(&name, repetitions);
            schedule.check()?;
            Ok(QraceControlScheduleBuilder(schedule))
        })
    }
}

/// Gives a clock the frequency the schedule runs it at, in hertz, in place of the device
/// configuration's.
///
/// # Safety
///
/// `builder` must be a handle of a builder that nothing else is using, and `clock` a
/// zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_schedule_builder_set_clock(
    builder: *mut QraceControlScheduleBuilder,
    clock: *const c_char,
    frequency: f64,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        change(builder, |schedule| {
            let clock = get_string(clock, "clock")?;
            if clock.is_empty() || !frequency.is_finite() {
                return Err(get_invalid(format!(
                    "the clock '{clock}' is at {frequency} Hz; a clock has a name and a frequency"
                )));
            }
            schedule.clocks.insert(clock, frequency);
            Ok(())
        })
    }
}

/// Gives the schedule a length, in seconds: its operations end within it, and what follows it
/// waits for all of it.
///
/// # Safety
///
/// `builder` must be a handle of a builder that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_schedule_builder_set_duration(
    builder: *mut QraceControlScheduleBuilder,
    duration: f64,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        change(builder, |schedule| {
            let mut changed = schedule.clone();
            changed.duration = Some(duration);
            changed.check()?;
            *schedule = changed;
            Ok(())
        })
    }
}

/// Adds an operation where `placement` says, or, if it is null, where the one before it ends.
/// `constraints` are more places it may go. The operation is copied. The placement is checked
/// here: a label another operation has is `QRACE_CONTROL_INVALID_INPUT`. That each label it is placed
/// against is one an operation has is checked when the schedule is built.
///
/// # Safety
///
/// `builder` must be a handle of a builder that nothing else is using, `operation` a handle of an
/// operation, `placement` null or point to a placement, and `constraints` null or point to
/// `constraint_count` constraints, whose strings are null or zero-terminated.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_schedule_builder_add(
    builder: *mut QraceControlScheduleBuilder,
    operation: *const QraceControlOperation,
    placement: *const QraceControlPlacement,
    constraints: *const QraceControlTimingConstraint,
    constraint_count: usize,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        change(builder, |schedule| {
            let mut schedulable = Schedulable::new(get(operation, "operation")?.0.clone());
            if let Some(placement) = placement.as_ref() {
                place(&mut schedulable, placement)?;
            }
            for constraint in get_array(constraints, constraint_count, "constraints")? {
                let constraint = read_constraint(constraint)?;
                schedulable.timing_constraints.push(constraint);
            }
            add_schedulable(schedule, schedulable)
        })
    }
}

/// Writes to `*schedule` the schedule of the operations added so far, checked. The builder is
/// left as it is, to add to and build again.
///
/// On success `*schedule` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
///
/// # Safety
///
/// `builder` must be a handle of a builder, and `schedule` point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_schedule_builder_build(
    builder: *const QraceControlScheduleBuilder,
    schedule: *mut *mut QraceControlSchedule,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(schedule, "schedule", || {
            let built = get(builder, "builder")?.0.clone();
            built.check()?;
            Ok(QraceControlSchedule(built))
        })
    }
}

/// Frees a builder. Passing null does nothing.
///
/// # Safety
///
/// `builder` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_schedule_builder_free(
    builder: *mut QraceControlScheduleBuilder,
) {
    // SAFETY: as the caller guarantees.
    unsafe { free(builder) }
}

/// Changes the schedule of a builder, which is left as it was if the change fails.
///
/// # Safety
///
/// `builder` must be null or a handle of a builder that nothing else is using.
unsafe fn change(
    builder: *mut QraceControlScheduleBuilder,
    action: impl FnOnce(&mut Schedule) -> Result<()>,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let builder = unsafe { builder.as_mut() }.ok_or_else(|| get_null_error("builder"))?;
        action(&mut builder.0)
    }))
}

/// Gives an operation the label and the place that `placement` says.
///
/// # Safety
///
/// The strings of `placement` must be null or zero-terminated.
unsafe fn place(schedulable: &mut Schedulable, placement: &QraceControlPlacement) -> Result<()> {
    // SAFETY: as the caller guarantees.
    schedulable.label = unsafe { get_optional(placement.label, "label") }?;
    schedulable.rel_time = placement.rel_time;
    // SAFETY: as the caller guarantees.
    schedulable.ref_op = unsafe { get_optional(placement.ref_op, "ref_op") }?;
    schedulable.ref_pt = get_variant(placement.ref_pt, "ref_pt", &REFERENCE_POINTS)?;
    schedulable.ref_pt_new = get_variant(placement.ref_pt_new, "ref_pt_new", &REFERENCE_POINTS)?;
    Ok(())
}

/// The constraint as the schedule keeps it.
///
/// # Safety
///
/// The string of `constraint` must be null or zero-terminated.
unsafe fn read_constraint(constraint: &QraceControlTimingConstraint) -> Result<TimingConstraint> {
    // SAFETY: as the caller guarantees.
    let ref_schedulable = unsafe { get_optional(constraint.ref_schedulable, "ref_schedulable") }?;
    Ok(TimingConstraint {
        rel_time: constraint.rel_time,
        ref_schedulable,
        ref_pt: get_variant(constraint.ref_pt, "ref_pt", &REFERENCE_POINTS)?,
        ref_pt_new: get_variant(constraint.ref_pt_new, "ref_pt_new", &REFERENCE_POINTS)?,
    })
}

/// Appends an operation to a schedule, refusing one that cannot be placed or whose label is
/// taken.
fn add_schedulable(schedule: &mut Schedule, schedulable: Schedulable) -> Result<()> {
    if let Err(fault) = schedulable.check() {
        return Err(get_invalid(format!("the operation {fault}")));
    }
    if let Some(label) = &schedulable.label
        && (schedule.operations.iter()).any(|other| other.label.as_ref() == Some(label))
    {
        return Err(get_invalid(format!(
            "an operation of the schedule has the label '{label}' already"
        )));
    }
    schedule.operations.push(schedulable);
    Ok(())
}
