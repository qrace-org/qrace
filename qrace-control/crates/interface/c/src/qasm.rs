// This code is part of rfqontrol.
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

//! OpenQASM 3 programs over the C ABI.

use std::ffi::c_char;
use std::panic::AssertUnwindSafe;

use rfqontrol::qasm::parse;
use rfqontrol::schedule::{
    ConversionOptions, Input, LoopStrategy, convert_to_schedule_with, inspect_program,
};
use rfqontrol::{Result, compile_with};

use crate::documents::{
    RfqCompiledInstructions, RfqDeviceConfig, RfqHardwareConfig, RfqSchedule, free, get, put,
};
use crate::error::{RfqStatus, run};
use crate::operations::{get_invalid, get_variant};
use crate::text::{get_array, get_null_error, get_text, set_json};

/// The most dimensions an array input is given with.
const MAX_DIMENSIONS: usize = 32;

/// What an OpenQASM 3 program is given when it is converted: the values of its inputs, the files
/// it includes, how long `1dt` is and the device whose gates are timed.
pub struct RfqConversionOptions(ConversionOptions);

/// Parses an OpenQASM 3 program.
///
/// `*json` becomes the syntax tree, in the shape of the Python package `openqasm3`: each node
/// an object with its type under `node`. Free it with `rfq_free_string`.
///
/// # Safety
///
/// `qasm` must be a zero-terminated string. `json` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qasm_parse(qasm: *const c_char, json: *mut *mut c_char) -> RfqStatus {
    run(|| {
        // SAFETY: the caller guarantees it is a zero-terminated string.
        let program = unsafe { get_text(qasm, "qasm")? };
        let tree = parse(program)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &tree) }
    })
}

/// Reads what a program, and the files it includes, declare, without converting it.
///
/// `options` is null, or gives the files the program includes. `*json` becomes an object of
/// `qubit_registers` and `bit_registers` (each `name`, `size`, `is_global`),
/// `highest_hardware_qubit` (a number or null), `calibrations` (`name`, `qubits`,
/// `argument_count`, `has_result`), `externs` (`name`, `argument_count`) and `frames` (names).
/// Free it with
/// `rfq_free_string`.
///
/// # Safety
///
/// `qasm` must be a zero-terminated string, `options` null or a handle of conversion options, and
/// `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qasm_inspect(
    qasm: *const c_char,
    options: *const RfqConversionOptions,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(|| {
        // SAFETY: the caller guarantees it is a zero-terminated string.
        let program = unsafe { get_text(qasm, "qasm")? };
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_options(options) };
        let summary = inspect_program(program, &options.includes)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &summary) }
    })
}

/// Converts an OpenQASM 3 program to a schedule of gates that is run once, which
/// `rfq_compile_to_device` takes.
///
/// `options` is null, or the values of the program's inputs and the files it includes. On success
/// `*schedule` is a handle to free with `rfq_schedule_free`; on failure it is null.
///
/// # Safety
///
/// `qasm` must be a zero-terminated string, `options` null or a handle of conversion options, and
/// `schedule` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_convert_to_schedule(
    qasm: *const c_char,
    options: *const RfqConversionOptions,
    schedule: *mut *mut RfqSchedule,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(schedule, "schedule", || {
            let program = get_text(qasm, "qasm")?;
            let options = get_options(options);
            let tree = parse(program)?;
            let converted = convert_to_schedule_with(&tree, &options)?;
            Ok(RfqSchedule(converted))
        })
    }
}

/// Compiles an OpenQASM 3 program to instructions, to be run `repetitions` times.
///
/// `options` is null, or as for `rfq_convert_to_schedule`. On success `*compiled` is a handle to
/// free with `rfq_compiled_instructions_free`; on failure it is null.
///
/// # Safety
///
/// `qasm` must be a zero-terminated string, `device` and `hardware` handles of their types,
/// `options` null or a handle of conversion options, and `compiled` must point to memory a pointer
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_compile(
    qasm: *const c_char,
    device: *const RfqDeviceConfig,
    hardware: *const RfqHardwareConfig,
    repetitions: u32,
    options: *const RfqConversionOptions,
    compiled: *mut *mut RfqCompiledInstructions,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(compiled, "compiled", || {
            let program = get_text(qasm, "qasm")?;
            let (device, hardware) = (get(device, "device")?, get(hardware, "hardware")?);
            let options = get_options(options);
            let compiled = compile_with(program, repetitions, &device.0, &hardware.0, &options)?;
            RfqCompiledInstructions::new(compiled)
        })
    }
}

/// The options a handle holds, or the default ones if it is null.
///
/// # Safety
///
/// `options` must be null or a handle of conversion options.
pub(crate) unsafe fn get_options(options: *const RfqConversionOptions) -> ConversionOptions {
    // SAFETY: as the caller guarantees.
    match unsafe { options.as_ref() } {
        Some(options) => options.0.clone(),
        None => ConversionOptions::default(),
    }
}

