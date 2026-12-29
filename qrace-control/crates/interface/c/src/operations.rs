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

//! Schedules built in code: operations made from typed values and checked as they are made, and
//! a builder that places them in a schedule, checked when it is built.
//!
//! Durations are seconds, angles and phases degrees, frequencies hertz, and amplitudes fractions
//! of the output's full scale. An enum is taken as a number, so that one that names none is
//! refused; where it is optional, 0 is the default. A string that is optional may be null, and
//! so may a pointer to a number or a bool that is optional: null is the default qblox-scheduler
//! gives it.

mod acquisitions;
mod clocks;
mod control;
mod gates;
mod pulses;

pub use acquisitions::*;
pub use clocks::*;
pub use control::*;
pub use gates::*;
pub use pulses::*;

use std::collections::BTreeMap;
use std::ffi::c_char;

use qrace_control::schedule::{Complex64, DeviceOverrides, Operation, ReferencePoint, TimeRef};
use qrace_control::{Error, ErrorKind, Result};
use serde_json::{Number, Value};

use crate::documents::{free, put};
use crate::error::QraceControlStatus;
use crate::text::{get_array, get_text};

pub(super) const REFERENCE_POINTS: [ReferencePoint; 3] = [
    ReferencePoint::Start,
    ReferencePoint::Center,
    ReferencePoint::End,
];
const TIME_REFS: [TimeRef; 5] = [
    TimeRef::Start,
    TimeRef::End,
    TimeRef::First,
    TimeRef::Timestamp,
    TimeRef::Port,
];

/// An operation of a schedule, checked.
pub struct QraceControlOperation(pub(crate) Operation);

/// A complex number.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceControlComplex {
    pub re: f64,
    pub im: f64,
}

/// A point of an operation that another is placed against. 0 is the default.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum QraceControlReferencePoint {
    QRACE_CONTROL_REFERENCE_POINT_START = 1,
    QRACE_CONTROL_REFERENCE_POINT_CENTER = 2,
    QRACE_CONTROL_REFERENCE_POINT_END = 3,
}

/// How a loop is run. 0 is the default, which writes it out unless it is told otherwise.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum QraceControlLoopStrategy {
    /// The instrument runs the loop: its program has the body once.
    QRACE_CONTROL_LOOP_STRATEGY_REALTIME = 1,
    /// The body is written out in the timed schedule, pass after pass.
    QRACE_CONTROL_LOOP_STRATEGY_UNROLLED = 2,
}

/// Which of the measurements a conditional operation is on came to 1 for it to be done. 0 is
/// `QRACE_CONTROL_TRIGGER_OPERATOR_OR`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum QraceControlTriggerOperator {
    QRACE_CONTROL_TRIGGER_OPERATOR_OR = 1,
    QRACE_CONTROL_TRIGGER_OPERATOR_NOR = 2,
    QRACE_CONTROL_TRIGGER_OPERATOR_AND = 3,
    QRACE_CONTROL_TRIGGER_OPERATOR_NAND = 4,
    QRACE_CONTROL_TRIGGER_OPERATOR_XOR = 5,
    QRACE_CONTROL_TRIGGER_OPERATOR_XNOR = 6,
}

/// The counts of triggers a thresholded count is 1 for. 0 is
/// `QRACE_CONTROL_TRIGGER_CONDITION_GREATER_THAN_EQUAL_TO`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum QraceControlTriggerCondition {
    QRACE_CONTROL_TRIGGER_CONDITION_LESS_THAN = 1,
    QRACE_CONTROL_TRIGGER_CONDITION_GREATER_THAN_EQUAL_TO = 2,
}

/// The trigger of a window whose time a time tag is. 0 is `QRACE_CONTROL_TIME_SOURCE_FIRST`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum QraceControlTimeSource {
    QRACE_CONTROL_TIME_SOURCE_FIRST = 1,
    QRACE_CONTROL_TIME_SOURCE_SECOND = 2,
    QRACE_CONTROL_TIME_SOURCE_LAST = 3,
}

