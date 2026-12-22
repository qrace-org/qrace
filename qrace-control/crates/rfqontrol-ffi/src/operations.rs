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

//! Schedules built in code: operations made from typed values and checked as they are made, and
//! a builder that places them in a schedule, checked when it is built.
//!
//! Durations are seconds, angles and phases degrees, frequencies hertz, and amplitudes fractions
//! of the output's full scale. An enum is taken as a number, so that one that names none is
//! refused; where it is optional, 0 is the default. A string that is optional may be null, and
//! so may a pointer to a number or a bool that is optional: null is the default qblox-scheduler
//! gives it.

use std::collections::BTreeMap;
use std::ffi::c_char;

use rfqontrol::schedule::{
    BASEBAND_CLOCK, Complex64, ConditionalOperation, DIGITAL_CLOCK, DeferredOperation,
    DeviceOverrides, GateOperation, Interpolation, LoopOperation, LoopStrategy, Operation,
    PulseOperation, QubitGate, QubitsGate, ReferencePoint, Schedulable, Schedule, TimeRef,
    TimeSource, TimingConstraint, TriggerCondition, TriggerOperator, TwoQubitGate,
};
use rfqontrol::{Error, ErrorKind, Result};
use serde_json::{Number, Value};

use crate::documents::{RfqSchedule, free, get, put};
use crate::error::{RfqStatus, run};
use crate::text::{get_array, get_null_error, get_text};

/// An operation of a schedule, checked.
pub struct RfqOperation(pub(crate) Operation);

/// A schedule being built: operations are added to it one by one.
pub struct RfqScheduleBuilder(pub(crate) Schedule);

/// A complex number.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RfqComplex {
    pub re: f64,
    pub im: f64,
}

/// A point of an operation that another is placed against. 0 is the default.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqReferencePoint {
    RFQ_REFERENCE_POINT_START = 1,
    RFQ_REFERENCE_POINT_CENTER = 2,
    RFQ_REFERENCE_POINT_END = 3,
}

/// How a loop is run. 0 is the default, which writes it out unless it is told otherwise.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqLoopStrategy {
    /// The instrument runs the loop: its program has the body once.
    RFQ_LOOP_STRATEGY_REALTIME = 1,
    /// The body is written out in the timed schedule, pass after pass.
    RFQ_LOOP_STRATEGY_UNROLLED = 2,
}

/// Which of the measurements a conditional operation is on came to 1 for it to be done. 0 is
/// `RFQ_TRIGGER_OPERATOR_OR`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqTriggerOperator {
    RFQ_TRIGGER_OPERATOR_OR = 1,
    RFQ_TRIGGER_OPERATOR_NOR = 2,
    RFQ_TRIGGER_OPERATOR_AND = 3,
    RFQ_TRIGGER_OPERATOR_NAND = 4,
    RFQ_TRIGGER_OPERATOR_XOR = 5,
    RFQ_TRIGGER_OPERATOR_XNOR = 6,
}

/// The counts of triggers a thresholded count is 1 for. 0 is
/// `RFQ_TRIGGER_CONDITION_GREATER_THAN_EQUAL_TO`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqTriggerCondition {
    RFQ_TRIGGER_CONDITION_LESS_THAN = 1,
    RFQ_TRIGGER_CONDITION_GREATER_THAN_EQUAL_TO = 2,
}

/// The trigger of a window whose time a time tag is. 0 is `RFQ_TIME_SOURCE_FIRST`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqTimeSource {
    RFQ_TIME_SOURCE_FIRST = 1,
    RFQ_TIME_SOURCE_SECOND = 2,
    RFQ_TIME_SOURCE_LAST = 3,
}

/// What the time of a time tag is counted from. 0 is `RFQ_TIME_REF_START`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqTimeRef {
    RFQ_TIME_REF_START = 1,
    RFQ_TIME_REF_END = 2,
    RFQ_TIME_REF_FIRST = 3,
    RFQ_TIME_REF_TIMESTAMP = 4,
    /// The first trigger on `time_ref_port`.
    RFQ_TIME_REF_PORT = 5,
}

/// How a numerical pulse's samples become samples on the instrument's time grid. 0 is
/// `RFQ_INTERPOLATION_LINEAR`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqInterpolation {
    RFQ_INTERPOLATION_LINEAR = 1,
    RFQ_INTERPOLATION_NEAREST = 2,
    RFQ_INTERPOLATION_ZERO = 3,
    RFQ_INTERPOLATION_SLINEAR = 4,
    RFQ_INTERPOLATION_QUADRATIC = 5,
    RFQ_INTERPOLATION_CUBIC = 6,
}

/// A gate that is no more than its qubits, for `rfq_operation_gate`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqGate {
    /// On one qubit, as each up to `RFQ_GATE_T_DAGGER`.
    RFQ_GATE_X = 1,
    RFQ_GATE_Y = 2,
    RFQ_GATE_X90 = 3,
    RFQ_GATE_Y90 = 4,
    RFQ_GATE_Z = 5,
    RFQ_GATE_Z90 = 6,
    RFQ_GATE_S = 7,
    RFQ_GATE_S_DAGGER = 8,
    RFQ_GATE_T = 9,
    RFQ_GATE_T_DAGGER = 10,
    /// On one qubit or more, as `RFQ_GATE_RESET`.
    RFQ_GATE_H = 11,
    /// Waits for the qubits to relax.
    RFQ_GATE_RESET = 12,
    /// On a control and a target qubit, in that order, as `RFQ_GATE_CNOT`.
    RFQ_GATE_CZ = 13,
    RFQ_GATE_CNOT = 14,
}

