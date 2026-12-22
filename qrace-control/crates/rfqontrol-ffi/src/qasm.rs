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

use rfqontrol::compile_with;
use rfqontrol::qasm::parse;
use rfqontrol::schedule::{ConversionOptions, convert_to_schedule_with};

use crate::documents::{
    RfqCompiledInstructions, RfqConversionOptions, RfqDeviceConfig, RfqHardwareConfig, RfqSchedule,
    get, put,
};
use crate::error::{RfqStatus, run};
use crate::text::{get_text, set_json};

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
            convert_to_schedule_with(&parse(program)?, &options).map(RfqSchedule)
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
            compile_with(program, repetitions, &device.0, &hardware.0, &options)
                .map(RfqCompiledInstructions)
        })
    }
}

/// The options a handle holds, or the default ones if it is null.
///
/// # Safety
///
/// `options` must be null or a handle of conversion options.
unsafe fn get_options(options: *const RfqConversionOptions) -> ConversionOptions {
    // SAFETY: as the caller guarantees.
    let options = unsafe { options.as_ref() };
    options.map(|options| options.0.clone()).unwrap_or_default()
}
