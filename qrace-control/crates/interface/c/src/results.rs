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

//! What a run measured, as arrays a caller reads in place: no text to write and to parse.

use std::collections::BTreeMap;
use std::ffi::{CString, c_char};
use std::panic::AssertUnwindSafe;
use std::ptr;

use qrace_control::qblox::{
    AcquisitionProtocol, AcquisitionResult, AcquisitionValues, BinMode, join_bits,
};
use qrace_control::schedule::Complex64;
use qrace_control::{Error, ErrorKind};

use crate::answers::get_index_error;
use crate::documents::{free, get, put};
use crate::error::{QraceControlStatus, run};
use crate::text::{get_array, get_null_error, get_text};

/// How an acquisition was made.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum QraceControlAcquisitionProtocol {
    QRACE_CONTROL_SSB_INTEGRATION_COMPLEX = 0,
    QRACE_CONTROL_NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION = 1,
    QRACE_CONTROL_THRESHOLDED_IQ_INTEGRATION = 2,
    QRACE_CONTROL_TRACE = 3,
    QRACE_CONTROL_TRIGGER_COUNT = 4,
    QRACE_CONTROL_THRESHOLDED_TRIGGER_COUNT = 5,
    QRACE_CONTROL_TIMETAG = 6,
    QRACE_CONTROL_TIMETAG_TRACE = 7,
}

/// What repeating the schedule did to an acquisition.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum QraceControlBinMode {
    QRACE_CONTROL_BIN_MODE_AVERAGE = 0,
    QRACE_CONTROL_BIN_MODE_APPEND = 1,
    QRACE_CONTROL_BIN_MODE_DISTRIBUTION = 2,
}

/// Which arrays of an `QraceControlAcquisitionResult` hold its values.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum QraceControlValuesKind {
    /// Points in the IQ plane: `values` is I and `imaginary` is Q.
    QRACE_CONTROL_VALUES_IQ = 0,
    /// 0 or 1 per value, or the fraction that were 1: `values`.
    QRACE_CONTROL_VALUES_THRESHOLDED = 1,
    /// Counts of triggers: `values`.
    QRACE_CONTROL_VALUES_COUNTS = 2,
    /// How many repetitions had each count of triggers: `counts` and `occurrences`.
    QRACE_CONTROL_VALUES_DISTRIBUTION = 3,
    /// Times of time tags, in nanoseconds: `values`.
    QRACE_CONTROL_VALUES_TIMES = 4,
    /// The times of the triggers of each window, in nanoseconds, one after the other in
    /// `values`: window `k` ends before `trace_ends[k]`.
    QRACE_CONTROL_VALUES_TIME_TRACES = 5,
}

/// What one acquisition label measured. Its pointers are into an `QraceControlResults`, and valid until
/// that is freed; those of arrays a kind of values does not use are null, with a length of 0. A
/// value nothing was acquired for is NaN.
#[repr(C)]
#[derive(Debug)]
pub struct QraceControlAcquisitionResult {
    /// The acquisition label, zero-terminated.
    pub label: *const c_char,
    pub protocol: QraceControlAcquisitionProtocol,
    pub bin_mode: QraceControlBinMode,
    /// How many repetitions the values hold: 1 if they were averaged into one.
    pub repetitions: u32,
    pub kind: QraceControlValuesKind,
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

/// What a run measured, by acquisition label, from `qrace_control_qblox_get_results`.
pub struct QraceControlResults {
    entries: Vec<Entry>,
}

/// One label's values, laid out as `QraceControlAcquisitionResult` points to them.
struct Entry {
    label: CString,
    protocol: QraceControlAcquisitionProtocol,
    bin_mode: QraceControlBinMode,
    repetitions: u32,
    kind: QraceControlValuesKind,
    values: Vec<f64>,
    imaginary: Vec<f64>,
    counts: Vec<u32>,
    occurrences: Vec<u32>,
    trace_ends: Vec<usize>,
}

impl QraceControlResults {
    /// Lays the results out as C reads them.
    pub(crate) fn new(results: BTreeMap<String, AcquisitionResult>) -> Result<Self, Error> {
        let entries = results
            .iter()
            .map(|(label, result)| get_entry(label, result))
            .collect::<Result<_, _>>()?;
        Ok(Self { entries })
    }
}

/// Writes to `*count` how many acquisition labels the results hold.
///
/// # Safety
///
/// `results` must be a handle from `qrace_control_qblox_get_results`, and `count` must point to memory a
/// `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_results_get_count(
    results: *const QraceControlResults,
    count: *mut usize,
) -> QraceControlStatus {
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
/// `results` must be a handle from `qrace_control_qblox_get_results`, and `result` must point to memory an
/// `QraceControlAcquisitionResult` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_results_get(
    results: *const QraceControlResults,
    index: usize,
    result: *mut QraceControlAcquisitionResult,
) -> QraceControlStatus {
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
        // SAFETY: `result` is not null, and the caller guarantees it can be written to.
        unsafe { result.write(entry.get_result()) };
        Ok(())
    }))
}

