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

//! The C ABI of qrace-tuner. Its rules are qrace-control's: a configuration is a handle, read from text and
//! checked once; what a session is opened with is a handle with a function for each thing to say; what a node found
//! and measured is a handle read in place; every function returns a status, and the last error's message
//! is read apart; the library frees what it allocates, and calls no function of the caller's; no panic crosses.

// Rust for a reader new to it: `unsafe` marks what the compiler cannot check, here the C caller's pointers,
// and each use says in a `SAFETY:` comment why it holds. `#[repr(C)]` lays a type out as C does, and
// `#[unsafe(no_mangle)]` keeps a function's name, so that C finds it.

mod config;
mod documents;
mod runs;
mod session;
mod text;
mod tune;
#[cfg(feature = "twin")]
mod twin;

pub use config::*;
pub use documents::*;
pub use runs::*;
pub use session::*;
pub use tune::*;
#[cfg(feature = "twin")]
pub use twin::*;

use std::cell::RefCell;
use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::{ptr, slice};

use qrace_tuner::{Error, ErrorKind};

use crate::text::get_c_string;

// Each thread has its own last message. `RefCell` lets it be replaced through a shared reference, checking
// as it runs that no one is reading it then.
thread_local! {
    static LAST_ERROR_MESSAGE: RefCell<CString> = RefCell::new(CString::default());
}

/// What a function did: `QRACE_TUNER_OK`, or why it failed, which `qrace_tuner_last_error_message` says.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceTunerStatus {
    QRACE_TUNER_OK = 0,
    /// An instrument could not be reached, or the connection broke.
    QRACE_TUNER_CONNECTION_ERROR = 1,
    /// An instrument did not answer in time.
    QRACE_TUNER_TIMEOUT = 2,
    /// An instrument answered with something its protocol does not allow.
    QRACE_TUNER_PROTOCOL_ERROR = 3,
    /// An instrument reported an error of its own.
    QRACE_TUNER_INSTRUMENT_ERROR = 4,
    /// An instrument, or something asked of it, is not supported.
    QRACE_TUNER_UNSUPPORTED = 5,
    /// The caller passed a value that cannot be used.
    QRACE_TUNER_INVALID_INPUT = 6,
    /// A fault in qrace-tuner itself.
    QRACE_TUNER_INTERNAL_ERROR = 7,
    /// The caller stopped what was being done before it was done.
    QRACE_TUNER_STOPPED = 8,
    /// A file could not be read or written.
    QRACE_TUNER_IO_ERROR = 9,
    /// An analysis could not find what it looks for.
    QRACE_TUNER_ANALYSIS_FAILED = 10,
}

/// The reason the calling thread's last call failed. It is never null, and the library owns it: do not free
/// it. It is valid until the thread next calls the library, and a call that succeeds leaves it as it was.
#[unsafe(no_mangle)]
pub extern "C" fn qrace_tuner_last_error_message() -> *const c_char {
    LAST_ERROR_MESSAGE.with(|message| message.borrow().as_ptr())
}

/// Frees a string the library returned. Null is ignored.
///
/// # Safety
///
/// `text` is null, or a string an output of this library returned that is not yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_free_string(text: *mut c_char) {
    if text.is_null() {
        return;
    }
    // SAFETY: the caller guarantees `text` came from `CString::into_raw` in `set_text`.
    drop(unsafe { CString::from_raw(text) });
}

/// Makes a value, and writes it boxed to `*output`, or null if it cannot be made.
///
/// # Safety
///
/// `output` is null or can be written to.
// `T` is any handle's type. `Box` puts the value on the heap, and `into_raw` hands C the pointer to it: C
// owns it until a `_free` function takes it back.
pub(crate) unsafe fn put<T>(
    output: *mut *mut T,
    name: &str,
    make: impl FnOnce() -> Result<T, Error>,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: the caller guarantees `output` is null or can be written to.
        unsafe { clear_output(output, name) }?;
        let value = Box::into_raw(Box::new(make()?));
        // SAFETY: `output` is not null, and the caller guarantees it can be written to.
        unsafe { *output = value };
        Ok(())
    })
}

