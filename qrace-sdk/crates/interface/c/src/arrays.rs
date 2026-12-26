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

//! Arrays the caller passes in, each with how many values it has.

use alqontrol::Result;

use crate::error::get_null_error;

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