/// Frees results. Passing null does nothing.
///
/// # Safety
///
/// `results` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_results_free(results: *mut QraceControlResults) {
    // SAFETY: as the caller guarantees.
    unsafe { free(results) }
}

/// The numbers `qrace_control_qblox_join_bits` made.
pub struct QraceControlNumbers(Vec<u64>);

/// Joins the bits of a register into one number for each repetition: bit `k` of the number is
/// what `register[k]` was measured as.
///
/// `results` are `count` acquisition labels and what they measured, as `qrace_control_results_get` writes
/// them; arrays a kind of values does not use may be null. `register` is the name of a register of
/// bits, or of one bit. On success `*numbers` is a handle, which `qrace_control_numbers_get` reads, to free
/// with `qrace_control_numbers_free`; on failure it is null. A result whose enums are none of theirs, whose
/// kind of values its protocol and bin mode do not have, or whose label is given twice is
/// `QRACE_CONTROL_INVALID_INPUT`, as is what is not a bit of the register.
///
/// # Safety
///
/// `results` must be an array of `count` results, whose labels are zero-terminated strings and
/// whose arrays have their lengths. `register` must be a zero-terminated string, and `numbers`
/// must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_join_bits(
    results: *const QraceControlAcquisitionResult,
    count: usize,
    register: *const c_char,
    numbers: *mut *mut QraceControlNumbers,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(numbers, "numbers", || {
            let results = read_results(results, count)?;
            let register = get_text(register, "register")?;
            let numbers = join_bits(&results, register)?;
            Ok(QraceControlNumbers(numbers))
        })
    }
}