/// What a device override is.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqOverrideKind {
    /// `number`.
    RFQ_OVERRIDE_NUMBER = 1,
    /// `text`.
    RFQ_OVERRIDE_TEXT = 2,
    /// `flag`.
    RFQ_OVERRIDE_FLAG = 3,
}

/// A value that replaces the device configuration's for one gate, by qblox-scheduler's name,
/// such as `amp180`. `kind`, an `RfqOverrideKind`, says which of the values it is.
#[repr(C)]
#[derive(Debug)]
pub struct RfqDeviceOverride {
    /// Zero-terminated.
    pub name: *const c_char,
    pub kind: u32,
    pub number: f64,
    /// Zero-terminated, or null if `kind` is not `RFQ_OVERRIDE_TEXT`.
    pub text: *const c_char,
    pub flag: bool,
}

/// Where an operation goes: `rel_time` seconds from the point `ref_pt` of the operation
/// labelled `ref_op` to its own point `ref_pt_new`. All zero and null, it starts when the one
/// before it ends, or at the start of the schedule for the first.
#[repr(C)]
#[derive(Debug)]
pub struct RfqPlacement {
    /// The name others refer to it by, or null.
    pub label: *const c_char,
    pub rel_time: f64,
    /// The label of the operation it is placed against, or null for the one before it.
    pub ref_op: *const c_char,
    /// An `RfqReferencePoint`, or 0 for the end.
    pub ref_pt: u32,
    /// An `RfqReferencePoint`, or 0 for the start.
    pub ref_pt_new: u32,
}

/// One more place an operation may go: as `RfqPlacement`, from the operation labelled
/// `ref_schedulable`, or from the start of the schedule if it is null. The operation starts at
/// the latest of its places.
#[repr(C)]
#[derive(Debug)]
pub struct RfqTimingConstraint {
    pub rel_time: f64,
    pub ref_schedulable: *const c_char,
    pub ref_pt: u32,
    pub ref_pt_new: u32,
}

fn get_invalid(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}

/// The variant an enum taken as a number names, in the order of its values from 1; `None` for 0.
pub(crate) fn get_variant<T: Copy>(value: u32, name: &str, variants: &[T]) -> Result<Option<T>> {
    if value == 0 {
        return Ok(None);
    }
    (variants.get(value as usize - 1).copied().map(Some)).ok_or_else(|| {
        get_invalid(format!(
            "'{name}' is {value}, and must be from 1 to {}",
            variants.len()
        ))
    })
}

/// Text the caller passed in, copied.
///
/// # Safety
///
/// `text` must be null or a zero-terminated string.
unsafe fn get_string(text: *const c_char, name: &str) -> Result<String> {
    // SAFETY: as the caller guarantees.
    unsafe { get_text(text, name) }.map(str::to_owned)
}

/// Text that may be left out, as null.
///
/// # Safety
///
/// `text` must be null or a zero-terminated string.
unsafe fn get_optional(text: *const c_char, name: &str) -> Result<Option<String>> {
    if text.is_null() {
        return Ok(None);
    }
    // SAFETY: as the caller guarantees.
    unsafe { get_string(text, name) }.map(Some)
}

/// A clock that is `default` when it is null.
///
/// # Safety
///
/// `clock` must be null or a zero-terminated string.
unsafe fn get_clock(clock: *const c_char, default: &str) -> Result<String> {
    // SAFETY: as the caller guarantees.
    unsafe { get_optional(clock, "clock") }.map(|clock| clock.unwrap_or_else(|| default.to_owned()))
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
    overrides: *const RfqDeviceOverride,
    count: usize,
) -> Result<DeviceOverrides> {
    // SAFETY: as the caller guarantees.
    let overrides = unsafe { get_array(overrides, count, "overrides") }?;
    let mut read = BTreeMap::new();
    for given in overrides {
        // SAFETY: as the caller guarantees.
        let name = unsafe { get_string(given.name, "the name of an override") }?;
        let kinds = [
            RfqOverrideKind::RFQ_OVERRIDE_NUMBER,
            RfqOverrideKind::RFQ_OVERRIDE_TEXT,
            RfqOverrideKind::RFQ_OVERRIDE_FLAG,
        ];
        let value = match get_variant(given.kind, "kind", &kinds)? {
            Some(RfqOverrideKind::RFQ_OVERRIDE_NUMBER) => Number::from_f64(given.number)
                .map(Value::Number)
                .ok_or_else(|| {
                    get_invalid(format!(
                        "the override '{name}' is {}; it must be a number",
                        given.number
                    ))
                })?,
            Some(RfqOverrideKind::RFQ_OVERRIDE_TEXT) => {
                // SAFETY: as the caller guarantees.
                Value::String(unsafe { get_string(given.text, "text") }?)
            }
            Some(RfqOverrideKind::RFQ_OVERRIDE_FLAG) => Value::Bool(given.flag),
            None => return Err(get_invalid(format!("the override '{name}' has no kind"))),
        };
        if name.is_empty() || read.insert(name.clone(), value).is_some() {
            return Err(get_invalid(format!(
                "an override is named '{name}'; each has a name of its own"
            )));
        }
    }
    Ok(read)
}

/// Makes an operation, checks it, and writes it boxed to `*output`, or null if it is refused.
///
/// # Safety
///
/// `output` must be null or point to memory a pointer can be written to.
unsafe fn make(
    output: *mut *mut RfqOperation,
    operation: impl FnOnce() -> Result<Operation>,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(output, "operation", || {
            let operation = operation()?;
            operation
                .check()
                .map_err(|fault| get_invalid(format!("the operation {fault}")))?;
            Ok(RfqOperation(operation))
        })
    }
}