/// What the time of a time tag is counted from. 0 is `QRACE_CONTROL_TIME_REF_START`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum QraceControlTimeRef {
    QRACE_CONTROL_TIME_REF_START = 1,
    QRACE_CONTROL_TIME_REF_END = 2,
    QRACE_CONTROL_TIME_REF_FIRST = 3,
    QRACE_CONTROL_TIME_REF_TIMESTAMP = 4,
    /// The first trigger on `time_ref_port`.
    QRACE_CONTROL_TIME_REF_PORT = 5,
}

/// How a numerical pulse's samples become samples on the instrument's time grid. 0 is
/// `QRACE_CONTROL_INTERPOLATION_LINEAR`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum QraceControlInterpolation {
    QRACE_CONTROL_INTERPOLATION_LINEAR = 1,
    QRACE_CONTROL_INTERPOLATION_NEAREST = 2,
    QRACE_CONTROL_INTERPOLATION_ZERO = 3,
    QRACE_CONTROL_INTERPOLATION_SLINEAR = 4,
    QRACE_CONTROL_INTERPOLATION_QUADRATIC = 5,
    QRACE_CONTROL_INTERPOLATION_CUBIC = 6,
}

/// A gate that is no more than its qubits, for `qrace_control_operation_gate`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum QraceControlGate {
    /// On one qubit, as each up to `QRACE_CONTROL_GATE_T_DAGGER`.
    QRACE_CONTROL_GATE_X = 1,
    QRACE_CONTROL_GATE_Y = 2,
    QRACE_CONTROL_GATE_X90 = 3,
    QRACE_CONTROL_GATE_Y90 = 4,
    QRACE_CONTROL_GATE_Z = 5,
    QRACE_CONTROL_GATE_Z90 = 6,
    QRACE_CONTROL_GATE_S = 7,
    QRACE_CONTROL_GATE_S_DAGGER = 8,
    QRACE_CONTROL_GATE_T = 9,
    QRACE_CONTROL_GATE_T_DAGGER = 10,
    /// On one qubit or more, as `QRACE_CONTROL_GATE_RESET`.
    QRACE_CONTROL_GATE_H = 11,
    /// Waits for the qubits to relax.
    QRACE_CONTROL_GATE_RESET = 12,
    /// On a control and a target qubit, in that order, as `QRACE_CONTROL_GATE_CNOT`.
    QRACE_CONTROL_GATE_CZ = 13,
    QRACE_CONTROL_GATE_CNOT = 14,
}

/// What a device override is.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum QraceControlOverrideKind {
    /// `number`.
    QRACE_CONTROL_OVERRIDE_NUMBER = 1,
    /// `text`.
    QRACE_CONTROL_OVERRIDE_TEXT = 2,
    /// `flag`.
    QRACE_CONTROL_OVERRIDE_FLAG = 3,
}

/// A value that replaces the device configuration's for one gate, by qblox-scheduler's name,
/// such as `amp180`. `kind`, an `QraceControlOverrideKind`, says which of the values it is.
#[repr(C)]
#[derive(Debug)]
pub struct QraceControlDeviceOverride {
    /// Zero-terminated.
    pub name: *const c_char,
    pub kind: u32,
    pub number: f64,
    /// Zero-terminated, or null if `kind` is not `QRACE_CONTROL_OVERRIDE_TEXT`.
    pub text: *const c_char,
    pub flag: bool,
}

