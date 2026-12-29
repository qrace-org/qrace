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

//! Text across the boundary: borrowed from the caller on the way in, and the caller's to free
//! on the way out.

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use qrace_sdk::Result;

use crate::arrays::get_array;
use crate::error::{QraceStatus, get_internal_error, get_invalid, get_null_error, run};

const ZERO_BYTE_MESSAGE: &str = "a text the library made holds a zero byte";

/// Frees text this library gave through a `char **` argument. Passing null does nothing. A
/// name given through a `const char **` is not freed: it belongs to the handle it is of.
///
/// # Safety
///
/// `text` must be null or text this library gave through a `char **` argument, and not freed
/// before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_free_string(text: *mut c_char) {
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

/// Borrows each text of an array the caller passed in. A text that is refused is named by its
/// place: `names[1]`.
///
/// # Safety
///
/// `texts` must be null or point to `count` pointers, each null or to zero-terminated text
/// that outlives `'a`.
pub(crate) unsafe fn get_texts<'a>(
    texts: *const *const c_char,
    count: usize,
    name: &str,
) -> Result<Vec<&'a str>> {
    // SAFETY: as the caller guarantees.
    let pointers = unsafe { get_array(texts, count, name) }?;
    let mut borrowed = Vec::with_capacity(pointers.len());
    for (index, pointer) in pointers.iter().enumerate() {
        // SAFETY: as the caller guarantees of each pointer.
        borrowed.push(unsafe { get_text(*pointer, &format!("{name}[{index}]")) }?);
    }
    Ok(borrowed)
}

/// Makes text and gives it to the caller through `*output`, to free with `qrace_free_string`.
/// `*output` is null if it fails.
///
/// # Safety
///
/// `output` must be null or point to memory a pointer can be written to.
pub(crate) unsafe fn put_text(
    output: *mut *mut c_char,
    name: &str,
    make: impl FnOnce() -> Result<String>,
) -> QraceStatus {
    run(|| {
        if output.is_null() {
            return Err(get_null_error(name));
        }
        // SAFETY: `output` is not null, and the caller guarantees it can be written to.
        unsafe { output.write(ptr::null_mut()) };
        let text = get_c_string(&make()?)?;
        // `into_raw` gives the text away: Rust no longer frees it, and `qrace_free_string` does.
        // SAFETY: as above.
        unsafe { output.write(text.into_raw()) };
        Ok(())
    })
}

/// Text as C reads it, with a zero byte at its end, and so none before it.
pub(crate) fn get_c_string(text: &str) -> Result<CString> {
    match CString::new(text) {
        Ok(text) => Ok(text),
        Err(_) => Err(get_internal_error(ZERO_BYTE_MESSAGE)),
    }
}

#[cfg(test)]
mod tests {
    use crate::error::qrace_last_error_message;

    use super::*;

    #[test]
    fn a_text_with_a_zero_byte_is_a_fault_of_the_library() {
        let mut output: *mut c_char = ptr::dangling_mut();

        // SAFETY: `output` can be written to.
        let status = unsafe { put_text(&mut output, "output", || Ok("a\0b".to_owned())) };

        assert_eq!(status, QraceStatus::QRACE_INTERNAL_ERROR);
        assert!(output.is_null());
        // SAFETY: the message is zero-terminated, and valid until this thread next fails.
        let message = unsafe { CStr::from_ptr(qrace_last_error_message()) };
        let expected = format!("internal error: {ZERO_BYTE_MESSAGE}");
        assert_eq!(message.to_str(), Ok(expected.as_str()));
    }
}
