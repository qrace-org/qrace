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

//! What a run measured, as arrays a caller reads in place: no text to write and to parse.

use std::collections::BTreeMap;
use std::ffi::{CString, c_char};
use std::panic::AssertUnwindSafe;
use std::ptr;

use rfqontrol::qblox::{
    AcquisitionProtocol, AcquisitionResult, AcquisitionValues, BinMode, join_bits,
};
use rfqontrol::schedule::Complex64;
use rfqontrol::{Error, ErrorKind};

use crate::answers::get_index_error;
use crate::documents::{free, get, put};
use crate::error::{RfqStatus, run};
use crate::text::{get_array, get_null_error, get_text};

/// How an acquisition was made.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqAcquisitionProtocol {
    RFQ_SSB_INTEGRATION_COMPLEX = 0,
    RFQ_NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION = 1,
    RFQ_THRESHOLDED_IQ_INTEGRATION = 2,
    RFQ_TRACE = 3,
    RFQ_TRIGGER_COUNT = 4,
    RFQ_THRESHOLDED_TRIGGER_COUNT = 5,
    RFQ_TIMETAG = 6,
    RFQ_TIMETAG_TRACE = 7,
}

/// What repeating the schedule did to an acquisition.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqBinMode {
    RFQ_BIN_MODE_AVERAGE = 0,
    RFQ_BIN_MODE_APPEND = 1,
    RFQ_BIN_MODE_DISTRIBUTION = 2,
}

/// Which arrays of an `RfqAcquisitionResult` hold its values.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqValuesKind {
    /// Points in the IQ plane: `values` is I and `imaginary` is Q.
    RFQ_VALUES_IQ = 0,
    /// 0 or 1 per value, or the fraction that were 1: `values`.
    RFQ_VALUES_THRESHOLDED = 1,
    /// Counts of triggers: `values`.
    RFQ_VALUES_COUNTS = 2,
    /// How many repetitions had each count of triggers: `counts` and `occurrences`.
    RFQ_VALUES_DISTRIBUTION = 3,
    /// Times of time tags, in nanoseconds: `values`.
    RFQ_VALUES_TIMES = 4,
    /// The times of the triggers of each window, in nanoseconds, one after the other in
    /// `values`: window `k` ends before `trace_ends[k]`.
    RFQ_VALUES_TIME_TRACES = 5,
}

/// What one acquisition label measured. Its pointers are into an `RfqResults`, and valid until
/// that is freed; those of arrays a kind of values does not use are null, with a length of 0. A
/// value nothing was acquired for is NaN.
#[repr(C)]
#[derive(Debug)]
pub struct RfqAcquisitionResult {
    /// The acquisition label, zero-terminated.
    pub label: *const c_char,
    pub protocol: RfqAcquisitionProtocol,
    pub bin_mode: RfqBinMode,
    /// How many repetitions the values hold: 1 if they were averaged into one.
    pub repetitions: u32,
    pub kind: RfqValuesKind,
    /// The values, or the I of points in the IQ plane.
    pub values: *const f64,
    /// The Q of points in the IQ plane, as many as `values`.
    pub imaginary: *const f64,
    pub length: usize,
    /// Of a distribution: each count of triggers, and how many repetitions had it.
    pub counts: *const u32,
    pub occurrences: *const u32,
    pub distribution_length: usize,
    /// Of time traces: where each window's times end in `values`.
    pub trace_ends: *const usize,
    pub trace_count: usize,
}

/// What a run measured, by acquisition label, from `rfq_qblox_get_results`.
pub struct RfqResults {
    entries: Vec<Entry>,
}

/// One label's values, laid out as `RfqAcquisitionResult` points to them.
struct Entry {
    label: CString,
    protocol: RfqAcquisitionProtocol,
    bin_mode: RfqBinMode,
    repetitions: u32,
    kind: RfqValuesKind,
    values: Vec<f64>,
    imaginary: Vec<f64>,
    counts: Vec<u32>,
    occurrences: Vec<u32>,
    trace_ends: Vec<usize>,
}

