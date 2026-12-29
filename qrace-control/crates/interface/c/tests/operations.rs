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

//! Schedules built in code through the C ABI.

#![allow(dead_code)]

mod common;

use std::ffi::{CString, c_char};
use std::ptr;

use common::*;
use qrace_control_ffi::*;

const GATES: &str = include_str!("../../rust/examples/data/gates.json");

fn text(value: &str) -> CString {
    CString::new(value).unwrap()
}

/// Makes a gate of `qrace_control_operation_gate`.
fn gate(gate: QraceControlGate, qubits: &[&str]) -> Outcome<QraceControlOperation> {
    let qubits: Vec<CString> = qubits.iter().map(|qubit| text(qubit)).collect();
    let pointers: Vec<*const c_char> = qubits.iter().map(|qubit| qubit.as_ptr()).collect();
    let mut operation = ptr::dangling_mut();
    // SAFETY: the strings are zero-terminated, and `operation` can be written to.
    let status = unsafe {
        qrace_control_operation_gate(
            gate,
            pointers.as_ptr(),
            pointers.len(),
            ptr::null(),
            0,
            &mut operation,
        )
    };
    take(status, operation)
}

fn builder(name: &str, repetitions: u32) -> Outcome<QraceControlScheduleBuilder> {
    let name = text(name);
    let mut builder = ptr::dangling_mut();
    // SAFETY: the name is zero-terminated, and `builder` can be written to.
    let status =
        unsafe { qrace_control_schedule_builder_new(name.as_ptr(), repetitions, &mut builder) };
    take(status, builder)
}

fn add(
    builder: &Handle<QraceControlScheduleBuilder>,
    operation: &Handle<QraceControlOperation>,
    placement: Option<&QraceControlPlacement>,
) -> Result<(), (QraceControlStatus, String)> {
    let placement = placement.map_or(ptr::null(), ptr::from_ref);
    // SAFETY: both handles are live, and nothing else uses the builder.
    let status = unsafe {
        qrace_control_schedule_builder_add(builder.0, operation.get(), placement, ptr::null(), 0)
    };
    match status {
        QraceControlStatus::QRACE_CONTROL_OK => Ok(()),
        status => Err((status, get_last_error())),
    }
}

fn build(builder: &Handle<QraceControlScheduleBuilder>) -> Outcome<QraceControlSchedule> {
    let mut built = ptr::dangling_mut();
    // SAFETY: the handle is live, and `built` can be written to.
    let status = unsafe { qrace_control_schedule_builder_build(builder.get(), &mut built) };
    take(status, built)
}

#[test]
fn a_schedule_built_in_code_is_the_one_read_from_json() {
    let built = builder("superpose and read out q0", 1024).unwrap();
    add(
        &built,
        &gate(QraceControlGate::QRACE_CONTROL_GATE_RESET, &["q0"]).unwrap(),
        None,
    )
    .unwrap();
    add(
        &built,
        &gate(QraceControlGate::QRACE_CONTROL_GATE_H, &["q0"]).unwrap(),
        None,
    )
    .unwrap();
    let qubit = text("q0");
    let mut rz = ptr::dangling_mut();
    // SAFETY: the string is zero-terminated, and `rz` can be written to.
    let status =
        unsafe { qrace_control_operation_rz(90.0, qubit.as_ptr(), ptr::null(), 0, &mut rz) };
    add(&built, &take(status, rz).unwrap(), None).unwrap();
    add(
        &built,
        &gate(QraceControlGate::QRACE_CONTROL_GATE_X90, &["q0"]).unwrap(),
        None,
    )
    .unwrap();
    let qubits = [qubit.as_ptr()];
    let mut measure = ptr::dangling_mut();
    // SAFETY: the strings are zero-terminated or null, and `measure` can be written to.
    let status = unsafe {
        qrace_control_operation_measure(
            qubits.as_ptr(),
            1,
            qubit.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            0,
            &mut measure,
        )
    };
    add(&built, &take(status, measure).unwrap(), None).unwrap();

    assert_eq!(build(&built).unwrap().to_json(), schedule(GATES).to_json());
}

