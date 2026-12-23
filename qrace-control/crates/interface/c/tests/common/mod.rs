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

//! What the tests of the C ABI share: its errors, its strings and its handles.

#![allow(dead_code)]

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use rfqontrol_ffi::*;
use serde_json::Value;

pub const JSON: RfqFormat = RfqFormat::RFQ_FORMAT_JSON;
pub const YAML: RfqFormat = RfqFormat::RFQ_FORMAT_YAML;

pub fn get_last_error() -> String {
    // SAFETY: the library returns a valid C string that lives until its next call.
    unsafe { CStr::from_ptr(rfq_last_error_message()) }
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
    unsafe { rfq_free_string(json) };
    value
}

/// A type of handle: how it is freed.
pub trait Document: Sized {
    const FREE: unsafe extern "C" fn(*mut Self);
}

/// A type of handle that is written as JSON.
pub trait Written: Document {
    const TO_JSON: unsafe extern "C" fn(*const Self, *mut *mut c_char) -> RfqStatus;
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
            const TO_JSON: unsafe extern "C" fn(*const Self, *mut *mut c_char) -> RfqStatus =
                $to_json;
        }
    };
}

document!(
    RfqHardwareConfig,
    rfq_hardware_config_free,
    rfq_hardware_config_to_json
);
document!(
    RfqDeviceConfig,
    rfq_device_config_free,
    rfq_device_config_to_json
);
document!(RfqSchedule, rfq_schedule_free, rfq_schedule_to_json);
document!(
    RfqTimedSchedule,
    rfq_timed_schedule_free,
    rfq_timed_schedule_to_json
);
document!(RfqConversionOptions, rfq_conversion_options_free);
document!(
    RfqCompiledInstructions,
    rfq_compiled_instructions_free,
    rfq_compiled_instructions_to_json
);
document!(RfqResults, rfq_results_free);
document!(RfqOperation, rfq_operation_free);
document!(RfqScheduleBuilder, rfq_schedule_builder_free);
document!(
    RfqClusterInstructions,
    rfq_cluster_instructions_free,
    rfq_cluster_instructions_to_json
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
        assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
        take_json(json)
    }
}

impl<H: Document> Drop for Handle<H> {
    fn drop(&mut self) {
        // SAFETY: the handle came from the library and is freed once.
        unsafe { H::FREE(self.0) };
    }
}

pub type Outcome<H> = Result<Handle<H>, (RfqStatus, String)>;

/// Takes the handle a function of the library wrote, or the status and the message of its
/// failure, which must leave no handle.
pub fn take<H: Document>(status: RfqStatus, pointer: *mut H) -> Outcome<H> {
    if status == RfqStatus::RFQ_OK {
        assert!(!pointer.is_null());
        Ok(Handle(pointer))
    } else {
        assert!(pointer.is_null(), "a failure left a handle");
        Err((status, get_last_error()))
    }
}

pub type Reader<H> = unsafe extern "C" fn(*const c_char, RfqFormat, *mut *mut H) -> RfqStatus;

/// Reads text with a reader of the library.
pub fn read<H: Document>(reader: Reader<H>, text: &str, format: RfqFormat) -> Outcome<H> {
    let text = CString::new(text).unwrap();
    let mut pointer = ptr::dangling_mut();
    // SAFETY: the string is zero-terminated, and `pointer` can be written to.
    let status = unsafe { reader(text.as_ptr(), format, &mut pointer) };
    take(status, pointer)
}

pub fn hardware(text: &str, format: RfqFormat) -> Handle<RfqHardwareConfig> {
    read(rfq_hardware_config_read, text, format).unwrap()
}

pub fn device(text: &str, format: RfqFormat) -> Handle<RfqDeviceConfig> {
    read(rfq_device_config_read, text, format).unwrap()
}

pub fn schedule(text: &str) -> Handle<RfqSchedule> {
    read(rfq_schedule_read, text, JSON).unwrap()
}

pub fn timed(text: &str) -> Handle<RfqTimedSchedule> {
    read(rfq_timed_schedule_read, text, JSON).unwrap()
}

pub fn instructions(text: &str) -> Outcome<RfqClusterInstructions> {
    read(rfq_cluster_instructions_read, text, JSON)
}
