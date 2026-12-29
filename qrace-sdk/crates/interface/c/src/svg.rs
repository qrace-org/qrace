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

//! A circuit and counts drawn as SVG, and how they are to be drawn.

use std::ffi::c_char;

use qrace_sdk::{HistogramOptions, Result, SvgOptions, Theme};

use crate::circuit::QraceQuantumCircuit;
use crate::counts::QraceCounts;
use crate::draw::get_fold;
use crate::error::{QraceStatus, get_invalid, run};
use crate::handles::{free, get, get_mut, put};
use crate::text::put_text;

/// The largest scale a drawing is given: past it, its size is no number a page can use.
const MAX_SCALE: f64 = 1000.0;

/// The page a drawing is made for.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceTheme {
    /// Dark lines on white.
    QRACE_THEME_LIGHT = 0,
    /// Light lines on near black.
    QRACE_THEME_DARK = 1,
}

/// How a circuit is drawn as SVG. Each option is set by a function of its own.
pub struct QraceSvgOptions(SvgOptions);

/// How counts are drawn as SVG. Each option is set by a function of its own.
pub struct QraceHistogramOptions(HistogramOptions);

/// Makes the options an SVG drawing has unless told otherwise: rows of at most 25 columns, in
/// its own size, for a light page.
///
/// On success `*options` is a handle to free with `qrace_svg_options_free`; on failure it is
/// null.
///
/// # Safety
///
/// `options` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_svg_options_new(options: *mut *mut QraceSvgOptions) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(options, "options", || {
            Ok(QraceSvgOptions(SvgOptions::default()))
        })
    }
}

/// Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
/// marked with `»` and `«`. A `fold` of -1 is for one row as long as the circuit.
///
/// # Safety
///
/// `options` must be a handle of SVG options that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_svg_options_set_fold(
    options: *mut QraceSvgOptions,
    fold: i32,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_mut(options, "options") }?;
        options.0.fold = get_fold(fold)?;
        Ok(())
    })
}

/// Sets how many times its own size the drawing is shown at: 2 for twice as large. A scale
/// that is not above 0, or is above 1000, is refused.
///
/// # Safety
///
/// `options` must be a handle of SVG options that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_svg_options_set_scale(
    options: *mut QraceSvgOptions,
    scale: f64,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_mut(options, "options") }?;
        options.0.scale = get_scale(scale)?;
        Ok(())
    })
}

/// Sets whether the drawing is for a light page or a dark one.
///
/// # Safety
///
/// `options` must be a handle of SVG options that nothing else is using, and `theme` one of
/// `QraceTheme`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_svg_options_set_theme(
    options: *mut QraceSvgOptions,
    theme: QraceTheme,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_mut(options, "options") }?;
        options.0.theme = get_theme(theme);
        Ok(())
    })
}

/// Draws a circuit as the text of an SVG file, for a page: one `<svg>` element that needs no
/// other file, with in each column what `qrace_draw` has in it.
///
/// `options` is null, or how to draw it. On success `*svg` is text to free with
/// `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn
/// with both its sides.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, `options` null or a handle of SVG options, and
/// `svg` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_draw_svg(
    circuit: *const QraceQuantumCircuit,
    options: *const QraceSvgOptions,
    svg: *mut *mut c_char,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put_text(svg, "svg", || {
            let handle = get(circuit, "circuit")?;
            let options = match options.as_ref() {
                Some(options) => options.0.clone(),
                None => SvgOptions::default(),
            };
            qrace_sdk::draw_svg(&handle.circuit, &options)
        })
    }
}

/// Frees SVG options. Passing null does nothing.
///
/// # Safety
///
/// `options` must be null or a handle of SVG options that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_svg_options_free(options: *mut QraceSvgOptions) {
    // SAFETY: as the caller guarantees.
    unsafe { free(options) }
}

/// Makes the options a histogram has unless told otherwise: its own size, for a light page.
///
/// On success `*options` is a handle to free with `qrace_histogram_options_free`; on failure it
/// is null.
///
/// # Safety
///
/// `options` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_histogram_options_new(
    options: *mut *mut QraceHistogramOptions,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(options, "options", || {
            Ok(QraceHistogramOptions(HistogramOptions::default()))
        })
    }
}

/// Sets how many times its own size the chart is shown at: 2 for twice as large. A scale that
/// is not above 0, or is above 1000, is refused.
///
/// # Safety
///
/// `options` must be a handle of histogram options that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_histogram_options_set_scale(
    options: *mut QraceHistogramOptions,
    scale: f64,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_mut(options, "options") }?;
        options.0.scale = get_scale(scale)?;
        Ok(())
    })
}

/// Sets whether the chart is for a light page or a dark one.
///
/// # Safety
///
/// `options` must be a handle of histogram options that nothing else is using, and `theme` one
/// of `QraceTheme`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_histogram_options_set_theme(
    options: *mut QraceHistogramOptions,
    theme: QraceTheme,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_mut(options, "options") }?;
        options.0.theme = get_theme(theme);
        Ok(())
    })
}

/// Draws counts as the text of an SVG file: a bar for each key in the order of the keys, as
/// high as its count. It is one `<svg>` element that needs no other file.
///
/// `options` is null, or how to draw it. On success `*svg` is text to free with
/// `qrace_free_string`; on failure it is null.
///
/// # Safety
///
/// `counts` must be a handle of counts, `options` null or a handle of histogram options, and
/// `svg` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_draw_histogram_svg(
    counts: *const QraceCounts,
    options: *const QraceHistogramOptions,
    svg: *mut *mut c_char,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put_text(svg, "svg", || {
            let handle = get(counts, "counts")?;
            let options = match options.as_ref() {
                Some(options) => options.0.clone(),
                None => HistogramOptions::default(),
            };
            Ok(qrace_sdk::draw_histogram_svg(&handle.counts, &options))
        })
    }
}

/// Frees histogram options. Passing null does nothing.
///
/// # Safety
///
/// `options` must be null or a handle of histogram options that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_histogram_options_free(options: *mut QraceHistogramOptions) {
    // SAFETY: as the caller guarantees.
    unsafe { free(options) }
}

/// A scale, unless nothing can be shown at it.
fn get_scale(scale: f64) -> Result<f64> {
    if scale > 0.0 && scale <= MAX_SCALE {
        return Ok(scale);
    }
    let message = format!("a scale is above 0 and at most {MAX_SCALE}, and is given as {scale}");
    Err(get_invalid(message))
}

/// The theme a value of the C enum names.
fn get_theme(theme: QraceTheme) -> Theme {
    match theme {
        QraceTheme::QRACE_THEME_LIGHT => Theme::Light,
        QraceTheme::QRACE_THEME_DARK => Theme::Dark,
    }
}