/// Runs `action`, and turns what came of it into a status.
// `impl FnOnce` is any closure that is run once. A Rust panic may not unwind into C, so it is caught here;
// `AssertUnwindSafe` says that what it may have left part-way is safe to use after.
pub(crate) fn run(action: impl FnOnce() -> Result<(), Error>) -> QraceTunerStatus {
    match catch_unwind(AssertUnwindSafe(action)) {
        Ok(Ok(())) => QraceTunerStatus::QRACE_TUNER_OK,
        Ok(Err(error)) => {
            set_last_error_message(&error.to_string());
            get_status(error.kind)
        }
        Err(_) => {
            set_last_error_message("internal error: qrace-tuner panicked; please report this");
            QraceTunerStatus::QRACE_TUNER_INTERNAL_ERROR
        }
    }
}

/// The status that stands for an error of `kind`.
pub(crate) fn get_status(kind: ErrorKind) -> QraceTunerStatus {
    match kind {
        ErrorKind::Connection => QraceTunerStatus::QRACE_TUNER_CONNECTION_ERROR,
        ErrorKind::Timeout => QraceTunerStatus::QRACE_TUNER_TIMEOUT,
        ErrorKind::Protocol => QraceTunerStatus::QRACE_TUNER_PROTOCOL_ERROR,
        ErrorKind::Instrument => QraceTunerStatus::QRACE_TUNER_INSTRUMENT_ERROR,
        ErrorKind::Unsupported => QraceTunerStatus::QRACE_TUNER_UNSUPPORTED,
        ErrorKind::InvalidInput => QraceTunerStatus::QRACE_TUNER_INVALID_INPUT,
        ErrorKind::Stopped => QraceTunerStatus::QRACE_TUNER_STOPPED,
        ErrorKind::Io => QraceTunerStatus::QRACE_TUNER_IO_ERROR,
        ErrorKind::AnalysisFailed => QraceTunerStatus::QRACE_TUNER_ANALYSIS_FAILED,
        _ => QraceTunerStatus::QRACE_TUNER_INTERNAL_ERROR,
    }
}

/// Keeps `message` for `qrace_tuner_last_error_message` on this thread.
fn set_last_error_message(message: &str) {
    // C strings end at the first zero byte, so a message cannot hold one.
    let message = CString::new(message.replace('\0', " ")).unwrap_or_default();
    LAST_ERROR_MESSAGE.with(|last| *last.borrow_mut() = message);
}

/// The error of a null pointer passed as `name`.
pub(crate) fn get_null_error(name: &str) -> Error {
    Error::invalid_input(format!("'{name}' is null"))
}

/// Borrows what a handle holds.
///
/// # Safety
///
/// `handle` is null or a live handle that outlives `'a`.
// `'a`: how long the borrow lasts is the caller's to choose, as a raw pointer says nothing of it; `H` is any
// handle's type.
pub(crate) unsafe fn get<'a, H>(handle: *const H, name: &str) -> Result<&'a H, Error> {
    // SAFETY: as the caller guarantees.
    unsafe { handle.as_ref() }.ok_or_else(|| get_null_error(name))
}

/// Frees a handle the library boxed. Null is ignored.
///
/// # Safety
///
/// `handle` is null or a handle that was boxed by this library and not freed before.
pub(crate) unsafe fn free<H>(handle: *mut H) {
    if handle.is_null() {
        return;
    }
    // SAFETY: as the caller guarantees.
    // `from_raw` takes back what `into_raw` gave, so that dropping it frees it.
    let handle = unsafe { Box::from_raw(handle) };
    // A session closes its connections as it drops, and nothing may unwind into the caller.
    let _ = catch_unwind(AssertUnwindSafe(move || drop(handle)));
}

