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

//! Schedules over the C ABI.

use qrace_control::schedule::compile_to_device;

use crate::documents::{
    QraceControlDeviceConfig, QraceControlSchedule, QraceControlTimedSchedule, get, put,
};
use crate::error::QraceControlStatus;

/// Compiles a schedule of gates and pulse-level operations to a timed schedule, which
/// `qrace_control_qblox_compile` takes.
///
/// On success `*timed` is a handle to free with `qrace_control_timed_schedule_free`; on failure it is null.
///
/// # Safety
///
/// `schedule` and `device` must be handles of their types, and `timed` must point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_compile_to_device(
    schedule: *const QraceControlSchedule,
    device: *const QraceControlDeviceConfig,
    timed: *mut *mut QraceControlTimedSchedule,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(timed, "timed", || {
            let (schedule, device) = (get(schedule, "schedule")?, get(device, "device")?);
            let compiled = compile_to_device(&schedule.0, &device.0)?;
            Ok(QraceControlTimedSchedule(compiled))
        })
    }
}
