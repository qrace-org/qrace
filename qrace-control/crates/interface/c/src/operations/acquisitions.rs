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

//! Acquisitions, as operations of a schedule.

use std::ffi::c_char;

use qrace_control::Result;
use qrace_control::schedule::{DIGITAL_CLOCK, PulseOperation, TimeSource, TriggerCondition};

use super::{
    QraceControlOperation, get_clock, get_optional, get_string, get_time_ref, get_value,
    get_variant, make,
};
use crate::error::QraceControlStatus;
use crate::text::get_array;

/// Makes an integration of the input against weights: real ones for each path, spread evenly
/// over `duration`, or a square window if they are null. A null `duration` is a nanosecond per
/// weight. Its repetitions are averaged unless `average_segment_repetitions` points to false.
///
/// # Safety
///
/// `port`, `clock` and `acq_label` must be zero-terminated strings; `duration` and
/// `average_segment_repetitions` null or point to a value; `weights_a` and `weights_b` null or
/// point to `weights_count` doubles each; `operation` as for `qrace_control_operation_square_pulse`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_iq_integration(
    port: *const c_char,
    clock: *const c_char,
    duration: *const f64,
    acq_label: *const c_char,
    weights_a: *const f64,
    weights_b: *const f64,
    weights_count: usize,
    average_segment_repetitions: *const bool,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::IqIntegration {
                port: get_string(port, "port")?,
                clock: get_string(clock, "clock")?,
                duration: get_value(duration),
                acq_label: get_string(acq_label, "acq_label")?,
                weights_a: get_weights(weights_a, weights_count, "weights_a")?,
                weights_b: get_weights(weights_b, weights_count, "weights_b")?,
                average_segment_repetitions: get_value(average_segment_repetitions).unwrap_or(true),
            }
            .into())
        })
    }
}

/// Makes an integration of the input whose result, rotated by `acq_rotation` degrees, is
/// compared with `acq_threshold`. `feedback_trigger_label` is the name the result is sent under
/// to a conditional operation, or null.
///
/// # Safety
///
/// As for `qrace_control_operation_iq_integration`, and `feedback_trigger_label` must be null or a
/// zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_thresholded_iq_integration(
    port: *const c_char,
    clock: *const c_char,
    duration: f64,
    acq_label: *const c_char,
    acq_rotation: f64,
    acq_threshold: f64,
    average_segment_repetitions: *const bool,
    feedback_trigger_label: *const c_char,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::ThresholdedIqIntegration {
                port: get_string(port, "port")?,
                clock: get_string(clock, "clock")?,
                duration,
                acq_label: get_string(acq_label, "acq_label")?,
                acq_rotation,
                acq_threshold,
                average_segment_repetitions: get_value(average_segment_repetitions).unwrap_or(true),
                feedback_trigger_label: get_optional(
                    feedback_trigger_label,
                    "feedback_trigger_label",
                )?,
            }
            .into())
        })
    }
}

/// Makes a recording of the raw input.
///
/// # Safety
///
/// As for `qrace_control_operation_iq_integration`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_trace(
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    acq_label: *const c_char,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::Trace {
                duration,
                port: get_string(port, "port")?,
                clock: get_string(clock, "clock")?,
                acq_label: get_string(acq_label, "acq_label")?,
            }
            .into())
        })
    }
}

/// Makes a count of the triggers on an input. The window opens `fine_start_delay` seconds after
/// the operation starts and closes `fine_end_delay` seconds after it ends, finer than a
/// nanosecond.
///
/// # Safety
///
/// As for `qrace_control_operation_iq_integration`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_trigger_count(
    port: *const c_char,
    clock: *const c_char,
    duration: f64,
    acq_label: *const c_char,
    average_segment_repetitions: *const bool,
    fine_start_delay: f64,
    fine_end_delay: f64,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::TriggerCount {
                port: get_string(port, "port")?,
                clock: get_string(clock, "clock")?,
                duration,
                acq_label: get_string(acq_label, "acq_label")?,
                average_segment_repetitions: get_value(average_segment_repetitions).unwrap_or(true),
                fine_start_delay,
                fine_end_delay,
            }
            .into())
        })
    }
}

/// Makes a count of the triggers on an input that keeps how many repetitions had each count.
///
/// # Safety
///
/// As for `qrace_control_operation_iq_integration`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_trigger_count_distribution(
    port: *const c_char,
    clock: *const c_char,
    duration: f64,
    acq_label: *const c_char,
    fine_start_delay: f64,
    fine_end_delay: f64,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::TriggerCountDistribution {
                port: get_string(port, "port")?,
                clock: get_string(clock, "clock")?,
                duration,
                acq_label: get_string(acq_label, "acq_label")?,
                fine_start_delay,
                fine_end_delay,
            }
            .into())
        })
    }
}

