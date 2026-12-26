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

use crate::error::{get_invalid, get_null_error};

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
    // No array takes more bytes than `isize::MAX`, and a slice that did would be undefined
    // behaviour: a count that says so is a mistake of the caller.
    let max_count = isize::MAX.unsigned_abs() / size_of::<T>().max(1);
    if count > max_count {
        let message = format!("'{name}' cannot have {count} values: no array is that long");
        return Err(get_invalid(message));
    }
    // SAFETY: `values` is not null, the caller guarantees it points to `count` values, and
    // they take no more bytes than a slice may.
    Ok(unsafe { std::slice::from_raw_parts(values, count) })
}

/// Each text with the number at its place, where a caller passes the two as arrays that go
/// together. `names` are what the caller knows the arrays by.
pub(crate) fn pair<'a>(
    texts: &[&'a str],
    numbers: &[f64],
    names: [&str; 2],
) -> Result<Vec<(&'a str, f64)>> {
    if texts.len() != numbers.len() {
        let [texts_name, numbers_name] = names;
        let message = format!(
            "'{texts_name}' and '{numbers_name}' go together, and have {} and {} values",
            texts.len(),
            numbers.len()
        );
        return Err(get_invalid(message));
    }
    // `zip` walks two lists side by side, as it does in Python, and `copied` gives each value
    // itself where the lists hold borrowed ones.
    Ok(texts.iter().copied().zip(numbers.iter().copied()).collect())
}