fn get_complex(value: RfqComplex) -> Complex64 {
    Complex64::new(value.re, value.im)
}

const REFERENCE_POINTS: [ReferencePoint; 3] = [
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

fn get_time_ref(time_ref: u32) -> Result<TimeRef> {
    Ok(get_variant(time_ref, "time_ref", &TIME_REFS)?.unwrap_or_default())
}

/// Frees an operation. Passing null does nothing.
///
/// # Safety
///
/// `operation` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_free(operation: *mut RfqOperation) {
    // SAFETY: as the caller guarantees.
    unsafe { free(operation) }
}

/// Makes a gate that is no more than its qubits: `gate` is an `RfqGate`, and `qubits` are one for
/// a gate on one qubit, the control and the target for `RFQ_GATE_CZ` and `RFQ_GATE_CNOT`, and
/// one or more for `RFQ_GATE_H` and `RFQ_GATE_RESET`. `overrides` replace values of the device
/// configuration for this gate.
///
/// On success `*operation` is a handle to free with `rfq_operation_free`; on failure it is null.
/// Each function that makes an operation does so, and fails with `RFQ_INVALID_INPUT` for a value
/// the operation cannot have.
///
/// # Safety
///
/// `qubits` must point to `qubit_count` zero-terminated strings, `overrides` be null or point to
/// `override_count` overrides, and `operation` point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_gate(
    gate: u32,
    qubits: *const *const c_char,
    qubit_count: usize,
    overrides: *const RfqDeviceOverride,
    override_count: usize,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    use RfqGate::*;
    let gates = [
        RFQ_GATE_X,
        RFQ_GATE_Y,
        RFQ_GATE_X90,
        RFQ_GATE_Y90,
        RFQ_GATE_Z,
        RFQ_GATE_Z90,
        RFQ_GATE_S,
        RFQ_GATE_S_DAGGER,
        RFQ_GATE_T,
        RFQ_GATE_T_DAGGER,
        RFQ_GATE_H,
        RFQ_GATE_RESET,
        RFQ_GATE_CZ,
        RFQ_GATE_CNOT,
    ];
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let gate = get_variant(gate, "gate", &gates)?
                .ok_or_else(|| get_invalid("'gate' is 0, which is no gate".to_owned()))?;
            let qubits = get_strings(qubits, qubit_count, "qubits")?;
            let device_overrides = get_overrides(overrides, override_count)?;
            let get_count_error = |count: &str| {
                get_invalid(format!(
                    "the gate {gate:?} is on {count}, and is given {} qubits",
                    qubits.len()
                ))
            };
            let one = || match qubits.as_slice() {
                [qubit] => Ok(QubitGate {
                    qubit: qubit.clone(),
                    device_overrides: device_overrides.clone(),
                }),
                _ => Err(get_count_error("one qubit")),
            };
            let many = || QubitsGate {
                qubits: qubits.clone(),
                device_overrides: device_overrides.clone(),
            };
            let two = || match qubits.as_slice() {
                [control, target] => Ok(TwoQubitGate {
                    control: control.clone(),
                    target: target.clone(),
                    device_overrides: device_overrides.clone(),
                }),
                _ => Err(get_count_error("two qubits")),
            };
            Ok(Operation::Gate(match gate {
                RFQ_GATE_X => GateOperation::X(one()?),
                RFQ_GATE_Y => GateOperation::Y(one()?),
                RFQ_GATE_X90 => GateOperation::X90(one()?),
                RFQ_GATE_Y90 => GateOperation::Y90(one()?),
                RFQ_GATE_Z => GateOperation::Z(one()?),
                RFQ_GATE_Z90 => GateOperation::Z90(one()?),
                RFQ_GATE_S => GateOperation::S(one()?),
                RFQ_GATE_S_DAGGER => GateOperation::SDagger(one()?),
                RFQ_GATE_T => GateOperation::T(one()?),
                RFQ_GATE_T_DAGGER => GateOperation::TDagger(one()?),
                RFQ_GATE_H => GateOperation::H(many()),
                RFQ_GATE_RESET => GateOperation::Reset(many()),
                RFQ_GATE_CZ => GateOperation::Cz(two()?),
                RFQ_GATE_CNOT => GateOperation::Cnot(two()?),
            }))
        })
    }
}

/// Makes a rotation by `theta` about the axis in the equator at the angle `phi` from x.
///
/// # Safety
///
/// `qubit` must be a zero-terminated string; `overrides` and `operation` as for
/// `rfq_operation_gate`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_rxy(
    theta: f64,
    phi: f64,
    qubit: *const c_char,
    overrides: *const RfqDeviceOverride,
    override_count: usize,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(Operation::Gate(GateOperation::Rxy {
                theta,
                phi,
                qubit: get_string(qubit, "qubit")?,
                device_overrides: get_overrides(overrides, override_count)?,
            }))
        })
    }
}

/// Makes a rotation by `theta` about z.
///
/// # Safety
///
/// As for `rfq_operation_rxy`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_rz(
    theta: f64,
    qubit: *const c_char,
    overrides: *const RfqDeviceOverride,
    override_count: usize,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(Operation::Gate(GateOperation::Rz {
                theta,
                qubit: get_string(qubit, "qubit")?,
                device_overrides: get_overrides(overrides, override_count)?,
            }))
        })
    }
}

