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

//! What a device measured, bit by bit, as counts.

use std::collections::BTreeMap;
use std::ffi::c_char;

use crate::arrays::get_array;
use crate::circuit::QraceQuantumCircuit;
use crate::counts::QraceCounts;
use crate::error::{QraceStatus, run};
use crate::handles::{free, get, get_mut, put};
use crate::text::get_text;

/// What each bit of a circuit was measured as in every shot, by the name of the bit.
pub struct QraceMeasuredBits(BTreeMap<String, Vec<f64>>);

/// Makes measured bits with no bit in them.
///
/// On success `*measured` is a handle to free with `qrace_measured_bits_free`; on failure it
/// is null.
///
/// # Safety
///
/// `measured` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_measured_bits_new(
    measured: *mut *mut QraceMeasuredBits,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(measured, "measured", || {
            Ok(QraceMeasuredBits(BTreeMap::new()))
        })
    }
}

/// Sets what a bit was measured as: under its name, `c[0]`, a 0 or a 1 for every measurement into
/// it, shot by shot, as qrace-control gives it. The bits take a copy.
///
/// # Safety
///
/// `measured` must be a handle of measured bits that nothing else is using, `name` zero-terminated
/// text, and `values` must point to `value_count` numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_measured_bits_set(
    measured: *mut QraceMeasuredBits,
    name: *const c_char,
    values: *const f64,
    value_count: usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let bits = unsafe { get_mut(measured, "measured") }?;
        // SAFETY: as the caller guarantees.
        let name = unsafe { get_text(name, "name") }?;
        // SAFETY: as the caller guarantees.
        let values = unsafe { get_array(values, value_count, "values") }?;
        bits.0.insert(name.to_owned(), values.to_vec());
        Ok(())
    })
}

/// Counts what the bits of a circuit were at the end of each shot, under the keys a simulation
/// counts them under. The circuit is the one that ran: that of a fitted circuit.
///
/// On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null. A bit
/// that is measured into and has no values, or not as many as the others, is
/// `QRACE_INVALID_INPUT`. A circuit that measures into a bit, or sets one, in an `if` on what it
/// measures is `QRACE_UNSUPPORTED`.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, `measured` one of measured bits, and `counts` must
/// point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_get_counts_of_shots(
    circuit: *const QraceQuantumCircuit,
    measured: *const QraceMeasuredBits,
    counts: *mut *mut QraceCounts,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(counts, "counts", || {
            let handle = get(circuit, "circuit")?;
            let measured = get(measured, "measured")?;
            QraceCounts::new(qrace_sdk::get_counts_of_shots(
                &handle.circuit,
                &measured.0,
            )?)
        })
    }
}

/// Frees measured bits. Passing null does nothing.
///
/// # Safety
///
/// `measured` must be null or a handle of measured bits that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_measured_bits_free(measured: *mut QraceMeasuredBits) {
    // SAFETY: as the caller guarantees.
    unsafe { free(measured) }
}
