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

//! Gates, measurements and resets, as operations of a schedule.

use std::ffi::c_char;

use rfqontrol::schedule::{GateOperation, Operation, QubitGate, QubitsGate, TwoQubitGate};

use super::{
    RfqDeviceOverride, RfqGate, RfqOperation, get_invalid, get_optional, get_overrides, get_string,
    get_strings, get_value, get_variant, make,
};
use crate::error::RfqStatus;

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
