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

//! Status codes, and the message that goes with the last failure.

use std::cell::{Cell, RefCell};
use std::ffi::{CString, c_char};
use std::panic::{UnwindSafe, catch_unwind};

use qrace_control::{Error, ErrorKind, Result};

use crate::text::{get_json_c_string, get_pointer};

// Each thread has its own copy of these. A `static` cannot be assigned to, so `RefCell` and
// `Cell` are what let the value inside be replaced.
thread_local! {
    static LAST_ERROR_MESSAGE: RefCell<CString> = RefCell::new(CString::default());
    static LAST_ERROR_DETAIL: RefCell<Option<CString>> = const { RefCell::new(None) };
    /// The line and the column of the last failure, or zeros if it has no place.
    static LAST_ERROR_POSITION: Cell<(u32, u32)> = const { Cell::new((0, 0)) };
}

/// What a call came to. Anything but `QRACE_CONTROL_OK` is a failure.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceControlStatus {
    QRACE_CONTROL_OK = 0,
    /// The instrument could not be reached, or the connection broke.
    QRACE_CONTROL_CONNECTION_ERROR = 1,
    /// The instrument did not answer in time.
    QRACE_CONTROL_TIMEOUT = 2,
    /// The instrument answered with something its protocol does not allow.
    QRACE_CONTROL_PROTOCOL_ERROR = 3,
    /// The instrument reported an error of its own.
    QRACE_CONTROL_INSTRUMENT_ERROR = 4,
    /// The instrument, or something asked of it, is not supported.
    QRACE_CONTROL_UNSUPPORTED = 5,
    /// The caller passed a value that cannot be used.
    QRACE_CONTROL_INVALID_INPUT = 6,
    /// A fault in qrace-control itself.
    QRACE_CONTROL_INTERNAL_ERROR = 7,
    /// The caller stopped what was being done before it was done.
    QRACE_CONTROL_STOPPED = 8,
}

/// The message of the last failure on the calling thread, or an empty string.
///
/// The library owns the string: do not free it. It is valid until the calling thread next
/// calls a function of this library. Never null.
#[unsafe(no_mangle)]
pub extern "C" fn qrace_control_last_error_message() -> *const c_char {
    LAST_ERROR_MESSAGE.with(|message| message.borrow().as_ptr())
}

/// What the last failure on the calling thread refuses a program for, in parts, as a JSON
/// object with its `kind` and fields, or null if it has none.
///
/// The library owns the string, as that of `qrace_control_last_error_message`.
#[unsafe(no_mangle)]
pub extern "C" fn qrace_control_last_error_detail() -> *const c_char {
    LAST_ERROR_DETAIL.with(|detail| get_pointer(&detail.borrow()))
}

/// The line of the program text that the last failure on the calling thread is in, from 1.
///
/// 0 if the failure is not at a place in a program: only parsing and converting one give a
/// place.
#[unsafe(no_mangle)]
pub extern "C" fn qrace_control_last_error_line() -> u32 {
    LAST_ERROR_POSITION.with(|position| position.get().0)
}

/// The column of the program text that the last failure on the calling thread is at, from 1
/// and in characters, or 0 as `qrace_control_last_error_line` is.
#[unsafe(no_mangle)]
pub extern "C" fn qrace_control_last_error_column() -> u32 {
    LAST_ERROR_POSITION.with(|position| position.get().1)
}

/// Runs `action`, turning its failure or panic into a status and a last error message.
///
/// `UnwindSafe` is the compiler's check that a panic midway leaves nothing half-changed behind;
/// a caller that hands over something it changes promises that with `AssertUnwindSafe`.
pub(crate) fn run(action: impl FnOnce() -> Result<()> + UnwindSafe) -> QraceControlStatus {
    match catch_unwind(action) {
        Ok(Ok(())) => QraceControlStatus::QRACE_CONTROL_OK,
        Ok(Err(error)) => {
            set_last_error(&error);
            get_status(&error)
        }
        Err(_) => {
            set_last_error_message("internal error: qrace-control panicked; please report this");
            QraceControlStatus::QRACE_CONTROL_INTERNAL_ERROR
        }
    }
}

/// Keeps the message, the place and the detail of a failure for the caller to ask for.
fn set_last_error(error: &Error) {
    set_last_error_message(&error.to_string());
    if let Some(place) = error.position {
        LAST_ERROR_POSITION.with(|last| last.set((place.line, place.column)));
    }
    if let Some(detail) = &error.detail {
        // JSON has no zero byte: one in a name is written as an escape.
        let json = get_json_c_string(detail);
        LAST_ERROR_DETAIL.with(|last| *last.borrow_mut() = json);
    }
}

/// The status a failure of this kind is returned as.
fn get_status(error: &Error) -> QraceControlStatus {
    match error.kind {
        ErrorKind::Connection => QraceControlStatus::QRACE_CONTROL_CONNECTION_ERROR,
        ErrorKind::Timeout => QraceControlStatus::QRACE_CONTROL_TIMEOUT,
        ErrorKind::Protocol => QraceControlStatus::QRACE_CONTROL_PROTOCOL_ERROR,
        ErrorKind::Instrument => QraceControlStatus::QRACE_CONTROL_INSTRUMENT_ERROR,
        ErrorKind::Unsupported => QraceControlStatus::QRACE_CONTROL_UNSUPPORTED,
        ErrorKind::InvalidInput => QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
        ErrorKind::Stopped => QraceControlStatus::QRACE_CONTROL_STOPPED,
        _ => QraceControlStatus::QRACE_CONTROL_INTERNAL_ERROR,
    }
}

/// Keeps a message, and forgets the place and the detail of the failure before it.
fn set_last_error_message(message: &str) {
    // C strings end at the first zero byte, so a message cannot hold one.
    let message = CString::new(message.replace('\0', " ")).unwrap_or_default();
    LAST_ERROR_MESSAGE.with(|last| *last.borrow_mut() = message);
    LAST_ERROR_POSITION.with(|last| last.set((0, 0)));
    LAST_ERROR_DETAIL.with(|last| *last.borrow_mut() = None);
}