/// Makes conversion options with nothing in them, to be given what a program takes with the
/// functions below. On success `*options` is a handle to free with `rfq_conversion_options_free`;
/// on failure it is null.
///
/// # Safety
///
/// `options` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_conversion_options_new(
    options: *mut *mut RfqConversionOptions,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(options, "options", || {
            Ok(RfqConversionOptions(ConversionOptions::default()))
        })
    }
}

/// Gives an `input` of the program that is a `bool`, or an array of them.
///
/// With no dimensions, `dimension_count` 0, the input is the one value of `values`. Else it is an
/// array of those dimensions, each at least 1, whose values are given one after the other, the
/// last dimension varying fastest, and `count` of them is the product of the dimensions. A name
/// that was given before is `RFQ_INVALID_INPUT`.
///
/// # Safety
///
/// `options` must be a handle of conversion options nothing else is using, `name` a
/// zero-terminated string, `values` an array of `count` values and `dimensions` one of
/// `dimension_count`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_conversion_options_add_bools(
    options: *mut RfqConversionOptions,
    name: *const c_char,
    values: *const bool,
    count: usize,
    dimensions: *const usize,
    dimension_count: usize,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        add_input(options, name, dimensions, dimension_count, || {
            let values = get_array(values, count, "values")?;
            Ok(values.iter().map(|value| Input::Bool(*value)).collect())
        })
    }
}

/// Gives an `input` of the program that is a whole number, or an array of them, as
/// `rfq_conversion_options_add_bools` does a `bool`.
///
/// # Safety
///
/// As for `rfq_conversion_options_add_bools`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_conversion_options_add_integers(
    options: *mut RfqConversionOptions,
    name: *const c_char,
    values: *const i64,
    count: usize,
    dimensions: *const usize,
    dimension_count: usize,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        add_input(options, name, dimensions, dimension_count, || {
            let values = get_array(values, count, "values")?;
            Ok(values.iter().map(|value| Input::Integer(*value)).collect())
        })
    }
}

/// Gives an `input` of the program that is a number, a duration in seconds among them, or an
/// array of them, as `rfq_conversion_options_add_bools` does a `bool`. A value that is not finite
/// is `RFQ_INVALID_INPUT`.
///
/// # Safety
///
/// As for `rfq_conversion_options_add_bools`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_conversion_options_add_floats(
    options: *mut RfqConversionOptions,
    name: *const c_char,
    values: *const f64,
    count: usize,
    dimensions: *const usize,
    dimension_count: usize,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        add_input(options, name, dimensions, dimension_count, || {
            let values = get_array(values, count, "values")?;
            if values.iter().any(|value| !value.is_finite()) {
                return Err(get_invalid(
                    "a value of an input is not a number".to_owned(),
                ));
            }
            Ok(values.iter().map(|value| Input::Float(*value)).collect())
        })
    }
}

/// Gives the text of a file the program includes, by the name it is included as. A name that was
/// given before is `RFQ_INVALID_INPUT`.
///
/// # Safety
///
/// `options` must be a handle of conversion options nothing else is using, and `name` and `text`
/// zero-terminated strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_conversion_options_add_include(
    options: *mut RfqConversionOptions,
    name: *const c_char,
    text: *const c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let (options, name, text) = unsafe {
            (
                get_options_mut(options)?,
                get_text(name, "name")?,
                get_text(text, "text")?,
            )
        };
        if options.includes.contains_key(name) {
            return Err(get_invalid(format!("the file '{name}' is given twice")));
        }
        options.includes.insert(name.to_owned(), text.to_owned());
        Ok(())
    }))
}

/// Says how long `1dt` is, in seconds. What is not above 0 is refused by what converts with the
/// options.
///
/// # Safety
///
/// `options` must be a handle of conversion options nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_conversion_options_set_time_step(
    options: *mut RfqConversionOptions,
    time_step: f64,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        unsafe { get_options_mut(options) }?.time_step = Some(time_step);
        Ok(())
    }))
}

/// Sets the most operations the schedule may have; a program that needs more is
/// `RFQ_STATUS_UNSUPPORTED`.
///
/// # Safety
///
/// `options` must be a handle of conversion options nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_conversion_options_set_max_operations(
    options: *mut RfqConversionOptions,
    max_operations: u64,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        unsafe { get_options_mut(options) }?.max_operations = Some(max_operations);
        Ok(())
    }))
}

