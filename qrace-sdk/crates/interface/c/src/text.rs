// This code is part of alqontrol.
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

//! Text across the boundary: borrowed from the caller on the way in, and the caller's to free
//! on the way out.

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use alqontrol::{Error, ErrorKind, Result};

use crate::error::{AlqStatus, run};

/// Frees text this library gave through an output argument. Passing null does nothing.
///
/// # Safety
///
/// `text` must be null or text this library gave through an output argument, and not freed
/// before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_free_string(text: *mut c_char) {
    if text.is_null() {
        return;
    }
    // `from_raw` takes back what `into_raw` gave away in `put_text`, so that Rust frees it
    // here, where it goes out of scope.
    // SAFETY: the caller guarantees `text` came from `put_text` and is freed once.
    drop(unsafe { CString::from_raw(text) });
}

/// Borrows text the caller passed in.
///
/// # Safety
///
/// `text` must be null or point to zero-terminated text that outlives `'a`.
pub(crate) unsafe fn get_text<'a>(text: *const c_char, name: &str) -> Result<&'a str> {
    if text.is_null() {
        return Err(get_null_error(name));
    }
    // SAFETY: `text` is not null, and the caller guarantees it is zero-terminated.
    let text = unsafe { CStr::from_ptr(text) };
    match text.to_str() {
        Ok(text) => Ok(text),
        Err(_) => Err(get_invalid(format!("'{name}' is not UTF-8 text"))),
    }
}

/// Borrows an array the caller passed in. An array of none may be null.
///
/// # Safety
///
/// `values` must be null or point to `count` values that outlive `'a`.
pub(crate) unsafe fn get_array<'a, T>(
    values: *const T,
    count: usize,
    name: &str,
) -> Result<&'a [T]> {
    if count == 0 {
        return Ok(&[]);
    }
    if values.is_null() {
        return Err(get_null_error(name));
    }
    // SAFETY: `values` is not null, and the caller guarantees it points to `count` values.
    Ok(unsafe { std::slice::from_raw_parts(values, count) })
}

/// Makes text and gives it to the caller through `*output`, to free with `alq_free_string`.
/// `*output` is null if it fails.
///
/// # Safety
///
/// `output` must be null or point to memory a pointer can be written to.
pub(crate) unsafe fn put_text(
    output: *mut *mut c_char,
    name: &str,
    make: impl FnOnce() -> Result<String>,
) -> AlqStatus {
    run(|| {
        if output.is_null() {
            return Err(get_null_error(name));
        }
        // SAFETY: `output` is not null, and the caller guarantees it can be written to.
        unsafe { output.write(ptr::null_mut()) };
        let text = get_c_string(&make()?)?;
        // `into_raw` gives the text away: Rust no longer frees it, and `alq_free_string` does.
        // SAFETY: as above.
        unsafe { output.write(text.into_raw()) };
        Ok(())
    })
}

/// Text as C reads it, with a zero byte at its end, and so none before it.
pub(crate) fn get_c_string(text: &str) -> Result<CString> {
    match CString::new(text) {
        Ok(text) => Ok(text),
        Err(_) => Err(get_invalid(format!("{text:?} holds a zero byte"))),
    }
}

pub(crate) fn get_null_error(name: &str) -> Error {
    get_invalid(format!("'{name}' is null"))
}

pub(crate) fn get_invalid(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