/// Writes to `*values` the numbers, and to `*length` how many there are. The array is valid until
/// the numbers are freed, and null if there are none.
///
/// # Safety
///
/// `numbers` must be a handle from `qrace_control_qblox_join_bits`, and `values` and `length` must point to
/// memory a pointer and a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_numbers_get(
    numbers: *const QraceControlNumbers,
    values: *mut *const u64,
    length: *mut usize,
) -> QraceControlStatus {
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
pub unsafe extern "C" fn qrace_control_numbers_free(numbers: *mut QraceControlNumbers) {
    // SAFETY: as the caller guarantees.
    unsafe { free(numbers) }
}

/// What one label measured, laid out as C reads it.
fn get_entry(label: &str, result: &AcquisitionResult) -> Result<Entry, Error> {
    let mut entry = Entry {
        label: get_label(label)?,
        protocol: get_protocol(result.protocol),
        bin_mode: get_bin_mode(result.bin_mode),
        repetitions: result.repetitions,
        kind: QraceControlValuesKind::QRACE_CONTROL_VALUES_IQ,
        values: Vec::new(),
        imaginary: Vec::new(),
        counts: Vec::new(),
        occurrences: Vec::new(),
        trace_ends: Vec::new(),
    };
    set_values(&mut entry, &result.values);
    Ok(entry)
}

/// The label as C reads it.
fn get_label(label: &str) -> Result<CString, Error> {
    CString::new(label).map_err(|_| {
        Error::new(
            ErrorKind::InvalidInput,
            format!("the acquisition label {label:?} holds a zero byte"),
        )
    })
}

/// The protocol as the C ABI numbers it.
fn get_protocol(protocol: AcquisitionProtocol) -> QraceControlAcquisitionProtocol {
    use QraceControlAcquisitionProtocol::*;
    match protocol {
        AcquisitionProtocol::SsbIntegrationComplex => QRACE_CONTROL_SSB_INTEGRATION_COMPLEX,
        AcquisitionProtocol::NumericalSeparatedWeightedIntegration => {
            QRACE_CONTROL_NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION
        }
        AcquisitionProtocol::ThresholdedIqIntegration => QRACE_CONTROL_THRESHOLDED_IQ_INTEGRATION,
        AcquisitionProtocol::Trace => QRACE_CONTROL_TRACE,
        AcquisitionProtocol::TriggerCount => QRACE_CONTROL_TRIGGER_COUNT,
        AcquisitionProtocol::ThresholdedTriggerCount => QRACE_CONTROL_THRESHOLDED_TRIGGER_COUNT,
        AcquisitionProtocol::Timetag => QRACE_CONTROL_TIMETAG,
        AcquisitionProtocol::TimetagTrace => QRACE_CONTROL_TIMETAG_TRACE,
    }
}

/// The bin mode as the C ABI numbers it.
fn get_bin_mode(bin_mode: BinMode) -> QraceControlBinMode {
    match bin_mode {
        BinMode::Average => QraceControlBinMode::QRACE_CONTROL_BIN_MODE_AVERAGE,
        BinMode::Append => QraceControlBinMode::QRACE_CONTROL_BIN_MODE_APPEND,
        BinMode::Distribution => QraceControlBinMode::QRACE_CONTROL_BIN_MODE_DISTRIBUTION,
    }
}

/// Copies the values into the arrays of an entry that their kind uses, and says the kind.
fn set_values(entry: &mut Entry, values: &AcquisitionValues) {
    match values {
        AcquisitionValues::Iq(points) => {
            entry.kind = QraceControlValuesKind::QRACE_CONTROL_VALUES_IQ;
            entry.values = points.iter().map(|point| point.re).collect();
            entry.imaginary = points.iter().map(|point| point.im).collect();
        }
        AcquisitionValues::Thresholded(values) => {
            entry.kind = QraceControlValuesKind::QRACE_CONTROL_VALUES_THRESHOLDED;
            entry.values = values.clone();
        }
        AcquisitionValues::Counts(values) => {
            entry.kind = QraceControlValuesKind::QRACE_CONTROL_VALUES_COUNTS;
            entry.values = values.clone();
        }
        AcquisitionValues::Distribution {
            counts,
            occurrences,
        } => {
            entry.kind = QraceControlValuesKind::QRACE_CONTROL_VALUES_DISTRIBUTION;
            entry.counts = counts.clone();
            entry.occurrences = occurrences.clone();
        }
        AcquisitionValues::Times(values) => {
            entry.kind = QraceControlValuesKind::QRACE_CONTROL_VALUES_TIMES;
            entry.values = values.clone();
        }
        AcquisitionValues::TimeTraces(traces) => {
            entry.kind = QraceControlValuesKind::QRACE_CONTROL_VALUES_TIME_TRACES;
            for trace in traces {
                entry.values.extend_from_slice(trace);
                entry.trace_ends.push(entry.values.len());
            }
        }
    }
}

impl Entry {
    /// The result as C reads it, with pointers into `self`.
    fn get_result(&self) -> QraceControlAcquisitionResult {
        QraceControlAcquisitionResult {
            label: self.label.as_ptr(),
            protocol: self.protocol,
            bin_mode: self.bin_mode,
            repetitions: self.repetitions,
            kind: self.kind,
            values: get_start(&self.values),
            imaginary: get_start(&self.imaginary),
            length: self.values.len(),
            counts: get_start(&self.counts),
            occurrences: get_start(&self.occurrences),
            distribution_length: self.counts.len(),
            trace_ends: get_start(&self.trace_ends),
            trace_count: self.trace_ends.len(),
        }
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

/// An `QraceControlAcquisitionResult` as a caller wrote it: its enums are read as numbers, so that one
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

// Checked when compiling: `read_results` reads one struct as the other.
const _: () = assert!(size_of::<GivenResult>() == size_of::<QraceControlAcquisitionResult>());

/// The results that a caller wrote, by label.
///
/// # Safety
///
/// As for `qrace_control_qblox_join_bits`.
pub(crate) unsafe fn read_results(
    results: *const QraceControlAcquisitionResult,
    count: usize,
) -> Result<BTreeMap<String, AcquisitionResult>, Error> {
    // `cast` reads the same memory as `GivenResult`, whose enums are plain numbers.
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

/// What a caller says one label measured.
///
/// # Safety
///
/// The arrays of `given` must have its lengths.
unsafe fn read_result(label: &str, given: &GivenResult) -> Result<AcquisitionResult, Error> {
    let (protocol, bin_mode) = read_kinds(label, given)?;
    let kind = read_values_kind(label, given.kind, protocol, bin_mode)?;
    // SAFETY: as the caller guarantees.
    let values = unsafe { read_values(label, kind, given) }?;
    Ok(AcquisitionResult {
        protocol,
        bin_mode,
        repetitions: given.repetitions,
        values,
    })
}

/// The protocol and the bin mode of a result, from the numbers that C gives them as.
fn read_kinds(label: &str, given: &GivenResult) -> Result<(AcquisitionProtocol, BinMode), Error> {
    use AcquisitionProtocol as Protocol;
    // In the order of the values of their enums.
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
    let Some(&protocol) = protocols.get(given.protocol as usize) else {
        let fault = format!("has no protocol {}", given.protocol);
        return Err(get_refusal(label, fault));
    };
    let bin_modes = [BinMode::Average, BinMode::Append, BinMode::Distribution];
    let Some(&bin_mode) = bin_modes.get(given.bin_mode as usize) else {
        let fault = format!("has no bin mode {}", given.bin_mode);
        return Err(get_refusal(label, fault));
    };
    Ok((protocol, bin_mode))
}

/// The kind of values a caller gives, refusing one that the protocol and bin mode do not have.
fn read_values_kind(
    label: &str,
    kind: u32,
    protocol: AcquisitionProtocol,
    bin_mode: BinMode,
) -> Result<QraceControlValuesKind, Error> {
    for &fitting in get_values_kinds(protocol, bin_mode) {
        if fitting as u32 == kind {
            return Ok(fitting);
        }
    }
    let fault = format!("has values of kind {kind}, which its protocol and bin mode do not have");
    Err(get_refusal(label, fault))
}

/// The kinds of values that an acquisition of this protocol and bin mode can have.
// `'static`: the lists are part of the program, not made on each call.
fn get_values_kinds(
    protocol: AcquisitionProtocol,
    bin_mode: BinMode,
) -> &'static [QraceControlValuesKind] {
    use AcquisitionProtocol as Protocol;
    use QraceControlValuesKind::*;
    if bin_mode == BinMode::Distribution {
        return &[QRACE_CONTROL_VALUES_DISTRIBUTION];
    }
    match protocol {
        Protocol::SsbIntegrationComplex | Protocol::NumericalSeparatedWeightedIntegration => {
            &[QRACE_CONTROL_VALUES_IQ]
        }
        // A QTM's trace is the level of its input each nanosecond.
        Protocol::Trace => &[QRACE_CONTROL_VALUES_IQ, QRACE_CONTROL_VALUES_THRESHOLDED],
        Protocol::ThresholdedIqIntegration | Protocol::ThresholdedTriggerCount => {
            &[QRACE_CONTROL_VALUES_THRESHOLDED]
        }
        Protocol::TriggerCount => &[QRACE_CONTROL_VALUES_COUNTS],
        Protocol::Timetag => &[QRACE_CONTROL_VALUES_TIMES],
        Protocol::TimetagTrace => &[QRACE_CONTROL_VALUES_TIME_TRACES],
    }
}

/// Copies the values of a result out of the arrays that hold them.
///
/// # Safety
///
/// The arrays of `given` must have its lengths.
unsafe fn read_values(
    label: &str,
    kind: QraceControlValuesKind,
    given: &GivenResult,
) -> Result<AcquisitionValues, Error> {
    use QraceControlValuesKind::*;
    // SAFETY: as the caller guarantees, here and in each arm.
    unsafe {
        Ok(match kind {
            QRACE_CONTROL_VALUES_DISTRIBUTION => read_distribution(given)?,
            QRACE_CONTROL_VALUES_IQ => read_points(given)?,
            QRACE_CONTROL_VALUES_THRESHOLDED => {
                AcquisitionValues::Thresholded(read_numbers(given)?.to_vec())
            }
            QRACE_CONTROL_VALUES_COUNTS => AcquisitionValues::Counts(read_numbers(given)?.to_vec()),
            QRACE_CONTROL_VALUES_TIMES => AcquisitionValues::Times(read_numbers(given)?.to_vec()),
            QRACE_CONTROL_VALUES_TIME_TRACES => read_time_traces(label, given)?,
        })
    }
}

/// The counts of a distribution and how often each was seen.
///
/// # Safety
///
/// The arrays of `given` must have its lengths.
unsafe fn read_distribution(given: &GivenResult) -> Result<AcquisitionValues, Error> {
    let length = given.distribution_length;
    // SAFETY: as the caller guarantees.
    let counts = unsafe { get_array(given.counts, length, "counts") }?.to_vec();
    // SAFETY: as the caller guarantees.
    let occurrences = unsafe { get_array(given.occurrences, length, "occurrences") }?.to_vec();
    Ok(AcquisitionValues::Distribution {
        counts,
        occurrences,
    })
}

/// Points in the IQ plane, from the arrays of their I and of their Q.
///
/// # Safety
///
/// The arrays of `given` must have its lengths.
unsafe fn read_points(given: &GivenResult) -> Result<AcquisitionValues, Error> {
    // SAFETY: as the caller guarantees.
    let imaginary = unsafe { get_array(given.imaginary, given.length, "imaginary") }?;
    // SAFETY: as the caller guarantees.
    let real = unsafe { read_numbers(given) }?;
    let points = real.iter().zip(imaginary);
    let points = points.map(|(i, q)| Complex64::new(*i, *q)).collect();
    Ok(AcquisitionValues::Iq(points))
}

/// The times of each window, cut from `values` where `trace_ends` says each ends.
///
/// # Safety
///
/// The arrays of `given` must have its lengths.
unsafe fn read_time_traces(label: &str, given: &GivenResult) -> Result<AcquisitionValues, Error> {
    // SAFETY: as the caller guarantees.
    let numbers = unsafe { read_numbers(given) }?;
    // SAFETY: as the caller guarantees.
    let ends = unsafe { get_array(given.trace_ends, given.trace_count, "trace_ends") }?;
    let mut traces = Vec::with_capacity(ends.len());
    let mut start = 0;
    for &end in ends {
        let Some(trace) = numbers.get(start..end) else {
            let fault = format!("has a time trace that ends at {end}, outside its values");
            return Err(get_refusal(label, fault));
        };
        traces.push(trace.to_vec());
        start = end;
    }
    Ok(AcquisitionValues::TimeTraces(traces))
}

/// The `values` array of a result.
///
/// # Safety
///
/// The arrays of `given` must have its lengths.
// The numbers are borrowed from the caller's memory, for as long as `given` is.
unsafe fn read_numbers(given: &GivenResult) -> Result<&[f64], Error> {
    // SAFETY: as the caller guarantees.
    unsafe { get_array(given.values, given.length, "values") }
}

/// The error of a result that a caller wrote and that cannot be used.
fn get_refusal(label: &str, fault: String) -> Error {
    let message = format!("the result '{label}' {fault}");
    Error::new(ErrorKind::InvalidInput, message)
}
