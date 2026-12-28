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

//! The `output` variables of a program, worked out from what a run measured, as typed arrays.

use std::collections::BTreeMap;
use std::ffi::{CString, c_char};
use std::panic::AssertUnwindSafe;
use std::ptr;

use rfqontrol::schedule::{OutputResult, OutputType, OutputValues};
use rfqontrol::{Error, compute_outputs};

use crate::answers::get_index_error;
use crate::documents::{free, get, put};
use crate::error::{RfqStatus, run};
use crate::qasm::{RfqConversionOptions, get_options};
use crate::results::{RfqAcquisitionResult, get_start, read_results};
use crate::text::{get_c_string, get_null_error, get_text};

/// The type an `output` is declared with, or the type of its elements.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqOutputType {
    RFQ_OUTPUT_BOOL = 0,
    RFQ_OUTPUT_INT = 1,
    RFQ_OUTPUT_UINT = 2,
    RFQ_OUTPUT_FLOAT = 3,
    /// In radians.
    RFQ_OUTPUT_ANGLE = 4,
    RFQ_OUTPUT_BIT = 5,
}

/// What one `output` is in each repetition. Its pointers are into an `RfqOutputs`, and valid
/// until that is freed.
#[repr(C)]
#[derive(Debug)]
pub struct RfqOutput {
    /// The name of the variable, zero-terminated.
    pub name: *const c_char,
    pub output_type: RfqOutputType,
    /// The width in bits an int or a uint is declared with; 0 if none.
    pub width: u32,
    /// None for one value; the size of a register of bits, or the dimensions of an array.
    pub shape: *const usize,
    pub dimension_count: usize,
    /// How many values there are: the repetitions times the elements of the shape.
    pub length: usize,
    /// The values repetition by repetition, elements in the order of their indexes, the last
    /// changing first. One of these is set, by the type: `bools` for bool and bit, `integers`
    /// for int and uint, `floats` for float and angle. The others are null.
    pub bools: *const bool,
    pub integers: *const i64,
    pub floats: *const f64,
}

/// The outputs of a program, by name, from `rfq_compute_outputs`.
pub struct RfqOutputs {
    entries: Vec<(CString, OutputResult)>,
}

impl RfqOutputs {
    /// Keeps the outputs, each with its name as C reads it.
    fn new(outputs: BTreeMap<String, OutputResult>) -> Result<Self, Error> {
        let entries = outputs
            .into_iter()
            .map(|(name, output)| Ok((get_c_string(&name)?, output)))
            .collect::<Result<_, Error>>()?;
        Ok(Self { entries })
    }
}

/// Works out the `output` variables of an OpenQASM 3 program from what a run of it measured.
///
/// `results` are `count` acquisition labels and what they measured, as `rfq_results_get` writes
/// them, of all the clusters that ran the program; `repetitions` is what it was compiled for,
/// and `options` is null or those it was compiled with. On success `*outputs` is a handle to
/// free with `rfq_outputs_free`; on failure it is null.
///
/// # Safety
///
/// `qasm` must be a zero-terminated string, `options` null or a handle of conversion options,
/// `results` as for `rfq_qblox_join_bits`, and `outputs` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_compute_outputs(
    qasm: *const c_char,
    options: *const RfqConversionOptions,
    results: *const RfqAcquisitionResult,
    count: usize,
    repetitions: u32,
    outputs: *mut *mut RfqOutputs,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(outputs, "outputs", || {
            let program = get_text(qasm, "qasm")?;
            let results = read_results(results, count)?;
            let options = get_options(options);
            let outputs = compute_outputs(program, &results, repetitions, &options)?;
            RfqOutputs::new(outputs)
        })
    }
}

/// Writes to `*count` how many outputs there are.
///
/// # Safety
///
/// `outputs` must be a handle from `rfq_compute_outputs`, and `count` must point to memory a
/// `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_outputs_get_count(
    outputs: *const RfqOutputs,
    count: *mut usize,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let outputs = unsafe { get(outputs, "outputs") }?;
        if count.is_null() {
            return Err(get_null_error("count"));
        }
        // SAFETY: `count` is not null, and the caller guarantees it can be written to.
        unsafe { count.write(outputs.entries.len()) };
        Ok(())
    }))
}

/// Writes to `*output` the output at `index`, from 0; they are in the order of their names as
/// strings. Its pointers are valid until the outputs are freed.
///
/// # Safety
///
/// `outputs` must be a handle from `rfq_compute_outputs`, and `output` must point to memory an
/// `RfqOutput` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_outputs_get(
    outputs: *const RfqOutputs,
    index: usize,
    output: *mut RfqOutput,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let outputs = unsafe { get(outputs, "outputs") }?;
        if output.is_null() {
            return Err(get_null_error("output"));
        }
        let (name, result) = outputs
            .entries
            .get(index)
            .ok_or_else(|| get_index_error(index, "outputs are", outputs.entries.len()))?;
        // SAFETY: `output` is not null, and the caller guarantees it can be written to.
        unsafe { output.write(get_output(name, result)) };
        Ok(())
    }))
}

/// Frees outputs. Passing null does nothing.
///
/// # Safety
///
/// `outputs` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_outputs_free(outputs: *mut RfqOutputs) {
    // SAFETY: as the caller guarantees.
    unsafe { free(outputs) }
}

/// One output as C reads it, with pointers into `name` and `result`.
fn get_output(name: &CString, result: &OutputResult) -> RfqOutput {
    let mut output = RfqOutput {
        name: name.as_ptr(),
        output_type: get_output_type(result.kind),
        width: result.width.unwrap_or(0),
        shape: get_start(&result.shape),
        dimension_count: result.shape.len(),
        length: 0,
        bools: ptr::null(),
        integers: ptr::null(),
        floats: ptr::null(),
    };
    match &result.values {
        OutputValues::Bool(values) => {
            (output.bools, output.length) = (get_start(values), values.len());
        }
        OutputValues::Int(values) => {
            (output.integers, output.length) = (get_start(values), values.len());
        }
        OutputValues::Float(values) => {
            (output.floats, output.length) = (get_start(values), values.len());
        }
    }
    output
}

/// The type of an output as the C ABI numbers it.
fn get_output_type(output_type: OutputType) -> RfqOutputType {
    match output_type {
        OutputType::Bool => RfqOutputType::RFQ_OUTPUT_BOOL,
        OutputType::Int => RfqOutputType::RFQ_OUTPUT_INT,
        OutputType::Uint => RfqOutputType::RFQ_OUTPUT_UINT,
        OutputType::Float => RfqOutputType::RFQ_OUTPUT_FLOAT,
        OutputType::Angle => RfqOutputType::RFQ_OUTPUT_ANGLE,
        OutputType::Bit => RfqOutputType::RFQ_OUTPUT_BIT,
    }
}