/// Writes a value to `*output`.
///
/// # Safety
///
/// `output` is null or can be written to.
pub(crate) unsafe fn write<T>(output: *mut T, name: &str, value: T) -> Result<(), Error> {
    if output.is_null() {
        return Err(get_null_error(name));
    }
    // SAFETY: `output` is not null, and the caller guarantees it can be written to.
    unsafe { output.write(value) };
    Ok(())
}

/// A string the caller passes.
///
/// # Safety
///
/// `text` is null or a zero-terminated string that outlives `'a`.
// `'a`: the text is not copied, so it lasts no longer than the caller's string.
pub(crate) unsafe fn get_text<'a>(text: *const c_char, name: &str) -> Result<&'a str, Error> {
    // SAFETY: as the caller guarantees.
    unsafe { get_optional_text(text, name) }?.ok_or_else(|| get_null_error(name))
}

/// A string the caller may pass, or not, as null.
///
/// # Safety
///
/// `text` is null or a zero-terminated string that outlives `'a`.
// `'a`: as `get_text`'s.
pub(crate) unsafe fn get_optional_text<'a>(
    text: *const c_char,
    name: &str,
) -> Result<Option<&'a str>, Error> {
    if text.is_null() {
        return Ok(None);
    }
    // SAFETY: `text` is not null, and the caller guarantees it is a zero-terminated string.
    let text = unsafe { CStr::from_ptr(text) };
    match text.to_str() {
        Ok(text) => Ok(Some(text)),
        Err(_) => Err(Error::invalid_input(format!("'{name}' is not UTF-8 text"))),
    }
}

/// The items of an array the caller passes: none if it is null with a count of 0.
///
/// # Safety
///
/// `items` is null or points to `count` items that outlive `'a`.
// `'a`: the items are the caller's array, borrowed, not copied.
pub(crate) unsafe fn get_slice<'a, T>(
    items: *const T,
    count: usize,
    name: &str,
) -> Result<&'a [T], Error> {
    match (items.is_null(), count) {
        (_, 0) => Ok(&[]),
        (true, _) => Err(get_null_error(name)),
        // SAFETY: as the caller guarantees.
        (false, _) => Ok(unsafe { slice::from_raw_parts(items, count) }),
    }
}

/// The strings of an array the caller passes.
///
/// # Safety
///
/// `texts` is null or points to `count` pointers, each null or a zero-terminated string.
pub(crate) unsafe fn get_texts(
    texts: *const *const c_char,
    count: usize,
    name: &str,
) -> Result<Vec<String>, Error> {
    // SAFETY: as the caller guarantees.
    let texts = unsafe { get_slice(texts, count, name) }?;
    (texts.iter())
        // SAFETY: as the caller guarantees.
        .map(|text| unsafe { get_text(*text, name) }.map(str::to_owned))
        .collect()
}

/// Sets `output` to null, so that it is null if the call fails.
///
/// # Safety
///
/// `output` is null or can be written to.
pub(crate) unsafe fn clear_output<T>(output: *mut *mut T, name: &str) -> Result<(), Error> {
    // SAFETY: as the caller guarantees.
    unsafe { write(output, name, ptr::null_mut()) }
}

/// Writes `text` to `*output` as a C string the caller owns.
///
/// # Safety
///
/// `output` is null or can be written to.
pub(crate) unsafe fn set_text(
    output: *mut *mut c_char,
    name: &str,
    text: &str,
) -> Result<(), Error> {
    let text = get_c_string(text)?;
    // SAFETY: as the caller guarantees.
    unsafe { write(output, name, text.into_raw()) }
}

/// A pointer to the start of an array, or null if it is empty.
pub(crate) fn get_start<T>(values: &[T]) -> *const T {
    if values.is_empty() {
        ptr::null()
    } else {
        values.as_ptr()
    }
}
