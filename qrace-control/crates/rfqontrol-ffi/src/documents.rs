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

//! Reading and checking the documents that the compile functions take.
//!
//! Each function reads the text of a document, checks it and writes it back as the JSON the compile
//! functions take, so a wrapper can hold a document that has been checked and cannot be wrong.

use std::ffi::c_char;

use rfqontrol::qblox::HardwareConfig;
use rfqontrol::schedule::{QuantumDevice, Schedule, TimedSchedule};

use crate::error::{RfqStatus, run};
use crate::text::{get_text, set_json};

/// Reads the text of a qblox-scheduler hardware configuration, JSON or YAML, and writes it to
/// `*json` as the JSON `rfq_qblox_compile` and `rfq_compile` take. A configuration that has an
/// attribute it should not, or one of the wrong type, is refused. Free `*json` with
/// `rfq_free_string`.
///
/// # Safety
///
/// `text` must be a zero-terminated string. `json` must point to memory a pointer can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_read_hardware_config(
    text: *const c_char,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(|| {
        // SAFETY: the caller guarantees `text` is a zero-terminated string.
        let text = unsafe { get_text(text, "text") }?;
        let config = HardwareConfig::from_json_or_yaml(text)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &config) }
    })
}

/// Reads the text of a qblox-scheduler device configuration, as `rfq_read_hardware_config` reads
/// a hardware configuration. Its JSON is what `rfq_compile_to_device` and `rfq_compile` take.
///
/// # Safety
///
/// `text` must be a zero-terminated string. `json` must point to memory a pointer can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_read_device_config(
    text: *const c_char,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(|| {
        // SAFETY: the caller guarantees `text` is a zero-terminated string.
        let text = unsafe { get_text(text, "text") }?;
        let device = QuantumDevice::from_json_or_yaml(text)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &device) }
    })
}

/// Reads the JSON of a schedule of gates and pulse-level operations, and writes it to `*json` as
/// the JSON `rfq_compile_to_device` takes.
///
/// # Safety
///
/// `text` must be a zero-terminated string. `json` must point to memory a pointer can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_read_schedule(
    text: *const c_char,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(|| {
        // SAFETY: the caller guarantees `text` is a zero-terminated string.
        let text = unsafe { get_text(text, "text") }?;
        let schedule = Schedule::from_json(text)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &schedule) }
    })
}

/// Reads the JSON of a timed schedule, and writes it to `*json` as the JSON `rfq_qblox_compile`
/// takes.
///
/// # Safety
///
/// `text` must be a zero-terminated string. `json` must point to memory a pointer can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_read_timed_schedule(
    text: *const c_char,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(|| {
        // SAFETY: the caller guarantees `text` is a zero-terminated string.
        let text = unsafe { get_text(text, "text") }?;
        let timed = TimedSchedule::from_json(text)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &timed) }
    })
}
