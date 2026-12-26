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

//! The counts of a simulation, read key by key.

use std::ffi::{CString, c_char};

use alqontrol::{Counts, Result};

use crate::error::{AlqStatus, run};
use crate::handles::{free, get, set};
use crate::text::{get_c_string, get_invalid};

/// How many shots measured each value of the bits, in the order of the values as text.
pub struct AlqCounts {
    /// Each key as C reads text, which an `AlqCount` points to, and its count.
    entries: Vec<(CString, u64)>,
}

/// One value of the bits, and how many shots measured it.
#[repr(C)]
#[derive(Debug)]
pub struct AlqCount {
    /// The value as Qiskit writes it: a character a bit, the first bit of a register last, and
    /// the registers apart by a space, the first register last. Zero-terminated text the counts
    /// own, valid until the counts are freed.
    pub key: *const c_char,
    pub count: u64,
}

/// Writes to `*count` how many values of the bits were measured: how many keys the counts
/// have.
///
/// # Safety
///
/// `counts` must be a handle of counts, and `count` must point to memory a `size_t` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_counts_get_count(
    counts: *const AlqCounts,
    count: *mut usize,
) -> AlqStatus {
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
/// `counts` must be a handle of counts, and `entry` must point to memory an `AlqCount` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_counts_get(
    counts: *const AlqCounts,
    index: usize,
    entry: *mut AlqCount,
) -> AlqStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let counts = unsafe { get(counts, "counts") }?;
        let Some((key, count)) = counts.entries.get(index) else {
            let length = counts.entries.len();
            let message = format!("there is no key {index}: the counts have {length}");
            return Err(get_invalid(message));
        };
        let found = AlqCount {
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
pub unsafe extern "C" fn alq_counts_free(counts: *mut AlqCounts) {
    // SAFETY: as the caller guarantees.
    unsafe { free(counts) }
}

impl AlqCounts {
    pub(crate) fn new(counts: &Counts) -> Result<Self> {
        let mut entries = Vec::with_capacity(counts.len());
        for (key, count) in counts {
            entries.push((get_c_string(key)?, *count));
        }
        Ok(Self { entries })
    }
}