impl RfqResults {
    pub(crate) fn new(results: BTreeMap<String, AcquisitionResult>) -> Result<Self, Error> {
        let entries = results
            .iter()
            .map(|(label, result)| get_entry(label, result))
            .collect::<Result<_, _>>()?;
        Ok(Self { entries })
    }
}

fn get_entry(label: &str, result: &AcquisitionResult) -> Result<Entry, Error> {
    let label = CString::new(label).map_err(|_| {
        Error::new(
            ErrorKind::InvalidInput,
            format!("the acquisition label {label:?} holds a zero byte"),
        )
    })?;
    let mut entry = Entry {
        label,
        protocol: get_protocol(result.protocol),
        bin_mode: match result.bin_mode {
            BinMode::Average => RfqBinMode::RFQ_BIN_MODE_AVERAGE,
            BinMode::Append => RfqBinMode::RFQ_BIN_MODE_APPEND,
            BinMode::Distribution => RfqBinMode::RFQ_BIN_MODE_DISTRIBUTION,
        },
        repetitions: result.repetitions,
        kind: RfqValuesKind::RFQ_VALUES_IQ,
        values: Vec::new(),
        imaginary: Vec::new(),
        counts: Vec::new(),
        occurrences: Vec::new(),
        trace_ends: Vec::new(),
    };
    match &result.values {
        AcquisitionValues::Iq(points) => {
            entry.values = points.iter().map(|point| point.re).collect();
            entry.imaginary = points.iter().map(|point| point.im).collect();
        }
        AcquisitionValues::Thresholded(values) => {
            entry.kind = RfqValuesKind::RFQ_VALUES_THRESHOLDED;
            entry.values = values.clone();
        }
        AcquisitionValues::Counts(values) => {
            entry.kind = RfqValuesKind::RFQ_VALUES_COUNTS;
            entry.values = values.clone();
        }
        AcquisitionValues::Distribution {
            counts,
            occurrences,
        } => {
            entry.kind = RfqValuesKind::RFQ_VALUES_DISTRIBUTION;
            entry.counts = counts.clone();
            entry.occurrences = occurrences.clone();
        }
        AcquisitionValues::Times(values) => {
            entry.kind = RfqValuesKind::RFQ_VALUES_TIMES;
            entry.values = values.clone();
        }
        AcquisitionValues::TimeTraces(traces) => {
            entry.kind = RfqValuesKind::RFQ_VALUES_TIME_TRACES;
            for trace in traces {
                entry.values.extend_from_slice(trace);
                entry.trace_ends.push(entry.values.len());
            }
        }
    }
    Ok(entry)
}

fn get_protocol(protocol: AcquisitionProtocol) -> RfqAcquisitionProtocol {
    use RfqAcquisitionProtocol::*;
    match protocol {
        AcquisitionProtocol::SsbIntegrationComplex => RFQ_SSB_INTEGRATION_COMPLEX,
        AcquisitionProtocol::NumericalSeparatedWeightedIntegration => {
            RFQ_NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION
        }
        AcquisitionProtocol::ThresholdedIqIntegration => RFQ_THRESHOLDED_IQ_INTEGRATION,
        AcquisitionProtocol::Trace => RFQ_TRACE,
        AcquisitionProtocol::TriggerCount => RFQ_TRIGGER_COUNT,
        AcquisitionProtocol::ThresholdedTriggerCount => RFQ_THRESHOLDED_TRIGGER_COUNT,
        AcquisitionProtocol::Timetag => RFQ_TIMETAG,
        AcquisitionProtocol::TimetagTrace => RFQ_TIMETAG_TRACE,
    }
}

/// A pointer to the start of an array, or null if it is empty.
pub(crate) fn get_start<T>(values: &[T]) -> *const T {
    if values.is_empty() {
        ptr::null()
    } else {
        values.as_ptr()
    }
}

