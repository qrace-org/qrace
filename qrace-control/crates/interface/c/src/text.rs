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

//! Strings across the boundary: borrowed on the way in, owned by the caller on the way out.

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use qrace_control::{Error, ErrorKind, Result};
use serde::Serialize;

/// Frees a string this library returned. Passing null does nothing.
///
/// # Safety
///
/// `text` must be null or a string returned by a function of this library through an output
/// parameter, and not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_free_string(text: *mut c_char) {
    if text.is_null() {
        return;
    }
    // SAFETY: the caller guarantees `text` came from `CString::into_raw` in `set_json`.
    drop(unsafe { CString::from_raw(text) });
}

/// Borrows a string the caller passed in.
///
/// # Safety
///
/// `text` must be null or point to a zero-terminated string that outlives `'a`.
pub(crate) unsafe fn get_text<'a>(text: *const c_char, name: &str) -> Result<&'a str> {
    if text.is_null() {
        return Err(get_null_error(name));
    }
    // SAFETY: `text` is not null, and the caller guarantees it is a zero-terminated string.
    let text = unsafe { CStr::from_ptr(text) };
    text.to_str().map_err(|_| {
        Error::new(
            ErrorKind::InvalidInput,
            format!("'{name}' is not UTF-8 text"),
        )
    })
}

/// Borrows an array the caller passed in. A null one of no elements is empty.
///
/// # Safety
///
/// `values` must be null or point to `length` values that outlive `'a`.
pub(crate) unsafe fn get_array<'a, T>(
    values: *const T,
    length: usize,
    name: &str,
) -> Result<&'a [T]> {
    if length == 0 {
        return Ok(&[]);
    }
    if values.is_null() {
        return Err(get_null_error(name));
    }
    // SAFETY: `values` is not null, and the caller guarantees it points to `length` values.
    Ok(unsafe { std::slice::from_raw_parts(values, length) })
}

/// A string this library hands out, which cannot hold the zero byte that would end it early.
pub(crate) fn get_c_string(text: &str) -> Result<CString> {
    CString::new(text)
        .map_err(|_| Error::new(ErrorKind::Protocol, format!("{text:?} holds a zero byte")))
}

/// A pointer to a string for C to read, or null if there is none. It is valid for as long as
/// the string is kept.
pub(crate) fn get_pointer(text: &Option<CString>) -> *const c_char {
    match text {
        Some(text) => text.as_ptr(),
        None => ptr::null(),
    }
}

/// `value` as a JSON string for C, if it can be written as one.
pub(crate) fn get_json_c_string(value: &impl Serialize) -> Option<CString> {
    let json = serde_json::to_string(value).ok()?;
    CString::new(json).ok()
}

/// Hands `value` to the caller as a JSON string, which `qrace_control_free_string` frees.
///
/// # Safety
///
/// `output` must be null or point to memory a `char *` can be written to.
pub(crate) unsafe fn set_json(
    output: *mut *mut c_char,
    name: &str,
    value: &impl Serialize,
) -> Result<()> {
    if output.is_null() {
        return Err(get_null_error(name));
    }
    let Some(json) = get_json_c_string(value) else {
        return Err(Error::new(
            ErrorKind::Protocol,
            "the result cannot be written as JSON",
        ));
    };
    // SAFETY: `output` is not null, and the caller guarantees it can be written to.
    unsafe { *output = json.into_raw() };
    Ok(())
}

/// Writes text, as it is, to `*output`. It is freed with `qrace_control_free_string`.
///
/// # Safety
///
/// `output` must be null or point to memory a pointer can be written to.
pub(crate) unsafe fn set_text(output: *mut *mut c_char, name: &str, text: &str) -> Result<()> {
    if output.is_null() {
        return Err(get_null_error(name));
    }
    let text = CString::new(text)
        .map_err(|_| Error::new(ErrorKind::Protocol, "the result holds a zero byte"))?;
    // SAFETY: `output` is not null, and the caller guarantees it can be written to.
    unsafe { *output = text.into_raw() };
    Ok(())
}

/// The error of a pointer that is null where it may not be.
pub(crate) fn get_null_error(name: &str) -> Error {
    Error::new(ErrorKind::InvalidInput, format!("'{name}' is null"))
}
