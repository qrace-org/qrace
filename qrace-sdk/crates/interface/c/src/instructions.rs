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

//! The C functions of the instructions a circuit comes to: each gate, measurement and wait in its
//! order.

use std::ffi::{CString, c_char};

use qrace_sdk::Result;
use qrace_sdk::evaluator::Instruction;

use crate::arrays::set_array;
use crate::circuit::QraceQuantumCircuit;
use crate::error::{QraceStatus, get_invalid, run};
use crate::handles::{free, get, put, set};
use crate::text::get_c_string;

/// The instructions of a circuit, or of one side of an `if`, in the order they are done.
pub struct QraceInstructions {
    entries: Vec<Entry>,
}

/// One instruction, with what C borrows of it.
struct Entry {
    name: CString,
    params: Vec<f64>,
    qubits: Vec<usize>,
    clbits: Vec<usize>,
    /// The bits an `if` reads, and the numbers they make that its first block is done for.
    condition_clbits: Vec<usize>,
    condition_values: Vec<u64>,
    if_block: Vec<Instruction>,
    else_block: Vec<Instruction>,
}

/// Gives the instructions a circuit comes to: its loops are run, its definitions are opened down to
/// the gates of `stdgates.inc`, and its angles are worked out.
///
/// On success `*instructions` is a handle to free with `qrace_instructions_free`; on failure it is
/// null. A circuit with parameters that have no value is `QRACE_INVALID_INPUT`, and one that decides
/// anything but an `if` or a `switch` by what it measures is `QRACE_UNSUPPORTED`.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `instructions` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_get_instructions(
    circuit: *const QraceQuantumCircuit,
    instructions: *mut *mut QraceInstructions,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(instructions, "instructions", || {
            let handle = get(circuit, "circuit")?;
            QraceInstructions::new(&handle.circuit.evaluate()?.instructions)
        })
    }
}

/// Writes to `*count` how many instructions there are.
///
/// # Safety
///
/// `instructions` must be a handle of instructions, and `count` must point to memory a `size_t` can
/// be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_instructions_get_count(
    instructions: *const QraceInstructions,
    count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let instructions = unsafe { get(instructions, "instructions") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(count, "count", instructions.entries.len()) }
    })
}

/// Writes to `*name` what the instruction at `index` is called: the name of a gate, or `gphase`,
/// `measure`, `reset`, `barrier`, `delay`, `set_bit` or `if_else`.
///
/// It is zero-terminated text the instructions own, valid until they are freed.
///
/// # Safety
///
/// `instructions` must be a handle of instructions, and `name` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_instructions_get_name(
    instructions: *const QraceInstructions,
    index: usize,
    name: *mut *const c_char,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let entry = unsafe { get_entry(instructions, index) }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(name, "name", entry.name.as_ptr()) }
    })
}

/// Writes to `*params` the numbers of the instruction at `index`, and to `*param_count` how many
/// there are: the angles of a gate or a phase in radians, the seconds of a delay, or the 0 or 1 that
/// `set_bit` gives a bit.
///
/// The array is the instructions', valid until they are freed.
///
/// # Safety
///
/// `instructions` must be a handle of instructions, `params` must point to memory a pointer can be
/// written to, and `param_count` to memory a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_instructions_get_params(
    instructions: *const QraceInstructions,
    index: usize,
    params: *mut *const f64,
    param_count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let found = unsafe { &get_entry(instructions, index)?.params };
        let names = ["params", "param_count"];
        // SAFETY: as the caller guarantees.
        unsafe { set_array(params, param_count, names, found.as_ptr(), found.len()) }
    })
}

/// Writes to `*qubits` the qubits that the instruction at `index` is on, and to `*qubit_count` how
/// many there are. The controls of a gate come first, and one of an `if_else` may come twice.
///
/// The array is the instructions', valid until they are freed.
///
/// # Safety
///
/// `instructions` must be a handle of instructions, `qubits` must point to memory a pointer can be
/// written to, and `qubit_count` to memory a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_instructions_get_qubits(
    instructions: *const QraceInstructions,
    index: usize,
    qubits: *mut *const usize,
    qubit_count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let found = unsafe { &get_entry(instructions, index)?.qubits };
        let names = ["qubits", "qubit_count"];
        // SAFETY: as the caller guarantees.
        unsafe { set_array(qubits, qubit_count, names, found.as_ptr(), found.len()) }
    })
}

/// Writes to `*clbits` the bits that the instruction at `index` writes, and to `*clbit_count` how
/// many there are. Those an `if_else` reads come before them, and one may come twice.
///
/// The array is the instructions', valid until they are freed.
///
/// # Safety
///
/// `instructions` must be a handle of instructions, `clbits` must point to memory a pointer can be
/// written to, and `clbit_count` to memory a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_instructions_get_clbits(
    instructions: *const QraceInstructions,
    index: usize,
    clbits: *mut *const usize,
    clbit_count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let found = unsafe { &get_entry(instructions, index)?.clbits };
        let names = ["clbits", "clbit_count"];
        // SAFETY: as the caller guarantees.
        unsafe { set_array(clbits, clbit_count, names, found.as_ptr(), found.len()) }
    })
}