/// Writes to `*count` how many acquisition labels the results hold.
///
/// # Safety
///
/// `results` must be a handle from `rfq_qblox_get_results`, and `count` must point to memory a
/// `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_results_get_count(
    results: *const RfqResults,
    count: *mut usize,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let results = unsafe { get(results, "results") }?;
        if count.is_null() {
            return Err(get_null_error("count"));
        }
        // SAFETY: `count` is not null, and the caller guarantees it can be written to.
        unsafe { count.write(results.entries.len()) };
        Ok(())
    }))
}

/// Writes to `*result` what the acquisition label at `index`, from 0, measured; the labels are
/// in their order as strings. Its pointers are valid until the results are freed.
///
/// # Safety
///
/// `results` must be a handle from `rfq_qblox_get_results`, and `result` must point to memory an
/// `RfqAcquisitionResult` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_results_get(
    results: *const RfqResults,
    index: usize,
    result: *mut RfqAcquisitionResult,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let results = unsafe { get(results, "results") }?;
        if result.is_null() {
            return Err(get_null_error("result"));
        }
        let entry = results
            .entries
            .get(index)
            .ok_or_else(|| get_index_error(index, "results hold", results.entries.len()))?;
        let written = RfqAcquisitionResult {
            label: entry.label.as_ptr(),
            protocol: entry.protocol,
            bin_mode: entry.bin_mode,
            repetitions: entry.repetitions,
            kind: entry.kind,
            values: get_start(&entry.values),
            imaginary: get_start(&entry.imaginary),
            length: entry.values.len(),
            counts: get_start(&entry.counts),
            occurrences: get_start(&entry.occurrences),
            distribution_length: entry.counts.len(),
            trace_ends: get_start(&entry.trace_ends),
            trace_count: entry.trace_ends.len(),
        };
        // SAFETY: `result` is not null, and the caller guarantees it can be written to.
        unsafe { result.write(written) };
        Ok(())
    }))
}

/// Frees results. Passing null does nothing.
///
/// # Safety
///
/// `results` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_results_free(results: *mut RfqResults) {
    // SAFETY: as the caller guarantees.
    unsafe { free(results) }
}

/// The numbers `rfq_qblox_join_bits` made.
pub struct RfqNumbers(Vec<u64>);

/// An `RfqAcquisitionResult` as a caller wrote it: its enums are read as numbers, so that one
/// that is none of theirs is refused.
#[repr(C)]
struct GivenResult {
    label: *const c_char,
    protocol: u32,
    bin_mode: u32,
    repetitions: u32,
    kind: u32,
    values: *const f64,
    imaginary: *const f64,
    length: usize,
    counts: *const u32,
    occurrences: *const u32,
    distribution_length: usize,
    trace_ends: *const usize,
    trace_count: usize,
}

const _: () = assert!(size_of::<GivenResult>() == size_of::<RfqAcquisitionResult>());

/// Joins the bits of a register into one number for each repetition: bit `k` of the number is
/// what `register[k]` was measured as.
///
/// `results` are `count` acquisition labels and what they measured, as `rfq_results_get` writes
/// them; arrays a kind of values does not use may be null. `register` is the name of a register of
/// bits, or of one bit. On success `*numbers` is a handle, which `rfq_numbers_get` reads, to free
/// with `rfq_numbers_free`; on failure it is null. A result whose enums are none of theirs, whose
/// kind of values its protocol and bin mode do not have, or whose label is given twice is
/// `RFQ_INVALID_INPUT`, as is what is not a bit of the register.
///
/// # Safety
///
/// `results` must be an array of `count` results, whose labels are zero-terminated strings and
/// whose arrays have their lengths. `register` must be a zero-terminated string, and `numbers`
/// must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_join_bits(
    results: *const RfqAcquisitionResult,
    count: usize,
    register: *const c_char,
    numbers: *mut *mut RfqNumbers,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(numbers, "numbers", || {
            let results = read_results(results, count)?;
            let register = get_text(register, "register")?;
            join_bits(&results, register).map(RfqNumbers)
        })
    }
}

