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

//! The phase and frequency of clocks, and delays and synchronization, as operations of a
//! schedule.

use std::ffi::c_char;

use qrace_control::schedule::{DeferredOperation, PulseOperation};

use super::{QraceControlOperation, get_string, get_terms, get_value, make};
use crate::error::QraceControlStatus;

/// Makes a shift of the phase of a clock.
///
/// # Safety
///
/// `clock` must be a zero-terminated string, and `operation` point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_shift_clock_phase(
    phase_shift: f64,
    clock: *const c_char,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let clock = get_string(clock, "clock")?;
            Ok(PulseOperation::ShiftClockPhase { phase_shift, clock }.into())
        })
    }
}

/// Makes a setting of the phase of a clock, whatever it was shifted by before.
///
/// # Safety
///
/// As for `qrace_control_operation_shift_clock_phase`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_set_clock_phase(
    phase: f64,
    clock: *const c_char,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let clock = get_string(clock, "clock")?;
            Ok(PulseOperation::SetClockPhase { phase, clock }.into())
        })
    }
}

/// Makes a wait of `duration` seconds and of each of the `count` stretches times its factor,
/// which compiling for a device solves.
///
/// # Safety
///
/// `names` and `factors` must be null or point to `count` of them, the names zero-terminated
/// strings, and `operation` point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_stretch_delay(
    duration: f64,
    names: *const *const c_char,
    factors: *const f64,
    count: usize,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let stretches = get_terms(names, factors, count, "stretches")?;
            Ok(DeferredOperation::StretchDelay {
                duration,
                stretches,
            }
            .into())
        })
    }
}

/// Makes a point where lines meet, which the lines with a stretch end at.
///
/// # Safety
///
/// `operation` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_synchronize(
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe { make(operation, || Ok(DeferredOperation::Synchronize {}.into())) }
}

/// Makes a reading of the phase a clock has by then, under a name.
///
/// # Safety
///
/// `clock` and `reading` must be zero-terminated strings, and `operation` point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_read_clock_phase(
    clock: *const c_char,
    reading: *const c_char,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let clock = get_string(clock, "clock")?;
            let reading = get_string(reading, "reading")?;
            Ok(DeferredOperation::ReadClockPhase { clock, reading }.into())
        })
    }
}

/// Makes a shift of the phase of a clock by `phase_shift` degrees and by each of the `count`
/// readings times its factor.
///
/// # Safety
///
/// `clock` must be a zero-terminated string, `names` and `factors` null or point to `count` of
/// them, the names zero-terminated strings, and `operation` point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_shift_clock_phase_by_readings(
    phase_shift: f64,
    clock: *const c_char,
    names: *const *const c_char,
    factors: *const f64,
    count: usize,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let clock = get_string(clock, "clock")?;
            let readings = get_terms(names, factors, count, "readings")?;
            Ok(DeferredOperation::ShiftClockPhaseByReadings {
                clock,
                phase_shift,
                readings,
            }
            .into())
        })
    }
}

/// Makes a setting of the phase of a clock to `phase` degrees and each of the `count`
/// readings times its factor.
///
/// # Safety
///
/// As for `qrace_control_operation_shift_clock_phase_by_readings`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_set_clock_phase_by_readings(
    phase: f64,
    clock: *const c_char,
    names: *const *const c_char,
    factors: *const f64,
    count: usize,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let clock = get_string(clock, "clock")?;
            let readings = get_terms(names, factors, count, "readings")?;
            Ok(DeferredOperation::SetClockPhaseByReadings {
                clock,
                phase,
                readings,
            }
            .into())
        })
    }
}

/// Makes a reset of the phase of a clock to 0.
///
/// # Safety
///
/// As for `qrace_control_operation_shift_clock_phase`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_reset_clock_phase(
    clock: *const c_char,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let clock = get_string(clock, "clock")?;
            Ok(PulseOperation::ResetClockPhase { clock }.into())
        })
    }
}

/// Makes a setting of the frequency of a clock; a null `frequency` returns it to its own.
///
/// # Safety
///
/// As for `qrace_control_operation_shift_clock_phase`, and `frequency` must be null or point to a double.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_set_clock_frequency(
    clock: *const c_char,
    frequency: *const f64,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let clock = get_string(clock, "clock")?;
            let frequency = get_value(frequency);
            Ok(PulseOperation::SetClockFrequency { clock, frequency }.into())
        })
    }
}