#[test]
fn operations_are_placed_against_labels_that_are_checked_when_the_schedule_is_built() {
    let built = builder("placed", 1).unwrap();
    let label = text("first");
    let first = QraceControlPlacement {
        label: label.as_ptr(),
        rel_time: 0.0,
        ref_op: ptr::null(),
        ref_pt: 0,
        ref_pt_new: 0,
    };
    let x = gate(QraceControlGate::QRACE_CONTROL_GATE_X, &["q0"]).unwrap();
    add(&built, &x, Some(&first)).unwrap();
    let (status, message) = add(&built, &x, Some(&first)).unwrap_err();
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(message.contains("label 'first' already"), "{message}");

    let later = text("later");
    let placed = QraceControlPlacement {
        label: ptr::null(),
        rel_time: 2e-8,
        ref_op: later.as_ptr(),
        ref_pt: QraceControlReferencePoint::QRACE_CONTROL_REFERENCE_POINT_START as u32,
        ref_pt_new: QraceControlReferencePoint::QRACE_CONTROL_REFERENCE_POINT_END as u32,
    };
    add(&built, &x, Some(&placed)).unwrap();
    let (status, message) = build(&built).err().unwrap();
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(message.contains("'later'"), "{message}");

    let wrong = QraceControlPlacement {
        ref_pt: 7,
        ..placed
    };
    let (status, message) = add(&built, &x, Some(&wrong)).unwrap_err();
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(message.contains("'ref_pt' is 7"), "{message}");
}

#[test]
fn an_operation_that_cannot_be_is_refused_and_leaves_no_handle() {
    let (status, message) = gate(QraceControlGate::QRACE_CONTROL_GATE_CZ, &["q0", "q0"])
        .err()
        .unwrap();
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(message.contains("'q0' twice"), "{message}");
    let (_, message) = gate(QraceControlGate::QRACE_CONTROL_GATE_X, &["q0", "q1"])
        .err()
        .unwrap();
    assert!(message.contains("one qubit"), "{message}");
    let mut operation = ptr::dangling_mut();
    // SAFETY: `operation` can be written to.
    let status = unsafe { qrace_control_operation_idle_pulse(-1e-9, &mut operation) };
    let (status, message) = take(status, operation).err().unwrap();
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(message.contains("zero or more"), "{message}");
    let port = text("q0:mw");
    let mut operation = ptr::dangling_mut();
    // SAFETY: the string is zero-terminated, and `operation` can be written to.
    let status = unsafe {
        qrace_control_operation_timetag(
            1e-6,
            port.as_ptr(),
            ptr::null(),
            port.as_ptr(),
            ptr::null(),
            0,
            QraceControlTimeRef::QRACE_CONTROL_TIME_REF_PORT as u32,
            ptr::null(),
            0.0,
            0.0,
            &mut operation,
        )
    };
    let (_, message) = take(status, operation).err().unwrap();
    assert!(message.contains("'time_ref_port'"), "{message}");
}

#[test]
fn a_loop_of_a_conditional_of_a_pulse_is_built() {
    let port = text("q0:mw");
    let mut pulse = ptr::dangling_mut();
    let amplitude = QraceControlComplex { re: 0.5, im: 0.0 };
    // SAFETY: the string is zero-terminated, and `pulse` can be written to.
    let status = unsafe {
        qrace_control_operation_square_pulse(
            amplitude,
            2e-8,
            port.as_ptr(),
            ptr::null(),
            0.0,
            &mut pulse,
        )
    };
    let pulse = take(status, pulse).unwrap();
    let label = text("m0");
    let labels = [label.as_ptr()];
    let mut conditional = ptr::dangling_mut();
    // SAFETY: the handle is live, the label zero-terminated, and `conditional` can be written to.
    let status = unsafe {
        qrace_control_operation_conditional(pulse.get(), labels.as_ptr(), 1, 0, &mut conditional)
    };
    let conditional = take(status, conditional).unwrap();
    let mut looped = ptr::dangling_mut();
    let strategy = QraceControlLoopStrategy::QRACE_CONTROL_LOOP_STRATEGY_REALTIME as u32;
    // SAFETY: the handle is live, and `looped` can be written to.
    let status =
        unsafe { qrace_control_operation_loop(conditional.get(), 3, strategy, &mut looped) };
    let looped = take(status, looped).unwrap();
    let built = builder("", 1).unwrap();
    add(&built, &looped, None).unwrap();

    let written = build(&built).unwrap().to_json();
    let operation = &written["operations"][0];
    assert_eq!(operation["name"], "LoopOperation");
    assert_eq!(operation["strategy"], "realtime");
    assert_eq!(operation["body"]["name"], "ConditionalOperation");
    assert_eq!(operation["body"]["body"]["clock"], "cl0.baseband");
}