/// The results that a caller wrote, by label.
///
/// # Safety
///
/// As for `rfq_qblox_join_bits`.
pub(crate) unsafe fn read_results(
    results: *const RfqAcquisitionResult,
    count: usize,
) -> Result<BTreeMap<String, AcquisitionResult>, Error> {
    // SAFETY: as the caller guarantees.
    let given = unsafe { get_array(results.cast::<GivenResult>(), count, "results") }?;
    let mut results = BTreeMap::new();
    for result in given {
        // SAFETY: as the caller guarantees.
        let label = unsafe { get_text(result.label, "label") }?;
        // SAFETY: as the caller guarantees.
        let read = unsafe { read_result(label, result) }?;
        if results.insert(label.to_owned(), read).is_some() {
            let message = format!("the result '{label}' is given twice");
            return Err(Error::new(ErrorKind::InvalidInput, message));
        }
    }
    Ok(results)
}

/// # Safety
///
/// The arrays of `given` must have its lengths.
unsafe fn read_result(label: &str, given: &GivenResult) -> Result<AcquisitionResult, Error> {
    let (protocol, bin_mode) = read_kinds(label, given)?;
    check_values_kind(label, given.kind, protocol, bin_mode)?;
    // SAFETY: as the caller guarantees.
    let values = unsafe { read_values(label, given) }?;
    Ok(AcquisitionResult {
        protocol,
        bin_mode,
        repetitions: given.repetitions,
        values,
    })
}

fn refuse(label: &str, fault: String) -> Error {
    let message = format!("the result '{label}' {fault}");
    Error::new(ErrorKind::InvalidInput, message)
}

/// The protocol and the bin mode of a result, from the numbers that C gives them as.
fn read_kinds(label: &str, given: &GivenResult) -> Result<(AcquisitionProtocol, BinMode), Error> {
    use AcquisitionProtocol as Protocol;
    let protocols = [
        Protocol::SsbIntegrationComplex,
        Protocol::NumericalSeparatedWeightedIntegration,
        Protocol::ThresholdedIqIntegration,
        Protocol::Trace,
        Protocol::TriggerCount,
        Protocol::ThresholdedTriggerCount,
        Protocol::Timetag,
        Protocol::TimetagTrace,
    ];
    // In the order of the values of their enums.
    let Some(&protocol) = protocols.get(given.protocol as usize) else {
        return Err(refuse(label, format!("has no protocol {}", given.protocol)));
    };
    let bin_modes = [BinMode::Average, BinMode::Append, BinMode::Distribution];
    let Some(&bin_mode) = bin_modes.get(given.bin_mode as usize) else {
        return Err(refuse(label, format!("has no bin mode {}", given.bin_mode)));
    };
    Ok((protocol, bin_mode))
}

/// Checks that the values given are of the kind the protocol and bin mode have.
fn check_values_kind(
    label: &str,
    kind: u32,
    protocol: AcquisitionProtocol,
    bin_mode: BinMode,
) -> Result<(), Error> {
    use AcquisitionProtocol as Protocol;
    let is_kind = |expected: RfqValuesKind| kind == expected as u32;
    let is_distribution = bin_mode == BinMode::Distribution;
    let fits = match protocol {
        _ if is_distribution => is_kind(RfqValuesKind::RFQ_VALUES_DISTRIBUTION),
        Protocol::SsbIntegrationComplex | Protocol::NumericalSeparatedWeightedIntegration => {
            is_kind(RfqValuesKind::RFQ_VALUES_IQ)
        }
        // A QTM's trace is the level of its input each nanosecond.
        Protocol::Trace => {
            is_kind(RfqValuesKind::RFQ_VALUES_IQ) || is_kind(RfqValuesKind::RFQ_VALUES_THRESHOLDED)
        }
        Protocol::ThresholdedIqIntegration | Protocol::ThresholdedTriggerCount => {
            is_kind(RfqValuesKind::RFQ_VALUES_THRESHOLDED)
        }
        Protocol::TriggerCount => is_kind(RfqValuesKind::RFQ_VALUES_COUNTS),
        Protocol::Timetag => is_kind(RfqValuesKind::RFQ_VALUES_TIMES),
        Protocol::TimetagTrace => is_kind(RfqValuesKind::RFQ_VALUES_TIME_TRACES),
    };
    if !fits {
        return Err(refuse(
            label,
            format!("has values of kind {kind}, which its protocol and bin mode do not have"),
        ));
    }
    Ok(())
}

