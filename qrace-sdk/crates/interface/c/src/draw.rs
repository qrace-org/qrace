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

//! A circuit drawn as text, and how it is to be drawn.

use std::ffi::c_char;

use qrace_sdk::{DrawOptions, Result};

use crate::circuit::QraceQuantumCircuit;
use crate::error::{QraceStatus, get_invalid, run};
use crate::handles::{free, get, get_mut, put};
use crate::text::put_text;

/// The fold that is for lines as long as the circuit, as in Qiskit.
const NO_FOLD: i32 = -1;

/// How a circuit is drawn.
///
/// Each option is set by a function of its own, so that an option added later is one more
/// function, and a caller of the ones there are is not changed.
pub struct QraceDrawOptions(DrawOptions);

/// Makes the options a drawing has unless told otherwise: lines of at most 80 characters.
///
/// On success `*options` is a handle to free with `qrace_draw_options_free`; on failure it is
/// null.
///
/// # Safety
///
/// `options` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_draw_options_new(
    options: *mut *mut QraceDrawOptions,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(options, "options", || {
            Ok(QraceDrawOptions(DrawOptions::default()))
        })
    }
}

/// Sets the most characters a line has: a longer drawing goes on below, marked with `»` and
/// `«`. A `fold` of -1 is for lines as long as the circuit.
///
/// # Safety
///
/// `options` must be a handle of draw options that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_draw_options_set_fold(
    options: *mut QraceDrawOptions,
    fold: i32,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_mut(options, "options") }?;
        options.0.fold = get_fold(fold)?;
        Ok(())
    })
}

/// Draws a circuit as text for a terminal, as Qiskit draws one: a line a qubit, a double line
/// a register of bits. Each line ends with a line break.
///
/// `options` is null, or how to draw it. On success `*drawing` is text to free with
/// `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn
/// with both its sides.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, `options` null or a handle of draw options, and
/// `drawing` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_draw(
    circuit: *const QraceQuantumCircuit,
    options: *const QraceDrawOptions,
    drawing: *mut *mut c_char,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put_text(drawing, "drawing", || {
            let handle = get(circuit, "circuit")?;
            let options = get_options(options);
            qrace_sdk::draw(&handle.circuit, &options)
        })
    }
}

/// Frees draw options. Passing null does nothing.
///
/// # Safety
///
/// `options` must be null or a handle of draw options that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_draw_options_free(options: *mut QraceDrawOptions) {
    // SAFETY: as the caller guarantees.
    unsafe { free(options) }
}

/// A fold as Rust has it: `None` where C says -1.
pub(crate) fn get_fold(fold: i32) -> Result<Option<usize>> {
    if fold == NO_FOLD {
        return Ok(None);
    }
    match usize::try_from(fold) {
        Ok(fold) => Ok(Some(fold)),
        Err(_) => {
            let message = format!("a fold is 0 or more, or -1 for none, and is given as {fold}");
            Err(get_invalid(message))
        }
    }
}

/// The options a handle holds, or the ones a drawing has unless told otherwise if it is null.
///
/// # Safety
///
/// `options` must be null or a handle of draw options.
unsafe fn get_options(options: *const QraceDrawOptions) -> DrawOptions {
    // SAFETY: as the caller guarantees.
    match unsafe { options.as_ref() } {
        Some(options) => options.0.clone(),
        None => DrawOptions::default(),
    }
}