/// Makes a measurement of qubits. The result is returned under `acq_label`, the device's if it is
/// null, by the protocol `acq_protocol`, such as `ThresholdedAcquisition`, `SSBIntegrationComplex`
/// if it is null. Its repetitions are averaged unless `average_segment_repetitions` points to
/// false. `feedback_trigger_label` is the name its result is sent under to a conditional
/// operation, or null.
///
/// # Safety
///
/// `qubits` as for `rfq_operation_gate`; each string null or zero-terminated;
/// `average_segment_repetitions` null or pointing to a bool; `overrides` and `operation` as for
/// `rfq_operation_gate`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_measure(
    qubits: *const *const c_char,
    qubit_count: usize,
    acq_label: *const c_char,
    acq_protocol: *const c_char,
    average_segment_repetitions: *const bool,
    feedback_trigger_label: *const c_char,
    overrides: *const RfqDeviceOverride,
    override_count: usize,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(Operation::Gate(GateOperation::Measure {
                qubits: get_strings(qubits, qubit_count, "qubits")?,
                acq_label: get_optional(acq_label, "acq_label")?,
                acq_protocol: get_optional(acq_protocol, "acq_protocol")?,
                average_segment_repetitions: get_value(average_segment_repetitions).unwrap_or(true),
                feedback_trigger_label: get_optional(
                    feedback_trigger_label,
                    "feedback_trigger_label",
                )?,
                device_overrides: get_overrides(overrides, override_count)?,
            }))
        })
    }
}

/// Makes a measurement of a qubit that, if it is found in 1, turns it to 0 with an `X`.
/// `acq_label` and `average_segment_repetitions` are as for `rfq_operation_measure`.
///
/// # Safety
///
/// `qubit` must be a zero-terminated string; the rest as for `rfq_operation_measure`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_conditional_reset(
    qubit: *const c_char,
    acq_label: *const c_char,
    average_segment_repetitions: *const bool,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(Operation::Gate(GateOperation::ConditionalReset {
                qubit: get_string(qubit, "qubit")?,
                acq_label: get_optional(acq_label, "acq_label")?,
                average_segment_repetitions: get_value(average_segment_repetitions).unwrap_or(true),
            }))
        })
    }
}

/// Makes nothing, for `duration` seconds.
///
/// # Safety
///
/// `operation` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_idle_pulse(
    duration: f64,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::IdlePulse { duration }.into())
        })
    }
}

/// Makes a pulse of a constant amplitude. A null `clock` is `cl0.baseband`, as for each pulse
/// that has a default clock.
///
/// # Safety
///
/// `port` must be a zero-terminated string, `clock` null or one, and `operation` point to memory
/// a pointer can be written to. Each function that makes a pulse-level operation takes its strings
/// so.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_square_pulse(
    amplitude: RfqComplex,
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    phase: f64,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::SquarePulse {
                amplitude: get_complex(amplitude),
                duration,
                port: get_string(port, "port")?,
                clock: get_clock(clock, BASEBAND_CLOCK)?,
                phase,
            }
            .into())
        })
    }
}

/// Makes a Gaussian with its derivative on the other quadrature. `sigma` is an eighth of the
/// duration if it is null. The clock is not optional.
///
/// # Safety
///
/// As for `rfq_operation_square_pulse`, and `sigma` must be null or point to a double.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_drag_pulse(
    amplitude: f64,
    beta: f64,
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    sigma: *const f64,
    phase: f64,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::DragPulse {
                amplitude,
                beta,
                duration,
                port: get_string(port, "port")?,
                clock: get_string(clock, "clock")?,
                sigma: get_value(sigma),
                phase,
            }
            .into())
        })
    }
}

/// Makes a Gaussian. `sigma` is an eighth of the duration if it is null.
///
/// # Safety
///
/// As for `rfq_operation_drag_pulse`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_gauss_pulse(
    amplitude: f64,
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    sigma: *const f64,
    phase: f64,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::GaussPulse {
                amplitude,
                duration,
                port: get_string(port, "port")?,
                clock: get_clock(clock, BASEBAND_CLOCK)?,
                sigma: get_value(sigma),
                phase,
            }
            .into())
        })
    }
}

/// Makes a line from zero to the amplitude.
///
/// # Safety
///
/// As for `rfq_operation_square_pulse`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_ramp_pulse(
    amplitude: f64,
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    phase: f64,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::RampPulse {
                amplitude,
                duration,
                port: get_string(port, "port")?,
                clock: get_clock(clock, BASEBAND_CLOCK)?,
                phase,
            }
            .into())
        })
    }
}

/// Makes a square with Hann-shaped edges.
///
/// # Safety
///
/// As for `rfq_operation_square_pulse`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_soft_square_pulse(
    amplitude: f64,
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    phase: f64,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::SoftSquarePulse {
                amplitude,
                duration,
                port: get_string(port, "port")?,
                clock: get_clock(clock, BASEBAND_CLOCK)?,
                phase,
            }
            .into())
        })
    }
}

/// Makes a pulse of `count` samples, each at its time in `t_samples` from the start of the
/// pulse, interpolated onto the instrument's time grid as `interpolation`, an
/// `RfqInterpolation`, says. `amplitude` scales them; null is 1.
///
/// # Safety
///
/// `samples` and `t_samples` must point to `count` values each; `amplitude` be null or point to
/// a complex number; the rest as for `rfq_operation_square_pulse`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_numerical_pulse(
    samples: *const RfqComplex,
    t_samples: *const f64,
    count: usize,
    port: *const c_char,
    clock: *const c_char,
    amplitude: *const RfqComplex,
    interpolation: u32,
    phase: f64,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    use Interpolation::*;
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let samples = get_array(samples, count, "samples")?;
            let interpolations = [Linear, Nearest, Zero, Slinear, Quadratic, Cubic];
            Ok(PulseOperation::NumericalPulse {
                samples: samples.iter().copied().map(get_complex).collect(),
                t_samples: get_array(t_samples, count, "t_samples")?.to_vec(),
                port: get_string(port, "port")?,
                clock: get_clock(clock, BASEBAND_CLOCK)?,
                amplitude: get_value(amplitude).map_or(Complex64::new(1.0, 0.0), get_complex),
                interpolation: get_variant(interpolation, "interpolation", &interpolations)?
                    .unwrap_or_default(),
                phase,
            }
            .into())
        })
    }
}