/// Where an operation goes: `rel_time` seconds from the point `ref_pt` of the operation
/// labelled `ref_op` to its own point `ref_pt_new`. All zero and null, it starts when the one
/// before it ends, or at the start of the schedule for the first.
#[repr(C)]
#[derive(Debug)]
pub struct QraceControlPlacement {
    /// The name others refer to it by, or null.
    pub label: *const c_char,
    pub rel_time: f64,
    /// The label of the operation it is placed against, or null for the one before it.
    pub ref_op: *const c_char,
    /// An `QraceControlReferencePoint`, or 0 for the end.
    pub ref_pt: u32,
    /// An `QraceControlReferencePoint`, or 0 for the start.
    pub ref_pt_new: u32,
}

/// One more place an operation may go: as `QraceControlPlacement`, from the operation labelled
/// `ref_schedulable`, or from the start of the schedule if it is null. The operation starts at
/// the latest of its places.
#[repr(C)]
#[derive(Debug)]
pub struct QraceControlTimingConstraint {
    pub rel_time: f64,
    pub ref_schedulable: *const c_char,
    pub ref_pt: u32,
    pub ref_pt_new: u32,
}

/// Frees an operation. Passing null does nothing.
///
/// # Safety
///
/// `operation` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_free(operation: *mut QraceControlOperation) {
    // SAFETY: as the caller guarantees.
    unsafe { free(operation) }
}

/// The error of a value the caller passed that cannot be used.
pub(super) fn get_invalid(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}

/// The variant an enum taken as a number names, in the order of its values from 1; `None` for 0.
pub(crate) fn get_variant<T: Copy>(value: u32, name: &str, variants: &[T]) -> Result<Option<T>> {
    if value == 0 {
        return Ok(None);
    }
    let Some(&variant) = variants.get(value as usize - 1) else {
        return Err(get_invalid(format!(
            "'{name}' is {value}, and must be from 1 to {}",
            variants.len()
        )));
    };
    Ok(Some(variant))
}

/// Text the caller passed in, copied.
///
/// # Safety
///
/// `text` must be null or a zero-terminated string.
pub(super) unsafe fn get_string(text: *const c_char, name: &str) -> Result<String> {
    // SAFETY: as the caller guarantees.
    unsafe { get_text(text, name) }.map(str::to_owned)
}

/// Text that may be left out, as null.
///
/// # Safety
///
/// `text` must be null or a zero-terminated string.
pub(super) unsafe fn get_optional(text: *const c_char, name: &str) -> Result<Option<String>> {
    if text.is_null() {
        return Ok(None);
    }
    // SAFETY: as the caller guarantees.
    let text = unsafe { get_string(text, name) }?;
    Ok(Some(text))
}

/// A clock that is `default` when it is null.
///
/// # Safety
///
/// `clock` must be null or a zero-terminated string.
unsafe fn get_clock(clock: *const c_char, default: &str) -> Result<String> {
    // SAFETY: as the caller guarantees.
    let clock = unsafe { get_optional(clock, "clock") }?;
    Ok(clock.unwrap_or_else(|| default.to_owned()))
}

/// A value that may be left out, as null.
///
/// # Safety
///
/// `value` must be null or point to a `T`.
unsafe fn get_value<T: Copy>(value: *const T) -> Option<T> {
    // SAFETY: as the caller guarantees.
    unsafe { value.as_ref() }.copied()
}

/// Names the caller passed in as an array of strings.
///
/// # Safety
///
/// `names` must be null or point to `count` zero-terminated strings.
unsafe fn get_strings(
    names: *const *const c_char,
    count: usize,
    name: &str,
) -> Result<Vec<String>> {
    // SAFETY: as the caller guarantees.
    let names = unsafe { get_array(names, count, name) }?;
    (names.iter())
        // SAFETY: as the caller guarantees.
        .map(|&text| unsafe { get_string(text, name) })
        .collect()
}