/// Gives the device the program is for, which says how long its gates take: a `durationof` or a
/// `stretch` of them needs it, to be converted or to have its outputs worked out. `rfq_compile`
/// uses the device it compiles for, whatever is given here. The options keep a copy.
///
/// # Safety
///
/// `options` must be a handle of conversion options nothing else is using, and `device` a handle
/// of a device configuration.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_conversion_options_set_device(
    options: *mut RfqConversionOptions,
    device: *const RfqDeviceConfig,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let (options, device) = unsafe { (get_options_mut(options)?, get(device, "device")?) };
        options.device = Some(device.0.clone());
        Ok(())
    }))
}

/// Says how a `for` over a range is converted whose passes differ only in what a loop of the
/// instrument can step: `strategy` is an `RfqLoopStrategy`. It is such a loop unless the
/// strategy is `RFQ_LOOP_STRATEGY_UNROLLED`, which writes every loop out, pass after pass.
///
/// # Safety
///
/// `options` must be a handle of conversion options nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_conversion_options_set_loop_strategy(
    options: *mut RfqConversionOptions,
    strategy: u32,
) -> RfqStatus {
    let strategies = [LoopStrategy::Realtime, LoopStrategy::Unrolled];
    run(AssertUnwindSafe(|| {
        let strategy = get_variant(strategy, "strategy", &strategies)?;
        // SAFETY: as the caller guarantees.
        unsafe { get_options_mut(options) }?.loop_strategy = strategy;
        Ok(())
    }))
}

/// Frees conversion options. Passing null does nothing.
///
/// # Safety
///
/// `options` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_conversion_options_free(options: *mut RfqConversionOptions) {
    // SAFETY: as the caller guarantees.
    unsafe { free(options) }
}

/// The options of a handle, to change.
///
/// # Safety
///
/// `options` must be null or a handle of conversion options that outlives `'a` and that nothing
/// else is using.
// The lifetime `'a` is how long the borrow lasts. The compiler cannot see it behind a raw
// pointer, so the caller of this function answers for it.
unsafe fn get_options_mut<'a>(
    options: *mut RfqConversionOptions,
) -> Result<&'a mut ConversionOptions> {
    // SAFETY: as the caller guarantees.
    let Some(handle) = (unsafe { options.as_mut() }) else {
        return Err(get_null_error("options"));
    };
    Ok(&mut handle.0)
}

/// Gives the input `name` the values `read` returns, shaped by the dimensions.
///
/// # Safety
///
/// `options`, `name` and `dimensions` must be as `rfq_conversion_options_add_bools` requires.
unsafe fn add_input(
    options: *mut RfqConversionOptions,
    name: *const c_char,
    dimensions: *const usize,
    dimension_count: usize,
    read: impl FnOnce() -> Result<Vec<Input>>,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let (options, name, dimensions) = unsafe {
            (
                get_options_mut(options)?,
                get_text(name, "name")?,
                get_array(dimensions, dimension_count, "dimensions")?,
            )
        };
        let input = get_shaped_input(name, read()?, dimensions)?;
        if options.inputs.contains_key(name) {
            return Err(get_invalid(format!("the input '{name}' is given twice")));
        }
        options.inputs.insert(name.to_owned(), input);
        Ok(())
    }))
}

/// The values as one input: the value itself with no dimensions, else lists in lists.
fn get_shaped_input(name: &str, mut values: Vec<Input>, dimensions: &[usize]) -> Result<Input> {
    let count = values.len();
    if !is_shape_of(dimensions, count) {
        return Err(get_invalid(format!(
            "the input '{name}' has {count} values, which are not an array of the dimensions \
             {dimensions:?}, each at least 1"
        )));
    }
    let Some((&outermost, inner)) = dimensions.split_first() else {
        return Ok(values.remove(0));
    };
    for &length in inner.iter().rev() {
        values = group_into_arrays(values, length);
    }
    debug_assert_eq!(values.len(), outermost);
    Ok(Input::Array(values))
}

/// Whether an array of these dimensions holds `count` values.
fn is_shape_of(dimensions: &[usize], count: usize) -> bool {
    if dimensions.len() > MAX_DIMENSIONS || dimensions.contains(&0) {
        return false;
    }
    let mut product = 1_usize;
    for &length in dimensions {
        // `checked_mul` gives `None` where the product is too large for a `usize`.
        let Some(larger) = product.checked_mul(length) else {
            return false;
        };
        product = larger;
    }
    product == count
}

/// Each run of `length` values as one array.
fn group_into_arrays(values: Vec<Input>, length: usize) -> Vec<Input> {
    let mut arrays = Vec::with_capacity(values.len() / length);
    let mut rest = values.into_iter();
    while rest.len() > 0 {
        // `by_ref` lets `take` use up `length` values of `rest` and leave the others in it.
        let array = rest.by_ref().take(length).collect();
        arrays.push(Input::Array(array));
    }
    arrays
}