/// Makes a constant output level, which holds until it is set again.
///
/// # Safety
///
/// As for `rfq_operation_square_pulse`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_voltage_offset(
    offset_path_i: f64,
    offset_path_q: f64,
    port: *const c_char,
    clock: *const c_char,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::VoltageOffset {
                offset_path_i,
                offset_path_q,
                port: get_string(port, "port")?,
                clock: get_clock(clock, BASEBAND_CLOCK)?,
            }
            .into())
        })
    }
}

/// Makes a shift of the phase of a clock.
///
/// # Safety
///
/// `clock` must be a zero-terminated string, and `operation` point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_shift_clock_phase(
    phase_shift: f64,
    clock: *const c_char,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let clock = get_string(clock, "clock")?;
            Ok(PulseOperation::ShiftClockPhase { phase_shift, clock }.into())
        })
    }
}

/// Makes a setting of the phase of a clock, whatever it was shifted by before.
///
/// # Safety
///
/// As for `rfq_operation_shift_clock_phase`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_set_clock_phase(
    phase: f64,
    clock: *const c_char,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let clock = get_string(clock, "clock")?;
            Ok(PulseOperation::SetClockPhase { phase, clock }.into())
        })
    }
}

/// Makes a wait of `duration` seconds and of each of the `count` stretches times its factor,
/// which compiling for a device solves.
///
/// # Safety
///
/// `names` and `factors` must be null or point to `count` of them, the names zero-terminated
/// strings, and `operation` point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_stretch_delay(
    duration: f64,
    names: *const *const c_char,
    factors: *const f64,
    count: usize,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let stretches = get_terms(names, factors, count, "stretches")?;
            Ok(DeferredOperation::StretchDelay {
                duration,
                stretches,
            }
            .into())
        })
    }
}

/// Makes a point where lines meet, which the lines with a stretch end at.
///
/// # Safety
///
/// `operation` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_synchronize(operation: *mut *mut RfqOperation) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { make(operation, || Ok(DeferredOperation::Synchronize {}.into())) }
}

/// Makes a reading of the phase a clock has by then, under a name.
///
/// # Safety
///
/// `clock` and `reading` must be zero-terminated strings, and `operation` point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_read_clock_phase(
    clock: *const c_char,
    reading: *const c_char,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let clock = get_string(clock, "clock")?;
            let reading = get_string(reading, "reading")?;
            Ok(DeferredOperation::ReadClockPhase { clock, reading }.into())
        })
    }
}

/// Makes a shift of the phase of a clock by `phase_shift` degrees and by each of the `count`
/// readings times its factor.
///
/// # Safety
///
/// `clock` must be a zero-terminated string, `names` and `factors` null or point to `count` of
/// them, the names zero-terminated strings, and `operation` point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_shift_clock_phase_by_readings(
    phase_shift: f64,
    clock: *const c_char,
    names: *const *const c_char,
    factors: *const f64,
    count: usize,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let clock = get_string(clock, "clock")?;
            let readings = get_terms(names, factors, count, "readings")?;
            Ok(DeferredOperation::ShiftClockPhaseByReadings {
                clock,
                phase_shift,
                readings,
            }
            .into())
        })
    }
}

/// Makes a setting of the phase of a clock to `phase` degrees and each of the `count`
/// readings times its factor.
///
/// # Safety
///
/// As for `rfq_operation_shift_clock_phase_by_readings`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_set_clock_phase_by_readings(
    phase: f64,
    clock: *const c_char,
    names: *const *const c_char,
    factors: *const f64,
    count: usize,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let clock = get_string(clock, "clock")?;
            let readings = get_terms(names, factors, count, "readings")?;
            Ok(DeferredOperation::SetClockPhaseByReadings {
                clock,
                phase,
                readings,
            }
            .into())
        })
    }
}

/// Makes a reset of the phase of a clock to 0.
///
/// # Safety
///
/// As for `rfq_operation_shift_clock_phase`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_reset_clock_phase(
    clock: *const c_char,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let clock = get_string(clock, "clock")?;
            Ok(PulseOperation::ResetClockPhase { clock }.into())
        })
    }
}

/// Makes a setting of the frequency of a clock; a null `frequency` returns it to its own.
///
/// # Safety
///
/// As for `rfq_operation_shift_clock_phase`, and `frequency` must be null or point to a double.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_set_clock_frequency(
    clock: *const c_char,
    frequency: *const f64,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let clock = get_string(clock, "clock")?;
            let frequency = get_value(frequency);
            Ok(PulseOperation::SetClockFrequency { clock, frequency }.into())
        })
    }
}