/// Names and the factor of each.
///
/// # Safety
///
/// `names` and `factors` must be null or point to `count` of them, the names zero-terminated
/// strings.
unsafe fn get_terms(
    names: *const *const c_char,
    factors: *const f64,
    count: usize,
    name: &str,
) -> Result<BTreeMap<String, f64>> {
    // SAFETY: as the caller guarantees.
    let names = unsafe { get_strings(names, count, name) }?;
    // SAFETY: as the caller guarantees.
    let factors = unsafe { get_array(factors, count, "factors") }?;
    let mut terms = BTreeMap::new();
    for (term, &factor) in names.into_iter().zip(factors) {
        if terms.insert(term.clone(), factor).is_some() {
            return Err(get_invalid(format!(
                "'{term}' is given twice among the {name}"
            )));
        }
    }
    Ok(terms)
}

/// The overrides of a gate.
///
/// # Safety
///
/// `overrides` must be null or point to `count` overrides, whose strings are as they say.
unsafe fn get_overrides(
    overrides: *const QraceControlDeviceOverride,
    count: usize,
) -> Result<DeviceOverrides> {
    // SAFETY: as the caller guarantees.
    let overrides = unsafe { get_array(overrides, count, "overrides") }?;
    let mut read = BTreeMap::new();
    for given in overrides {
        // SAFETY: as the caller guarantees.
        let name = unsafe { get_string(given.name, "the name of an override") }?;
        // SAFETY: as the caller guarantees.
        let value = unsafe { get_override_value(&name, given) }?;
        if name.is_empty() || read.insert(name.clone(), value).is_some() {
            return Err(get_invalid(format!(
                "an override is named '{name}'; each has a name of its own"
            )));
        }
    }
    Ok(read)
}

/// The value of the kind an override says it is.
///
/// # Safety
///
/// The text of `given` must be null or a zero-terminated string.
unsafe fn get_override_value(name: &str, given: &QraceControlDeviceOverride) -> Result<Value> {
    let kinds = [
        QraceControlOverrideKind::QRACE_CONTROL_OVERRIDE_NUMBER,
        QraceControlOverrideKind::QRACE_CONTROL_OVERRIDE_TEXT,
        QraceControlOverrideKind::QRACE_CONTROL_OVERRIDE_FLAG,
    ];
    match get_variant(given.kind, "kind", &kinds)? {
        Some(QraceControlOverrideKind::QRACE_CONTROL_OVERRIDE_NUMBER) => {
            // JSON has no NaN or infinity, and there is no `Number` for them.
            let Some(number) = Number::from_f64(given.number) else {
                return Err(get_invalid(format!(
                    "the override '{name}' is {}; it must be a number",
                    given.number
                )));
            };
            Ok(Value::Number(number))
        }
        Some(QraceControlOverrideKind::QRACE_CONTROL_OVERRIDE_TEXT) => {
            // SAFETY: as the caller guarantees.
            let text = unsafe { get_string(given.text, "text") }?;
            Ok(Value::String(text))
        }
        Some(QraceControlOverrideKind::QRACE_CONTROL_OVERRIDE_FLAG) => Ok(Value::Bool(given.flag)),
        None => Err(get_invalid(format!("the override '{name}' has no kind"))),
    }
}

/// Makes an operation, checks it, and writes it boxed to `*output`, or null if it is refused.
///
/// # Safety
///
/// `output` must be null or point to memory a pointer can be written to.
unsafe fn make(
    output: *mut *mut QraceControlOperation,
    operation: impl FnOnce() -> Result<Operation>,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(output, "operation", || {
            let operation = operation()?;
            operation
                .check()
                .map_err(|fault| get_invalid(format!("the operation {fault}")))?;
            Ok(QraceControlOperation(operation))
        })
    }
}

/// The complex number as the schedule keeps it.
fn get_complex(value: QraceControlComplex) -> Complex64 {
    Complex64::new(value.re, value.im)
}

/// What an `QraceControlTimeRef` names; 0 is the default.
fn get_time_ref(time_ref: u32) -> Result<TimeRef> {
    Ok(get_variant(time_ref, "time_ref", &TIME_REFS)?.unwrap_or_default())
}