/// Writes to `*clbits` the bits that the `if_else` at `index` is decided by, and to `*clbit_count`
/// how many there are: none for any other instruction.
///
/// The array is the instructions', valid until they are freed.
///
/// # Safety
///
/// `instructions` must be a handle of instructions, `clbits` must point to memory a pointer can be
/// written to, and `clbit_count` to memory a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_instructions_get_condition_clbits(
    instructions: *const QraceInstructions,
    index: usize,
    clbits: *mut *const usize,
    clbit_count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let found = unsafe { &get_entry(instructions, index)?.condition_clbits };
        let names = ["clbits", "clbit_count"];
        // SAFETY: as the caller guarantees.
        unsafe { set_array(clbits, clbit_count, names, found.as_ptr(), found.len()) }
    })
}

/// Writes to `*values` the numbers for which the `if_else` at `index` does its first block, and to
/// `*value_count` how many there are. The first of the bits that decide is the lowest bit of a
/// number. For any other number the `else` is done.
///
/// The array is the instructions', valid until they are freed.
///
/// # Safety
///
/// `instructions` must be a handle of instructions, `values` must point to memory a pointer can be
/// written to, and `value_count` to memory a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_instructions_get_condition_values(
    instructions: *const QraceInstructions,
    index: usize,
    values: *mut *const u64,
    value_count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let found = unsafe { &get_entry(instructions, index)?.condition_values };
        let names = ["values", "value_count"];
        // SAFETY: as the caller guarantees.
        unsafe { set_array(values, value_count, names, found.as_ptr(), found.len()) }
    })
}

/// Gives what the `if_else` at `index` does if its condition holds: no instructions for one that is
/// no `if_else`.
///
/// On success `*block` is a handle of its own, to free with `qrace_instructions_free`; on failure it
/// is null.
///
/// # Safety
///
/// `instructions` must be a handle of instructions, and `block` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_instructions_get_if_block(
    instructions: *const QraceInstructions,
    index: usize,
    block: *mut *mut QraceInstructions,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(block, "block", || {
            QraceInstructions::new(&get_entry(instructions, index)?.if_block)
        })
    }
}

/// Gives what the `if_else` at `index` does if its condition does not hold: no instructions for one
/// without an `else`, or for one that is no `if_else`.
///
/// On success `*block` is a handle of its own, to free with `qrace_instructions_free`; on failure it
/// is null.
///
/// # Safety
///
/// `instructions` must be a handle of instructions, and `block` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_instructions_get_else_block(
    instructions: *const QraceInstructions,
    index: usize,
    block: *mut *mut QraceInstructions,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(block, "block", || {
            QraceInstructions::new(&get_entry(instructions, index)?.else_block)
        })
    }
}

/// Frees instructions. Passing null does nothing.
///
/// # Safety
///
/// `instructions` must be null or a handle of instructions that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_instructions_free(instructions: *mut QraceInstructions) {
    // SAFETY: as the caller guarantees.
    unsafe { free(instructions) }
}

/// The instruction at an index, or an error that says how many there are.
///
/// # Safety
///
/// `instructions` must be null or a handle of instructions that lives as long as the entry is used.
unsafe fn get_entry<'a>(instructions: *const QraceInstructions, index: usize) -> Result<&'a Entry> {
    // SAFETY: as the caller guarantees.
    let entries = unsafe { &get(instructions, "instructions")?.entries };
    entries.get(index).ok_or_else(|| {
        let length = entries.len();
        get_invalid(format!(
            "there is no instruction {index}: there are {length}"
        ))
    })
}

impl QraceInstructions {
    fn new(instructions: &[Instruction]) -> Result<Self> {
        let mut entries = Vec::with_capacity(instructions.len());
        for instruction in instructions {
            entries.push(Entry::new(instruction)?);
        }
        Ok(Self { entries })
    }
}

impl Entry {
    fn new(instruction: &Instruction) -> Result<Self> {
        let mut entry = Self {
            name: get_c_string(&instruction.name())?,
            params: instruction.params(),
            qubits: instruction.qubits(),
            clbits: instruction.clbits(),
            condition_clbits: Vec::new(),
            condition_values: Vec::new(),
            if_block: Vec::new(),
            else_block: Vec::new(),
        };
        if let Instruction::Branch(branch) = instruction {
            entry.condition_clbits.clone_from(&branch.condition.clbits);
            entry.condition_values = branch.condition.values();
            entry.if_block.clone_from(&branch.if_block);
            entry.else_block.clone_from(&branch.else_block);
        }
        Ok(entry)
    }
}
