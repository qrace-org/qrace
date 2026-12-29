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

//! Pulses, and the offsets and markers an output plays, as operations of a schedule.

use std::ffi::c_char;

use qrace_control::schedule::{BASEBAND_CLOCK, DIGITAL_CLOCK, Interpolation, PulseOperation};

use super::{
    QraceControlComplex, QraceControlOperation, get_clock, get_complex, get_string, get_value,
    get_variant, make,
};
use crate::error::QraceControlStatus;
use crate::text::get_array;

/// Makes nothing, for `duration` seconds.
///
/// # Safety
///
/// `operation` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_idle_pulse(
    duration: f64,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::IdlePulse { duration }.into())
        })
    }
}

/// Makes a pulse of a constant amplitude. A null `clock` is `cl0.baseband`, as for each pulse
/// that has a default clock.
///
/// # Safety
///
/// `port` must be a zero-terminated string, `clock` null or one, and `operation` point to memory
/// a pointer can be written to. Each function that makes a pulse-level operation takes its strings
/// so.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_square_pulse(
    amplitude: QraceControlComplex,
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    phase: f64,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::SquarePulse {
                amplitude: get_complex(amplitude),
                duration,
                port: get_string(port, "port")?,
                clock: get_clock(clock, BASEBAND_CLOCK)?,
                phase,
            }
            .into())
        })
    }
}

/// Makes a Gaussian with its derivative on the other quadrature. `sigma` is an eighth of the
/// duration if it is null. The clock is not optional.
///
/// # Safety
///
/// As for `qrace_control_operation_square_pulse`, and `sigma` must be null or point to a double.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_drag_pulse(
    amplitude: f64,
    beta: f64,
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    sigma: *const f64,
    phase: f64,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::DragPulse {
                amplitude,
                beta,
                duration,
                port: get_string(port, "port")?,
                clock: get_string(clock, "clock")?,
                sigma: get_value(sigma),
                phase,
            }
            .into())
        })
    }
}

/// Makes a Gaussian. `sigma` is an eighth of the duration if it is null.
///
/// # Safety
///
/// As for `qrace_control_operation_drag_pulse`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_gauss_pulse(
    amplitude: f64,
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    sigma: *const f64,
    phase: f64,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::GaussPulse {
                amplitude,
                duration,
                port: get_string(port, "port")?,
                clock: get_clock(clock, BASEBAND_CLOCK)?,
                sigma: get_value(sigma),
                phase,
            }
            .into())
        })
    }
}

/// Makes a line from zero to the amplitude.
///
/// # Safety
///
/// As for `qrace_control_operation_square_pulse`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_ramp_pulse(
    amplitude: f64,
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    phase: f64,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::RampPulse {
                amplitude,
                duration,
                port: get_string(port, "port")?,
                clock: get_clock(clock, BASEBAND_CLOCK)?,
                phase,
            }
            .into())
        })
    }
}

/// Makes a square with Hann-shaped edges.
///
/// # Safety
///
/// As for `qrace_control_operation_square_pulse`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_soft_square_pulse(
    amplitude: f64,
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    phase: f64,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::SoftSquarePulse {
                amplitude,
                duration,
                port: get_string(port, "port")?,
                clock: get_clock(clock, BASEBAND_CLOCK)?,
                phase,
            }
            .into())
        })
    }
}

/// Makes a pulse of `count` samples, each at its time in `t_samples` from the start of the
/// pulse, interpolated onto the instrument's time grid as `interpolation`, an
/// `QraceControlInterpolation`, says. `amplitude` scales them; null is 1.
///
/// # Safety
///
/// `samples` and `t_samples` must point to `count` values each; `amplitude` be null or point to
/// a complex number; the rest as for `qrace_control_operation_square_pulse`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_numerical_pulse(
    samples: *const QraceControlComplex,
    t_samples: *const f64,
    count: usize,
    port: *const c_char,
    clock: *const c_char,
    amplitude: *const QraceControlComplex,
    interpolation: u32,
    phase: f64,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    use Interpolation::*;
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let samples = get_array(samples, count, "samples")?;
            let interpolations = [Linear, Nearest, Zero, Slinear, Quadratic, Cubic];
            let unscaled = QraceControlComplex { re: 1.0, im: 0.0 };
            let scale = get_value(amplitude).unwrap_or(unscaled);
            Ok(PulseOperation::NumericalPulse {
                samples: samples.iter().copied().map(get_complex).collect(),
                t_samples: get_array(t_samples, count, "t_samples")?.to_vec(),
                port: get_string(port, "port")?,
                clock: get_clock(clock, BASEBAND_CLOCK)?,
                amplitude: get_complex(scale),
                interpolation: get_variant(interpolation, "interpolation", &interpolations)?
                    .unwrap_or_default(),
                phase,
            }
            .into())
        })
    }
}

/// Makes a constant output level, which holds until it is set again.
///
/// # Safety
///
/// As for `qrace_control_operation_square_pulse`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_voltage_offset(
    offset_path_i: f64,
    offset_path_q: f64,
    port: *const c_char,
    clock: *const c_char,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::VoltageOffset {
                offset_path_i,
                offset_path_q,
                port: get_string(port, "port")?,
                clock: get_clock(clock, BASEBAND_CLOCK)?,
            }
            .into())
        })
    }
}

/// Makes a digital output high for a while.
///
/// # Safety
///
/// As for `qrace_control_operation_square_pulse`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_marker_pulse(
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    fine_start_delay: f64,
    fine_end_delay: f64,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::MarkerPulse {
                duration,
                port: get_string(port, "port")?,
                clock: get_clock(clock, DIGITAL_CLOCK)?,
                fine_start_delay,
                fine_end_delay,
            }
            .into())
        })
    }
}
