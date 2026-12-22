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

use rfqontrol::qblox::{AcquisitionProtocol, AcquisitionResult, AcquisitionValues, BinMode};
use rfqontrol::{Error, ErrorKind};

use crate::documents::{free, get};
use crate::error::{RfqStatus, run};
use crate::text::{get_null_error, set_json};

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
    pub(crate) results: BTreeMap<String, AcquisitionResult>,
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
        Ok(Self { results, entries })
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
fn get_start<T>(values: &[T]) -> *const T {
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
        let entry = results.entries.get(index).ok_or_else(|| {
            let count = results.entries.len();
            let message = format!("the index is {index}, and the results hold {count}");
            Error::new(ErrorKind::InvalidInput, message)
        })?;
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

/// Writes the results to `*json`, as `rfq_qblox_join_bits` takes them: an object from
/// acquisition label to `protocol`, `bin_mode`, `repetitions` and `values`. Free it with
/// `rfq_free_string`.
///
/// # Safety
///
/// `results` must be a handle from `rfq_qblox_get_results`, and `json` must point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_results_to_json(
    results: *const RfqResults,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let results = unsafe { get(results, "results") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set_json(json, "json", &results.results) }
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