/// Makes an integration of the input against weights: real ones for each path, spread evenly
/// over `duration`, or a square window if they are null. A null `duration` is a nanosecond per
/// weight. Its repetitions are averaged unless `average_segment_repetitions` points to false.
///
/// # Safety
///
/// `port`, `clock` and `acq_label` must be zero-terminated strings; `duration` and
/// `average_segment_repetitions` null or point to a value; `weights_a` and `weights_b` null or
/// point to `weights_count` doubles each; `operation` as for `rfq_operation_square_pulse`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_iq_integration(
    port: *const c_char,
    clock: *const c_char,
    duration: *const f64,
    acq_label: *const c_char,
    weights_a: *const f64,
    weights_b: *const f64,
    weights_count: usize,
    average_segment_repetitions: *const bool,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let get_weights = |weights: *const f64, name| {
                if weights.is_null() {
                    return Ok(None);
                }
                get_array(weights, weights_count, name).map(|weights| Some(weights.to_vec()))
            };
            Ok(PulseOperation::IqIntegration {
                port: get_string(port, "port")?,
                clock: get_string(clock, "clock")?,
                duration: get_value(duration),
                acq_label: get_string(acq_label, "acq_label")?,
                weights_a: get_weights(weights_a, "weights_a")?,
                weights_b: get_weights(weights_b, "weights_b")?,
                average_segment_repetitions: get_value(average_segment_repetitions).unwrap_or(true),
            }
            .into())
        })
    }
}

/// Makes an integration of the input whose result, rotated by `acq_rotation` degrees, is
/// compared with `acq_threshold`. `feedback_trigger_label` is the name the result is sent under
/// to a conditional operation, or null.
///
/// # Safety
///
/// As for `rfq_operation_iq_integration`, and `feedback_trigger_label` must be null or a
/// zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_thresholded_iq_integration(
    port: *const c_char,
    clock: *const c_char,
    duration: f64,
    acq_label: *const c_char,
    acq_rotation: f64,
    acq_threshold: f64,
    average_segment_repetitions: *const bool,
    feedback_trigger_label: *const c_char,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::ThresholdedIqIntegration {
                port: get_string(port, "port")?,
                clock: get_string(clock, "clock")?,
                duration,
                acq_label: get_string(acq_label, "acq_label")?,
                acq_rotation,
                acq_threshold,
                average_segment_repetitions: get_value(average_segment_repetitions).unwrap_or(true),
                feedback_trigger_label: get_optional(
                    feedback_trigger_label,
                    "feedback_trigger_label",
                )?,
            }
            .into())
        })
    }
}

/// Makes a recording of the raw input.
///
/// # Safety
///
/// As for `rfq_operation_iq_integration`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_trace(
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    acq_label: *const c_char,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::Trace {
                duration,
                port: get_string(port, "port")?,
                clock: get_string(clock, "clock")?,
                acq_label: get_string(acq_label, "acq_label")?,
            }
            .into())
        })
    }
}

/// Makes a count of the triggers on an input. The window opens `fine_start_delay` seconds after
/// the operation starts and closes `fine_end_delay` seconds after it ends, finer than a
/// nanosecond.
///
/// # Safety
///
/// As for `rfq_operation_iq_integration`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_trigger_count(
    port: *const c_char,
    clock: *const c_char,
    duration: f64,
    acq_label: *const c_char,
    average_segment_repetitions: *const bool,
    fine_start_delay: f64,
    fine_end_delay: f64,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::TriggerCount {
                port: get_string(port, "port")?,
                clock: get_string(clock, "clock")?,
                duration,
                acq_label: get_string(acq_label, "acq_label")?,
                average_segment_repetitions: get_value(average_segment_repetitions).unwrap_or(true),
                fine_start_delay,
                fine_end_delay,
            }
            .into())
        })
    }
}

/// Makes a count of the triggers on an input that keeps how many repetitions had each count.
///
/// # Safety
///
/// As for `rfq_operation_iq_integration`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_trigger_count_distribution(
    port: *const c_char,
    clock: *const c_char,
    duration: f64,
    acq_label: *const c_char,
    fine_start_delay: f64,
    fine_end_delay: f64,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::TriggerCountDistribution {
                port: get_string(port, "port")?,
                clock: get_string(clock, "clock")?,
                duration,
                acq_label: get_string(acq_label, "acq_label")?,
                fine_start_delay,
                fine_end_delay,
            }
            .into())
        })
    }
}

/// Makes a count of the triggers on an input compared with `threshold`: 1 for the counts
/// `feedback_trigger_condition`, an `RfqTriggerCondition`, names.
///
/// # Safety
///
/// As for `rfq_operation_thresholded_iq_integration`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_thresholded_trigger_count(
    port: *const c_char,
    clock: *const c_char,
    duration: f64,
    threshold: u32,
    feedback_trigger_condition: u32,
    acq_label: *const c_char,
    average_segment_repetitions: *const bool,
    feedback_trigger_label: *const c_char,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    let conditions = [
        TriggerCondition::LessThan,
        TriggerCondition::GreaterThanEqualTo,
    ];
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let condition = get_variant(
                feedback_trigger_condition,
                "feedback_trigger_condition",
                &conditions,
            )?;
            Ok(PulseOperation::ThresholdedTriggerCount {
                port: get_string(port, "port")?,
                clock: get_string(clock, "clock")?,
                duration,
                threshold,
                feedback_trigger_condition: condition.unwrap_or_default(),
                acq_label: get_string(acq_label, "acq_label")?,
                average_segment_repetitions: get_value(average_segment_repetitions).unwrap_or(true),
                feedback_trigger_label: get_optional(
                    feedback_trigger_label,
                    "feedback_trigger_label",
                )?,
            }
            .into())
        })
    }
}

