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

//! Counts by a key, read key by key: the shots of a simulation by what they measured, and the
//! operations of a circuit by name.

use std::ffi::{CString, c_char};

use qrace_sdk::{Counts, Result};

use crate::arrays::{get_array, pair};
use crate::error::{QraceStatus, get_invalid, run};
use crate::handles::{free, get, put, set};
use crate::text::{get_c_string, get_texts};

/// A count for each key, in the order of the keys as text: how many shots measured each value
/// of the bits, or how many of each operation a circuit has.
pub struct QraceCounts {
    pub(crate) counts: Counts,
    /// Each key as C reads text, which an `QraceCount` points to, and its count.
    entries: Vec<(CString, u64)>,
}

/// One key and its count: a value of the bits and how many shots measured it, or the name of
/// an operation and how many of it a circuit has.
#[repr(C)]
#[derive(Debug)]
pub struct QraceCount {
    /// A value of the bits is written as Qiskit writes it: a character a bit, the first bit of
    /// a register last, and the registers apart by a space, the first register last.
    /// Zero-terminated text the counts own, valid until the counts are freed.
    pub key: *const c_char,
    pub count: u64,
}

/// Makes counts of keys from elsewhere, as those a device measured: `values[i]` is the count of
/// `keys[i]`. They are drawn and asked of an observable as those of a simulation are.
///
/// On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null. Keys
/// and values that are not as many are `QRACE_INVALID_INPUT`, and so is a key given twice.
///
/// # Safety
///
/// `keys` must point to `key_count` pointers to zero-terminated text, `values` to `value_count`
/// numbers, and `counts` to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_counts_from_list(
    keys: *const *const c_char,
    key_count: usize,
    values: *const u64,
    value_count: usize,
    counts: *mut *mut QraceCounts,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(counts, "counts", || {
            let keys = get_texts(keys, key_count, "keys")?;
            let values = get_array(values, value_count, "values")?;
            let entries = pair(&keys, values, ["keys", "values"])?;
            QraceCounts::new(get_counts(&entries)?)
        })
    }
}

/// Writes to `*count` how many keys the counts have: how many values of the bits were
/// measured, or how many operations of different names a circuit has.
///
/// # Safety
///
/// `counts` must be a handle of counts, and `count` must point to memory a `size_t` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_counts_get_count(
    counts: *const QraceCounts,
    count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let counts = unsafe { get(counts, "counts") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(count, "count", counts.entries.len()) }
    })
}

/// Writes to `*entry` the key at `index`, from 0, and its count. The keys are in their order
/// as text: `00` before `01`.
///
/// # Safety
///
/// `counts` must be a handle of counts, and `entry` must point to memory an `QraceCount` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_counts_get(
    counts: *const QraceCounts,
    index: usize,
    entry: *mut QraceCount,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let counts = unsafe { get(counts, "counts") }?;
        let Some((key, count)) = counts.entries.get(index) else {
            let length = counts.entries.len();
            let message = format!("there is no key {index}: the counts have {length}");
            return Err(get_invalid(message));
        };
        let found = QraceCount {
            key: key.as_ptr(),
            count: *count,
        };
        // SAFETY: as the caller guarantees.
        unsafe { set(entry, "entry", found) }
    })
}

/// Frees counts. Passing null does nothing.
///
/// # Safety
///
/// `counts` must be null or a handle of counts that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_counts_free(counts: *mut QraceCounts) {
    // SAFETY: as the caller guarantees.
    unsafe { free(counts) }
}

impl QraceCounts {
    /// Counts with the keys C borrows from their handle.
    pub(crate) fn new(counts: Counts) -> Result<Self> {
        let mut entries = Vec::with_capacity(counts.len());
        for (key, count) in &counts {
            entries.push((get_c_string(key)?, *count));
        }
        Ok(Self { counts, entries })
    }
}

fn get_counts(entries: &[(&str, u64)]) -> Result<Counts> {
    let mut counts = Counts::new();
    for (key, count) in entries {
        if counts.insert((*key).to_owned(), *count).is_some() {
            return Err(get_invalid(format!("the key '{key}' is given twice")));
        }
    }
    Ok(counts)
}
