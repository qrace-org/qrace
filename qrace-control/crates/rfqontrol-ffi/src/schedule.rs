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

//! Schedules over the C ABI.

use std::ffi::c_char;

use rfqontrol::schedule::{QuantumDevice, Schedule, compile_to_device};

use crate::error::{RfqStatus, run};
use crate::text::{get_text, set_json};

/// Compiles a schedule of gates and pulse-level operations to a timed schedule.
///
/// `schedule_json` is a schedule: `name`, `repetitions`, `clocks` and `operations`.
/// `device_config` is the text of a qblox-scheduler device configuration file, JSON or YAML.
/// `*json` becomes the timed schedule, which `rfq_qblox_compile` takes. Free it with
/// `rfq_free_string`.
///
/// # Safety
///
/// `schedule_json` and `device_config` must be zero-terminated strings. `json` must point to
/// memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_compile_to_device(
    schedule_json: *const c_char,
    device_config: *const c_char,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(|| {
        // SAFETY: the caller guarantees both are zero-terminated strings.
        let (schedule, device) = unsafe {
            (
                get_text(schedule_json, "schedule_json")?,
                get_text(device_config, "device_config")?,
            )
        };
        let schedule = Schedule::from_json(schedule)?;
        let device = QuantumDevice::from_json_or_yaml(device)?;
        let timed = compile_to_device(&schedule, &device)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &timed) }
    })
}
