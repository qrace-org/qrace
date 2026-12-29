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

//! What the tests of the C ABI share: its errors, its strings and its handles.

#![allow(dead_code)]

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use qrace_control_ffi::*;
use serde_json::Value;

pub const JSON: QraceControlFormat = QraceControlFormat::QRACE_CONTROL_FORMAT_JSON;
pub const YAML: QraceControlFormat = QraceControlFormat::QRACE_CONTROL_FORMAT_YAML;

pub fn get_last_error() -> String {
    // SAFETY: the library returns a valid C string that lives until its next call.
    unsafe { CStr::from_ptr(qrace_control_last_error_message()) }
        .to_str()
        .unwrap()
        .to_owned()
}

/// Reads and frees a JSON string the library returned.
pub fn take_json(json: *mut c_char) -> Value {
    assert!(!json.is_null());
    // SAFETY: `json` was just returned by the library and is freed exactly once below.
    let value = serde_json::from_str(unsafe { CStr::from_ptr(json) }.to_str().unwrap()).unwrap();
    // SAFETY: as above.
    unsafe { qrace_control_free_string(json) };
    value
}

/// A type of handle: how it is freed.
pub trait Document: Sized {
    const FREE: unsafe extern "C" fn(*mut Self);
}

/// A type of handle that is written as JSON.
pub trait Written: Document {
    const TO_JSON: unsafe extern "C" fn(*const Self, *mut *mut c_char) -> QraceControlStatus;
}

macro_rules! document {
    ($type:ty, $free:ident) => {
        impl Document for $type {
            const FREE: unsafe extern "C" fn(*mut Self) = $free;
        }
    };
    ($type:ty, $free:ident, $to_json:ident) => {
        document!($type, $free);
        impl Written for $type {
            const TO_JSON: unsafe extern "C" fn(
                *const Self,
                *mut *mut c_char,
            ) -> QraceControlStatus = $to_json;
        }
    };
}

document!(
    QraceControlHardwareConfig,
    qrace_control_hardware_config_free,
    qrace_control_hardware_config_to_json
);
document!(
    QraceControlDeviceConfig,
    qrace_control_device_config_free,
    qrace_control_device_config_to_json
);
document!(
    QraceControlSchedule,
    qrace_control_schedule_free,
    qrace_control_schedule_to_json
);
document!(
    QraceControlTimedSchedule,
    qrace_control_timed_schedule_free,
    qrace_control_timed_schedule_to_json
);
document!(
    QraceControlConversionOptions,
    qrace_control_conversion_options_free
);
document!(
    QraceControlCompiledInstructions,
    qrace_control_compiled_instructions_free,
    qrace_control_compiled_instructions_to_json
);
document!(QraceControlResults, qrace_control_results_free);
document!(QraceControlOperation, qrace_control_operation_free);
document!(
    QraceControlScheduleBuilder,
    qrace_control_schedule_builder_free
);
document!(
    QraceControlClusterInstructions,
    qrace_control_cluster_instructions_free,
    qrace_control_cluster_instructions_to_json
);

/// A handle the library returned, freed when it is dropped.
pub struct Handle<H: Document>(pub *mut H);

impl<H: Document> Handle<H> {
    pub fn get(&self) -> *const H {
        self.0
    }

    /// What the handle holds, as the library writes it.
    pub fn to_json(&self) -> Value
    where
        H: Written,
    {
        let mut json = ptr::null_mut();
        // SAFETY: the handle is live, and `json` can be written to.
        let status = unsafe { H::TO_JSON(self.0, &mut json) };
        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_OK,
            "{}",
            get_last_error()
        );
        take_json(json)
    }
}

impl<H: Document> Drop for Handle<H> {
    fn drop(&mut self) {
        // SAFETY: the handle came from the library and is freed once.
        unsafe { H::FREE(self.0) };
    }
}

pub type Outcome<H> = Result<Handle<H>, (QraceControlStatus, String)>;

/// Takes the handle a function of the library wrote, or the status and the message of its
/// failure, which must leave no handle.
pub fn take<H: Document>(status: QraceControlStatus, pointer: *mut H) -> Outcome<H> {
    if status == QraceControlStatus::QRACE_CONTROL_OK {
        assert!(!pointer.is_null());
        Ok(Handle(pointer))
    } else {
        assert!(pointer.is_null(), "a failure left a handle");
        Err((status, get_last_error()))
    }
}

pub type Reader<H> =
    unsafe extern "C" fn(*const c_char, QraceControlFormat, *mut *mut H) -> QraceControlStatus;

/// Reads text with a reader of the library.
pub fn read<H: Document>(reader: Reader<H>, text: &str, format: QraceControlFormat) -> Outcome<H> {
    let text = CString::new(text).unwrap();
    let mut pointer = ptr::dangling_mut();
    // SAFETY: the string is zero-terminated, and `pointer` can be written to.
    let status = unsafe { reader(text.as_ptr(), format, &mut pointer) };
    take(status, pointer)
}

pub fn hardware(text: &str, format: QraceControlFormat) -> Handle<QraceControlHardwareConfig> {
    read(qrace_control_hardware_config_read, text, format).unwrap()
}

pub fn device(text: &str, format: QraceControlFormat) -> Handle<QraceControlDeviceConfig> {
    read(qrace_control_device_config_read, text, format).unwrap()
}

pub fn schedule(text: &str) -> Handle<QraceControlSchedule> {
    read(qrace_control_schedule_read, text, JSON).unwrap()
}

pub fn timed(text: &str) -> Handle<QraceControlTimedSchedule> {
    read(qrace_control_timed_schedule_read, text, JSON).unwrap()
}

pub fn instructions(text: &str) -> Outcome<QraceControlClusterInstructions> {
    read(qrace_control_cluster_instructions_read, text, JSON)
}