/// Makes a count of the triggers on an input compared with `threshold`: 1 for the counts
/// `feedback_trigger_condition`, an `QraceControlTriggerCondition`, names.
///
/// # Safety
///
/// As for `qrace_control_operation_thresholded_iq_integration`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_thresholded_trigger_count(
    port: *const c_char,
    clock: *const c_char,
    duration: f64,
    threshold: u32,
    feedback_trigger_condition: u32,
    acq_label: *const c_char,
    average_segment_repetitions: *const bool,
    feedback_trigger_label: *const c_char,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    let conditions = [
        TriggerCondition::LessThan,
        TriggerCondition::GreaterThanEqualTo,
    ];
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let condition = get_variant(
                feedback_trigger_condition,
                "feedback_trigger_condition",
                &conditions,
            )?;
            Ok(PulseOperation::ThresholdedTriggerCount {
                port: get_string(port, "port")?,
                clock: get_string(clock, "clock")?,
                duration,
                threshold,
                feedback_trigger_condition: condition.unwrap_or_default(),
                acq_label: get_string(acq_label, "acq_label")?,
                average_segment_repetitions: get_value(average_segment_repetitions).unwrap_or(true),
                feedback_trigger_label: get_optional(
                    feedback_trigger_label,
                    "feedback_trigger_label",
                )?,
            }
            .into())
        })
    }
}

/// Makes a record of the time of one trigger on an input: the one `time_source`, an
/// `QraceControlTimeSource`, names, counted from what `time_ref`, an `QraceControlTimeRef`, names. A null clock is
/// `digital`, as for each operation on a digital port. `time_ref_port` is the port whose first
/// trigger the time is counted from with `QRACE_CONTROL_TIME_REF_PORT`, and null otherwise.
///
/// # Safety
///
/// As for `qrace_control_operation_thresholded_iq_integration`; `time_ref_port` null or a zero-terminated
/// string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_timetag(
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    acq_label: *const c_char,
    average_segment_repetitions: *const bool,
    time_source: u32,
    time_ref: u32,
    time_ref_port: *const c_char,
    fine_start_delay: f64,
    fine_end_delay: f64,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    let sources = [TimeSource::First, TimeSource::Second, TimeSource::Last];
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::Timetag {
                duration,
                port: get_string(port, "port")?,
                clock: get_clock(clock, DIGITAL_CLOCK)?,
                acq_label: get_string(acq_label, "acq_label")?,
                average_segment_repetitions: get_value(average_segment_repetitions).unwrap_or(true),
                time_source: get_variant(time_source, "time_source", &sources)?.unwrap_or_default(),
                time_ref: get_time_ref(time_ref)?,
                time_ref_port: get_optional(time_ref_port, "time_ref_port")?,
                fine_start_delay,
                fine_end_delay,
            }
            .into())
        })
    }
}

/// Makes a record of the times of all the triggers on an input, as `qrace_control_operation_timetag`
/// counts them.
///
/// # Safety
///
/// As for `qrace_control_operation_timetag`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_timetag_trace(
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    acq_label: *const c_char,
    time_ref: u32,
    time_ref_port: *const c_char,
    fine_start_delay: f64,
    fine_end_delay: f64,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::TimetagTrace {
                duration,
                port: get_string(port, "port")?,
                clock: get_clock(clock, DIGITAL_CLOCK)?,
                acq_label: get_string(acq_label, "acq_label")?,
                time_ref: get_time_ref(time_ref)?,
                time_ref_port: get_optional(time_ref_port, "time_ref_port")?,
                fine_start_delay,
                fine_end_delay,
            }
            .into())
        })
    }
}

/// Makes the mark of the instant that time tags with `QRACE_CONTROL_TIME_REF_TIMESTAMP` are counted from.
///
/// # Safety
///
/// As for `qrace_control_operation_square_pulse`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_timestamp(
    port: *const c_char,
    clock: *const c_char,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::Timestamp {
                port: get_string(port, "port")?,
                clock: get_clock(clock, DIGITAL_CLOCK)?,
            }
            .into())
        })
    }
}

/// The weights of one path, copied, or none if the pointer is null.
///
/// # Safety
///
/// `weights` must be null or point to `count` doubles.
unsafe fn get_weights(weights: *const f64, count: usize, name: &str) -> Result<Option<Vec<f64>>> {
    if weights.is_null() {
        return Ok(None);
    }
    // SAFETY: as the caller guarantees.
    let weights = unsafe { get_array(weights, count, name) }?;
    Ok(Some(weights.to_vec()))
}
