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

//! Handles: values the library keeps for a caller, who holds a pointer to each and frees it.

use std::ptr;

use qrace_sdk::Result;

use crate::error::{QraceStatus, get_null_error, run};

/// Makes a value and gives it to the caller through `*output`, as a handle to free with the
/// `_free` of its type. `*output` is null if it fails.
///
/// The reference of the C ABI says that several threads may read a handle at once. A type of which
/// that is not true is not `Sync`, and does not compile here.
///
/// # Safety
///
/// `output` must be null or point to memory a pointer can be written to.
pub(crate) unsafe fn put<T: Sync>(
    output: *mut *mut T,
    name: &str,
    make: impl FnOnce() -> Result<T>,
) -> QraceStatus {
    run(|| {
        if output.is_null() {
            return Err(get_null_error(name));
        }
        // SAFETY: `output` is not null, and the caller guarantees it can be written to.
        unsafe { output.write(ptr::null_mut()) };
        // `Box::new` puts the value on the heap, and `into_raw` gives it away: Rust no longer
        // frees it, and `free` does.
        let handle = Box::into_raw(Box::new(make()?));
        // SAFETY: as above.
        unsafe { output.write(handle) };
        Ok(())
    })
}

/// Borrows what a handle holds, to read it.
///
/// Rust cannot tell how long a pointer from C is good for, so `'a` is as long as the function
/// that borrows needs it, and the caller of the library guarantees it.
///
/// # Safety
///
/// `handle` must be null or a handle of a `T` that is not freed during `'a`.
pub(crate) unsafe fn get<'a, T>(handle: *const T, name: &str) -> Result<&'a T> {
    // SAFETY: as the caller guarantees.
    match unsafe { handle.as_ref() } {
        Some(value) => Ok(value),
        None => Err(get_null_error(name)),
    }
}

/// Borrows what a handle holds, to change it.
///
/// # Safety
///
/// `handle` must be null or a handle of a `T` that is not freed during `'a`, and that nothing
/// else uses meanwhile.
pub(crate) unsafe fn get_mut<'a, T>(handle: *mut T, name: &str) -> Result<&'a mut T> {
    // SAFETY: as the caller guarantees.
    match unsafe { handle.as_mut() } {
        Some(value) => Ok(value),
        None => Err(get_null_error(name)),
    }
}

/// Writes a value to where the caller asked for it.
///
/// # Safety
///
/// `output` must be null or point to memory a `T` can be written to.
pub(crate) unsafe fn set<T>(output: *mut T, name: &str, value: T) -> Result<()> {
    if output.is_null() {
        return Err(get_null_error(name));
    }
    // SAFETY: `output` is not null, and the caller guarantees it can be written to.
    unsafe { output.write(value) };
    Ok(())
}

/// Frees a handle. Null is none to free.
///
/// # Safety
///
/// `handle` must be null or a handle from `put` that was not freed before.
pub(crate) unsafe fn free<T>(handle: *mut T) {
    if handle.is_null() {
        return;
    }
    // `from_raw` takes back what `into_raw` gave away in `put`, so that Rust frees it when it
    // is dropped.
    // SAFETY: as the caller guarantees.
    let value = unsafe { Box::from_raw(handle) };
    // Freeing fails only by a panic, which `run` keeps from going on into C.
    let _ = run(|| {
        drop(value);
        Ok(())
    });
}