/// Makes a record of the time of one trigger on an input: the one `time_source`, an
/// `RfqTimeSource`, names, counted from what `time_ref`, an `RfqTimeRef`, names. A null clock is
/// `digital`, as for each operation on a digital port. `time_ref_port` is the port whose first
/// trigger the time is counted from with `RFQ_TIME_REF_PORT`, and null otherwise.
///
/// # Safety
///
/// As for `rfq_operation_thresholded_iq_integration`; `time_ref_port` null or a zero-terminated
/// string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_timetag(
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    acq_label: *const c_char,
    average_segment_repetitions: *const bool,
    time_source: u32,
    time_ref: u32,
    time_ref_port: *const c_char,
    fine_start_delay: f64,
    fine_end_delay: f64,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    let sources = [TimeSource::First, TimeSource::Second, TimeSource::Last];
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::Timetag {
                duration,
                port: get_string(port, "port")?,
                clock: get_clock(clock, DIGITAL_CLOCK)?,
                acq_label: get_string(acq_label, "acq_label")?,
                average_segment_repetitions: get_value(average_segment_repetitions).unwrap_or(true),
                time_source: get_variant(time_source, "time_source", &sources)?.unwrap_or_default(),
                time_ref: get_time_ref(time_ref)?,
                time_ref_port: get_optional(time_ref_port, "time_ref_port")?,
                fine_start_delay,
                fine_end_delay,
            }
            .into())
        })
    }
}

/// Makes a record of the times of all the triggers on an input, as `rfq_operation_timetag`
/// counts them.
///
/// # Safety
///
/// As for `rfq_operation_timetag`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_timetag_trace(
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    acq_label: *const c_char,
    time_ref: u32,
    time_ref_port: *const c_char,
    fine_start_delay: f64,
    fine_end_delay: f64,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::TimetagTrace {
                duration,
                port: get_string(port, "port")?,
                clock: get_clock(clock, DIGITAL_CLOCK)?,
                acq_label: get_string(acq_label, "acq_label")?,
                time_ref: get_time_ref(time_ref)?,
                time_ref_port: get_optional(time_ref_port, "time_ref_port")?,
                fine_start_delay,
                fine_end_delay,
            }
            .into())
        })
    }
}

/// Makes a digital output high for a while.
///
/// # Safety
///
/// As for `rfq_operation_square_pulse`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_marker_pulse(
    duration: f64,
    port: *const c_char,
    clock: *const c_char,
    fine_start_delay: f64,
    fine_end_delay: f64,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::MarkerPulse {
                duration,
                port: get_string(port, "port")?,
                clock: get_clock(clock, DIGITAL_CLOCK)?,
                fine_start_delay,
                fine_end_delay,
            }
            .into())
        })
    }
}

/// Makes the mark of the instant that time tags with `RFQ_TIME_REF_TIMESTAMP` are counted from.
///
/// # Safety
///
/// As for `rfq_operation_square_pulse`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_timestamp(
    port: *const c_char,
    clock: *const c_char,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(PulseOperation::Timestamp {
                port: get_string(port, "port")?,
                clock: get_clock(clock, DIGITAL_CLOCK)?,
            }
            .into())
        })
    }
}

/// Makes a schedule an operation of another, done as one. It is copied.
///
/// # Safety
///
/// `schedule` must be a handle of a schedule, and `operation` point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_schedule(
    schedule: *const RfqSchedule,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            Ok(get(schedule, "schedule")?.0.clone().into())
        })
    }
}

/// Makes a pulse of which a parameter steps each pass of the loop it is in: what `operation`
/// is given in the first pass, and `step` more in each pass after it. The parameter is the
/// amplitude of a pulse, the frequency of a `SetClockFrequency` in Hz, the shift of a
/// `ShiftClockPhase` in degrees, or the duration of an `IdlePulse` in seconds. `operation` is
/// copied.
///
/// # Safety
///
/// `operation` must be a handle of an operation, and `stepped` point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_stepped(
    operation: *const RfqOperation,
    step: f64,
    stepped: *mut *mut RfqOperation,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(stepped, || {
            let Operation::Pulse(pulse) = &get(operation, "operation")?.0 else {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    "a pulse operation steps, not a gate or a schedule",
                ));
            };
            Ok(PulseOperation::SteppedOperation {
                step,
                operation: Box::new(pulse.clone()),
            }
            .into())
        })
    }
}

/// Makes an operation that does `body` `repetitions` times, one after the other, as `strategy`,
/// an `RfqLoopStrategy`, says. The body is copied.
///
/// # Safety
///
/// `body` must be a handle of an operation, and `operation` point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_loop(
    body: *const RfqOperation,
    repetitions: u32,
    strategy: u32,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    let strategies = [LoopStrategy::Realtime, LoopStrategy::Unrolled];
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let body = get(body, "body")?.0.clone();
            Ok(LoopOperation {
                body: Box::new(body),
                repetitions,
                strategy: get_variant(strategy, "strategy", &strategies)?,
            }
            .into())
        })
    }
}

/// Makes an operation that does `body` only if the measurements with the `labels`, one at least,
/// came to 1 as `operator`, an `RfqTriggerOperator`, says: with one label, if its last
/// measurement came to 1. The body is copied.
///
/// # Safety
///
/// `body` must be a handle of an operation, `labels` point to `label_count` zero-terminated
/// strings, and `operation` point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_operation_conditional(
    body: *const RfqOperation,
    labels: *const *const c_char,
    label_count: usize,
    operator: u32,
    operation: *mut *mut RfqOperation,
) -> RfqStatus {
    use TriggerOperator::*;
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let body = get(body, "body")?.0.clone();
            let labels = get_strings(labels, label_count, "labels")?;
            if labels.is_empty() {
                return Err(get_invalid(
                    "a conditional operation is on one label at least".to_owned(),
                ));
            }
            let operators = [Or, Nor, And, Nand, Xor, Xnor];
            let operator = get_variant(operator, "operator", &operators)?.unwrap_or_default();
            Ok(ConditionalOperation::on(body, &labels, operator).into())
        })
    }
}

