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

//! Gates, measurements and resets, as operations of a schedule.

use std::ffi::c_char;

use qrace_control::schedule::{
    DeviceOverrides, GateOperation, Operation, QubitGate, QubitsGate, TwoQubitGate,
};
use qrace_control::{Error, Result};

use super::{
    QraceControlDeviceOverride, QraceControlGate, QraceControlOperation, get_invalid, get_optional,
    get_overrides, get_string, get_strings, get_value, make,
};
use crate::error::QraceControlStatus;

/// Makes a gate that is no more than its qubits: `qubits` are one for
/// a gate on one qubit, the control and the target for `QRACE_CONTROL_GATE_CZ` and `QRACE_CONTROL_GATE_CNOT`, and
/// one or more for `QRACE_CONTROL_GATE_H` and `QRACE_CONTROL_GATE_RESET`. `overrides` replace values of the device
/// configuration for this gate.
///
/// On success `*operation` is a handle to free with `qrace_control_operation_free`; on failure it is null.
/// Each function that makes an operation does so, and fails with `QRACE_CONTROL_INVALID_INPUT` for a value
/// the operation cannot have.
///
/// # Safety
///
/// `gate` must be one of `QraceControlGate`. `qubits` must point to `qubit_count` zero-terminated strings,
/// `overrides` be null or point to `override_count` overrides, and `operation` point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_gate(
    gate: QraceControlGate,
    qubits: *const *const c_char,
    qubit_count: usize,
    overrides: *const QraceControlDeviceOverride,
    override_count: usize,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        make(operation, || {
            let qubits = get_strings(qubits, qubit_count, "qubits")?;
            let device_overrides = get_overrides(overrides, override_count)?;
            let gate = get_gate_operation(gate, &qubits, &device_overrides)?;
            Ok(Operation::Gate(gate))
        })
    }
}

/// Makes a rotation by `theta` about the axis in the equator at the angle `phi` from x.
///
/// # Safety
///
/// `qubit` must be a zero-terminated string; `overrides` and `operation` as for
/// `qrace_control_operation_gate`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_rxy(
    theta: f64,
    phi: f64,
    qubit: *const c_char,
    overrides: *const QraceControlDeviceOverride,
    override_count: usize,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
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
/// As for `qrace_control_operation_rxy`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_rz(
    theta: f64,
    qubit: *const c_char,
    overrides: *const QraceControlDeviceOverride,
    override_count: usize,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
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
/// `qubits` as for `qrace_control_operation_gate`; each string null or zero-terminated;
/// `average_segment_repetitions` null or pointing to a bool; `overrides` and `operation` as for
/// `qrace_control_operation_gate`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_measure(
    qubits: *const *const c_char,
    qubit_count: usize,
    acq_label: *const c_char,
    acq_protocol: *const c_char,
    average_segment_repetitions: *const bool,
    feedback_trigger_label: *const c_char,
    overrides: *const QraceControlDeviceOverride,
    override_count: usize,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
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
/// `acq_label` and `average_segment_repetitions` are as for `qrace_control_operation_measure`.
///
/// # Safety
///
/// `qubit` must be a zero-terminated string; the rest as for `qrace_control_operation_measure`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_operation_conditional_reset(
    qubit: *const c_char,
    acq_label: *const c_char,
    average_segment_repetitions: *const bool,
    operation: *mut *mut QraceControlOperation,
) -> QraceControlStatus {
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

/// The gate on the qubits, refusing a number of qubits the gate is not on.
fn get_gate_operation(
    gate: QraceControlGate,
    qubits: &[String],
    device_overrides: &DeviceOverrides,
) -> Result<GateOperation> {
    use QraceControlGate::*;
    // Each closure gives the qubits as one kind of gate takes them.
    let one = || get_qubit_gate(gate, qubits, device_overrides);
    let two = || get_two_qubit_gate(gate, qubits, device_overrides);
    let many = || QubitsGate {
        qubits: qubits.to_vec(),
        device_overrides: device_overrides.clone(),
    };
    Ok(match gate {
        QRACE_CONTROL_GATE_X => GateOperation::X(one()?),
        QRACE_CONTROL_GATE_Y => GateOperation::Y(one()?),
        QRACE_CONTROL_GATE_X90 => GateOperation::X90(one()?),
        QRACE_CONTROL_GATE_Y90 => GateOperation::Y90(one()?),
        QRACE_CONTROL_GATE_Z => GateOperation::Z(one()?),
        QRACE_CONTROL_GATE_Z90 => GateOperation::Z90(one()?),
        QRACE_CONTROL_GATE_S => GateOperation::S(one()?),
        QRACE_CONTROL_GATE_S_DAGGER => GateOperation::SDagger(one()?),
        QRACE_CONTROL_GATE_T => GateOperation::T(one()?),
        QRACE_CONTROL_GATE_T_DAGGER => GateOperation::TDagger(one()?),
        QRACE_CONTROL_GATE_H => GateOperation::H(many()),
        QRACE_CONTROL_GATE_RESET => GateOperation::Reset(many()),
        QRACE_CONTROL_GATE_CZ => GateOperation::Cz(two()?),
        QRACE_CONTROL_GATE_CNOT => GateOperation::Cnot(two()?),
    })
}

/// A gate on the one qubit given.
fn get_qubit_gate(
    gate: QraceControlGate,
    qubits: &[String],
    device_overrides: &DeviceOverrides,
) -> Result<QubitGate> {
    let [qubit] = qubits else {
        return Err(get_count_error(gate, "one qubit", qubits.len()));
    };
    Ok(QubitGate {
        qubit: qubit.clone(),
        device_overrides: device_overrides.clone(),
    })
}

/// A gate on the control and the target given.
fn get_two_qubit_gate(
    gate: QraceControlGate,
    qubits: &[String],
    device_overrides: &DeviceOverrides,
) -> Result<TwoQubitGate> {
    let [control, target] = qubits else {
        return Err(get_count_error(gate, "two qubits", qubits.len()));
    };
    Ok(TwoQubitGate {
        control: control.clone(),
        target: target.clone(),
        device_overrides: device_overrides.clone(),
    })
}

/// The error of a gate given the wrong number of qubits; `wanted` says how many it is on.
fn get_count_error(gate: QraceControlGate, wanted: &str, given: usize) -> Error {
    get_invalid(format!(
        "the gate {gate:?} is on {wanted}, and is given {given} qubits"
    ))
}