/// Copies the values of a result out of the arrays that hold them.
///
/// # Safety
///
/// The arrays of `given` must have its lengths.
unsafe fn read_values(label: &str, given: &GivenResult) -> Result<AcquisitionValues, Error> {
    let is_kind = |expected: RfqValuesKind| given.kind == expected as u32;
    // SAFETY: as the caller guarantees.
    let numbers = || unsafe { get_array(given.values, given.length, "values") };
    Ok(if is_kind(RfqValuesKind::RFQ_VALUES_DISTRIBUTION) {
        let length = given.distribution_length;
        // SAFETY: as the caller guarantees.
        unsafe {
            AcquisitionValues::Distribution {
                counts: get_array(given.counts, length, "counts")?.to_vec(),
                occurrences: get_array(given.occurrences, length, "occurrences")?.to_vec(),
            }
        }
    } else if is_kind(RfqValuesKind::RFQ_VALUES_IQ) {
        // SAFETY: as the caller guarantees.
        let imaginary = unsafe { get_array(given.imaginary, given.length, "imaginary") }?;
        let points = numbers()?.iter().zip(imaginary);
        AcquisitionValues::Iq(points.map(|(i, q)| Complex64::new(*i, *q)).collect())
    } else if is_kind(RfqValuesKind::RFQ_VALUES_THRESHOLDED) {
        AcquisitionValues::Thresholded(numbers()?.to_vec())
    } else if is_kind(RfqValuesKind::RFQ_VALUES_COUNTS) {
        AcquisitionValues::Counts(numbers()?.to_vec())
    } else if is_kind(RfqValuesKind::RFQ_VALUES_TIMES) {
        AcquisitionValues::Times(numbers()?.to_vec())
    } else {
        let numbers = numbers()?;
        // SAFETY: as the caller guarantees.
        let ends = unsafe { get_array(given.trace_ends, given.trace_count, "trace_ends") }?;
        let mut start = 0;
        let traces = ends.iter().map(|&end| {
            let trace = numbers.get(start..end).ok_or_else(|| {
                refuse(
                    label,
                    format!("has a time trace that ends at {end}, outside its values"),
                )
            })?;
            start = end;
            Ok(trace.to_vec())
        });
        AcquisitionValues::TimeTraces(traces.collect::<Result<_, Error>>()?)
    })
}

/// Writes to `*values` the numbers, and to `*length` how many there are. The array is valid until
/// the numbers are freed, and null if there are none.
///
/// # Safety
///
/// `numbers` must be a handle from `rfq_qblox_join_bits`, and `values` and `length` must point to
/// memory a pointer and a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_numbers_get(
    numbers: *const RfqNumbers,
    values: *mut *const u64,
    length: *mut usize,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let numbers = unsafe { get(numbers, "numbers") }?;
        if values.is_null() || length.is_null() {
            return Err(get_null_error("values' or 'length"));
        }
        // SAFETY: neither is null, and the caller guarantees they can be written to.
        unsafe {
            values.write(get_start(&numbers.0));
            length.write(numbers.0.len());
        }
        Ok(())
    }))
}

/// Frees numbers. Passing null does nothing.
///
/// # Safety
///
/// `numbers` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_numbers_free(numbers: *mut RfqNumbers) {
    // SAFETY: as the caller guarantees.
    unsafe { free(numbers) }
}