/// Starts a schedule called `name`, which may be null for none, run `repetitions` times.
///
/// On success `*builder` is a handle to free with `rfq_schedule_builder_free`; on failure it is
/// null.
///
/// # Safety
///
/// `name` must be null or a zero-terminated string, and `builder` point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_schedule_builder_new(
    name: *const c_char,
    repetitions: u32,
    builder: *mut *mut RfqScheduleBuilder,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(builder, "builder", || {
            let name = get_optional(name, "name")?.unwrap_or_default();
            let schedule = Schedule::new(&name, repetitions);
            schedule.check()?;
            Ok(RfqScheduleBuilder(schedule))
        })
    }
}

/// Gives a clock the frequency the schedule runs it at, in hertz, in place of the device
/// configuration's.
///
/// # Safety
///
/// `builder` must be a handle of a builder that nothing else is using, and `clock` a
/// zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_schedule_builder_set_clock(
    builder: *mut RfqScheduleBuilder,
    clock: *const c_char,
    frequency: f64,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        change(builder, |schedule| {
            let clock = get_string(clock, "clock")?;
            if clock.is_empty() || !frequency.is_finite() {
                return Err(get_invalid(format!(
                    "the clock '{clock}' is at {frequency} Hz; a clock has a name and a frequency"
                )));
            }
            schedule.clocks.insert(clock, frequency);
            Ok(())
        })
    }
}

/// Gives the schedule a length, in seconds: its operations end within it, and what follows it
/// waits for all of it.
///
/// # Safety
///
/// `builder` must be a handle of a builder that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_schedule_builder_set_duration(
    builder: *mut RfqScheduleBuilder,
    duration: f64,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        change(builder, |schedule| {
            let mut changed = schedule.clone();
            changed.duration = Some(duration);
            changed.check()?;
            *schedule = changed;
            Ok(())
        })
    }
}

/// Adds an operation where `placement` says, or, if it is null, where the one before it ends.
/// `constraints` are more places it may go. The operation is copied. The placement is checked
/// here: a label another operation has is `RFQ_INVALID_INPUT`. That each label it is placed
/// against is one an operation has is checked when the schedule is built.
///
/// # Safety
///
/// `builder` must be a handle of a builder that nothing else is using, `operation` a handle of an
/// operation, `placement` null or point to a placement, and `constraints` null or point to
/// `constraint_count` constraints, whose strings are null or zero-terminated.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_schedule_builder_add(
    builder: *mut RfqScheduleBuilder,
    operation: *const RfqOperation,
    placement: *const RfqPlacement,
    constraints: *const RfqTimingConstraint,
    constraint_count: usize,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        change(builder, |schedule| {
            let mut schedulable = Schedulable::new(get(operation, "operation")?.0.clone());
            if let Some(placement) = placement.as_ref() {
                schedulable.label = get_optional(placement.label, "label")?;
                schedulable.rel_time = placement.rel_time;
                schedulable.ref_op = get_optional(placement.ref_op, "ref_op")?;
                schedulable.ref_pt = get_variant(placement.ref_pt, "ref_pt", &REFERENCE_POINTS)?;
                schedulable.ref_pt_new =
                    get_variant(placement.ref_pt_new, "ref_pt_new", &REFERENCE_POINTS)?;
            }
            for constraint in get_array(constraints, constraint_count, "constraints")? {
                schedulable.timing_constraints.push(TimingConstraint {
                    rel_time: constraint.rel_time,
                    ref_schedulable: get_optional(constraint.ref_schedulable, "ref_schedulable")?,
                    ref_pt: get_variant(constraint.ref_pt, "ref_pt", &REFERENCE_POINTS)?,
                    ref_pt_new: get_variant(
                        constraint.ref_pt_new,
                        "ref_pt_new",
                        &REFERENCE_POINTS,
                    )?,
                });
            }
            (schedulable.check()).map_err(|fault| get_invalid(format!("the operation {fault}")))?;
            if let Some(label) = &schedulable.label
                && (schedule.operations.iter()).any(|other| other.label.as_ref() == Some(label))
            {
                return Err(get_invalid(format!(
                    "an operation of the schedule has the label '{label}' already"
                )));
            }
            schedule.operations.push(schedulable);
            Ok(())
        })
    }
}

/// Writes to `*schedule` the schedule of the operations added so far, checked. The builder is
/// left as it is, to add to and build again.
///
/// On success `*schedule` is a handle to free with `rfq_schedule_free`; on failure it is null.
///
/// # Safety
///
/// `builder` must be a handle of a builder, and `schedule` point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_schedule_builder_build(
    builder: *const RfqScheduleBuilder,
    schedule: *mut *mut RfqSchedule,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(schedule, "schedule", || {
            let built = get(builder, "builder")?.0.clone();
            built.check()?;
            Ok(RfqSchedule(built))
        })
    }
}

/// Frees a builder. Passing null does nothing.
///
/// # Safety
///
/// `builder` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_schedule_builder_free(builder: *mut RfqScheduleBuilder) {
    // SAFETY: as the caller guarantees.
    unsafe { free(builder) }
}

/// Changes the schedule of a builder, which is left as it was if the change fails.
///
/// # Safety
///
/// `builder` must be null or a handle of a builder that nothing else is using.
unsafe fn change(
    builder: *mut RfqScheduleBuilder,
    action: impl FnOnce(&mut Schedule) -> Result<()>,
) -> RfqStatus {
    run(std::panic::AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let builder = unsafe { builder.as_mut() }.ok_or_else(|| get_null_error("builder"))?;
        action(&mut builder.0)
    }))
}
