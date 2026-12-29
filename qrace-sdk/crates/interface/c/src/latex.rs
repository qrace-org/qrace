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

//! A circuit drawn as LaTeX, and how it is to be drawn.

use std::ffi::c_char;

use qrace_sdk::LatexOptions;

use crate::circuit::QraceQuantumCircuit;
use crate::draw::get_fold;
use crate::error::{QraceStatus, run};
use crate::handles::{free, get, get_mut, put};
use crate::text::put_text;

/// How a circuit is drawn as LaTeX. Each option is set by a function of its own.
pub struct QraceLatexOptions(LatexOptions);

/// Makes the options a LaTeX drawing has unless told otherwise: rows of at most 25 columns.
///
/// On success `*options` is a handle to free with `qrace_latex_options_free`; on failure it is
/// null.
///
/// # Safety
///
/// `options` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_latex_options_new(
    options: *mut *mut QraceLatexOptions,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(options, "options", || {
            Ok(QraceLatexOptions(LatexOptions::default()))
        })
    }
}

/// Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
/// marked with `…`. A `fold` of -1 is for one row as long as the circuit.
///
/// # Safety
///
/// `options` must be a handle of LaTeX options that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_latex_options_set_fold(
    options: *mut QraceLatexOptions,
    fold: i32,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_mut(options, "options") }?;
        options.0.fold = get_fold(fold)?;
        Ok(())
    })
}

/// Draws a circuit as the text of a LaTeX file, for a paper, with in each column what `qrace_draw`
/// has in it. It uses the package quantikz, of version 1 or later.
///
/// `options` is null, or how to draw it. On success `*latex` is text to free with
/// `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn with both its
/// sides.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, `options` null or a handle of LaTeX options, and
/// `latex` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_draw_latex(
    circuit: *const QraceQuantumCircuit,
    options: *const QraceLatexOptions,
    latex: *mut *mut c_char,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put_text(latex, "latex", || {
            let handle = get(circuit, "circuit")?;
            let options = match options.as_ref() {
                Some(options) => options.0.clone(),
                None => LatexOptions::default(),
            };
            qrace_sdk::draw_latex(&handle.circuit, &options)
        })
    }
}

/// Frees LaTeX options. Passing null does nothing.
///
/// # Safety
///
/// `options` must be null or a handle of LaTeX options that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_latex_options_free(options: *mut QraceLatexOptions) {
    // SAFETY: as the caller guarantees.
    unsafe { free(options) }
}
