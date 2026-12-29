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

//! A circuit across the boundary: made, added to, and written as OpenQASM 3.

use std::ffi::{CString, c_char};
use std::path::Path;

use qrace_sdk::{QuantumCircuit, Register, Result};

use crate::arrays::get_array;
use crate::error::{QraceStatus, get_invalid, run};
use crate::handles::{free, get, get_mut, put, set};
use crate::text::{get_c_string, get_text, get_texts, put_text};

/// A quantum circuit: an OpenQASM 3 program, and what is added to it.
///
/// A qubit is the number of its place among the qubits of the circuit, from 0, and a bit that
/// of its place among the bits.
pub struct QraceQuantumCircuit {
    pub(crate) circuit: QuantumCircuit,
    /// The names of the registers as C reads text, which an `QraceRegister` points to.
    pub(crate) qreg_names: Vec<CString>,
    pub(crate) creg_names: Vec<CString>,
    /// The names of the parameters, which a caller is given as they are here.
    pub(crate) parameter_names: Vec<CString>,
}

/// Makes a circuit of `num_qubits` qubits in a register `q` and `num_clbits` bits in a register
/// `c`, with the gates of `stdgates.inc`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null. More than 65536 qubits, or as many bits, is `QRACE_INVALID_INPUT`.
///
/// # Safety
///
/// `circuit` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_new(
    num_qubits: usize,
    num_clbits: usize,
    circuit: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(circuit, "circuit", || {
            QraceQuantumCircuit::new(QuantumCircuit::new(num_qubits, num_clbits)?)
        })
    }
}

/// Reads the circuit an OpenQASM 3 program is. All of the program is kept. An OpenQASM 2 program
/// is read too, converted first as `qrace_convert_qasm2` converts one.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
///
/// # Safety
///
/// `qasm` must be zero-terminated text, and `circuit` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_from_qasm(
    qasm: *const c_char,
    circuit: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(circuit, "circuit", || {
            let qasm = get_text(qasm, "qasm")?;
            QraceQuantumCircuit::new(QuantumCircuit::from_qasm(qasm)?)
        })
    }
}

/// Reads the circuit of an OpenQASM 3 program in a file. A file the program includes is read
/// from beside it, and its statements are part of the circuit.
///
/// `path` is where the file is, as UTF-8 text. On success `*circuit` is a handle to free with
/// `qrace_quantum_circuit_free`; on failure it is null. A mistake in an included file is at the
/// line and column of the `include`, and its message names the file and the place in it. A
/// program that holds a zero byte, where a text of C ends, is refused.
///
/// # Safety
///
/// `path` must be zero-terminated text, and `circuit` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_from_qasm_file(
    path: *const c_char,
    circuit: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(circuit, "circuit", || {
            let path = get_text(path, "path")?;
            let read = QuantumCircuit::from_qasm_file(Path::new(path))?;
            check_fits_in_text(&read)?;
            QraceQuantumCircuit::new(read)
        })
    }
}

/// Makes a circuit that is the same as another, and apart from it: a change to one is no change
/// to the other. One may then be simulated on a thread while the other is added to.
///
/// On success `*copy` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `copy` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_copy(
    circuit: *const QraceQuantumCircuit,
    copy: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(copy, "copy", || {
            let handle = get(circuit, "circuit")?;
            QraceQuantumCircuit::new(handle.circuit.clone())
        })
    }
}

/// Adds `size` qubits under a name. They are numbered after the qubits there are.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit that nothing else is using, and `name`
/// zero-terminated text.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_add_quantum_register(
    circuit: *mut QraceQuantumCircuit,
    size: usize,
    name: *const c_char,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        change(circuit, |circuit| {
            let name = get_text(name, "name")?;
            circuit.add_quantum_register(size, name)
        })
    }
}

/// Adds `size` bits under a name. They are numbered after the bits there are.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit that nothing else is using, and `name`
/// zero-terminated text.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_add_classical_register(
    circuit: *mut QraceQuantumCircuit,
    size: usize,
    name: *const c_char,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        change(circuit, |circuit| {
            let name = get_text(name, "name")?;
            circuit.add_classical_register(size, name)
        })
    }
}

/// Applies a gate by its name: `U`, a gate of `stdgates.inc`, or one the program defines. It is
/// what the `h`, `cx` and `rz` of a wrapper call.
///
/// `params` are the angles of the gate, in radians, and `qubits` what it is on, in Qiskit's
/// order: controls before targets. `rz` is `("rz", &phi, 1, &qubit, 1)`.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit that nothing else is using, `name` zero-terminated
/// text, `params` an array of `param_count` doubles and `qubits` one of `qubit_count` numbers.
/// An array of none may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_append(
    circuit: *mut QraceQuantumCircuit,
    name: *const c_char,
    params: *const f64,
    param_count: usize,
    qubits: *const usize,
    qubit_count: usize,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        change(circuit, |circuit| {
            let name = get_text(name, "name")?;
            let params = get_array(params, param_count, "params")?;
            let qubits = get_array(qubits, qubit_count, "qubits")?;
            circuit.append(name, params, qubits)
        })
    }
}

/// Applies a gate by its name, with angles written as OpenQASM 3 writes them: `theta`, or
/// `2 * theta + pi / 2`.
///
/// A name in `params` that the program does not have is a new parameter of the circuit, for
/// `qrace_quantum_circuit_assign_parameters` to give a value.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit that nothing else is using, `name` zero-terminated
/// text, `params` an array of `param_count` such texts and `qubits` one of `qubit_count` numbers.
/// An array of none may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_append_expressions(
    circuit: *mut QraceQuantumCircuit,
    name: *const c_char,
    params: *const *const c_char,
    param_count: usize,
    qubits: *const usize,
    qubit_count: usize,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        change(circuit, |circuit| {
            let name = get_text(name, "name")?;
            let params = get_texts(params, param_count, "params")?;
            let qubits = get_array(qubits, qubit_count, "qubits")?;
            circuit.append_expressions(name, &params, qubits)
        })
    }
}

/// Measures a qubit into a bit.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_measure(
    circuit: *mut QraceQuantumCircuit,
    qubit: usize,
    clbit: usize,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe { change(circuit, |circuit| circuit.measure(qubit, clbit)) }
}

/// Measures every qubit into a new register of bits, `meas`, after a barrier.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_measure_all(
    circuit: *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe { change(circuit, QuantumCircuit::measure_all) }
}

/// Puts a qubit back to 0.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_reset(
    circuit: *mut QraceQuantumCircuit,
    qubit: usize,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe { change(circuit, |circuit| circuit.reset(qubit)) }
}

/// Keeps what is before it on these qubits apart from what is after it, in a drawing and when
/// gates are merged. With no qubits, `qubit_count` 0, it is on all of them.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit that nothing else is using, and `qubits` an array of
/// `qubit_count` numbers, which may be null if there are none.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_barrier(
    circuit: *mut QraceQuantumCircuit,
    qubits: *const usize,
    qubit_count: usize,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        change(circuit, |circuit| {
            let qubits = get_array(qubits, qubit_count, "qubits")?;
            circuit.barrier(qubits)
        })
    }
}

/// Makes these qubits wait for a duration in a unit: `ns`, `us`, `ms` or `s`. With no qubits,
/// `qubit_count` 0, all of them wait. A duration below 0, or one that is no number, is refused.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit that nothing else is using, `qubits` an array of
/// `qubit_count` numbers, which may be null if there are none, and `unit` zero-terminated text.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_delay(
    circuit: *mut QraceQuantumCircuit,
    duration: f64,
    qubits: *const usize,
    qubit_count: usize,
    unit: *const c_char,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        change(circuit, |circuit| {
            let qubits = get_array(qubits, qubit_count, "qubits")?;
            let unit = get_text(unit, "unit")?;
            circuit.delay(duration, qubits, unit)
        })
    }
}

/// Writes to `*num_qubits` how many qubits the circuit has.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `num_qubits` must point to memory a `size_t`
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_num_qubits(
    circuit: *const QraceQuantumCircuit,
    num_qubits: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(circuit, "circuit") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(num_qubits, "num_qubits", handle.circuit.num_qubits()) }
    })
}

/// Writes to `*num_clbits` how many bits the circuit has.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `num_clbits` must point to memory a `size_t`
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_num_clbits(
    circuit: *const QraceQuantumCircuit,
    num_clbits: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(circuit, "circuit") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(num_clbits, "num_clbits", handle.circuit.num_clbits()) }
    })
}

/// Writes the circuit as the text of an OpenQASM 3 program.
///
/// On success `*qasm` is text to free with `qrace_free_string`; on failure it is null.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `qasm` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_to_qasm(
    circuit: *const QraceQuantumCircuit,
    qasm: *mut *mut c_char,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put_text(qasm, "qasm", || {
            let handle = get(circuit, "circuit")?;
            Ok(handle.circuit.to_qasm())
        })
    }
}

/// Frees a circuit. Passing null does nothing.
///
/// # Safety
///
/// `circuit` must be null or a handle of a circuit that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_free(circuit: *mut QraceQuantumCircuit) {
    // SAFETY: as the caller guarantees.
    unsafe { free(circuit) }
}

impl QraceQuantumCircuit {
    /// A circuit with the names C borrows from its handle.
    pub(crate) fn new(circuit: QuantumCircuit) -> Result<Self> {
        let mut handle = Self {
            circuit,
            qreg_names: Vec::new(),
            creg_names: Vec::new(),
            parameter_names: Vec::new(),
        };
        handle.name_new_registers()?;
        handle.name_new_parameters()?;
        Ok(handle)
    }

    /// Keeps the names of the registers that have none kept yet. A circuit is only ever given
    /// more registers, after the ones it has.
    fn name_new_registers(&mut self) -> Result<()> {
        add_names(&mut self.qreg_names, self.circuit.qregs())?;
        add_names(&mut self.creg_names, self.circuit.cregs())
    }

    /// Keeps the names of the parameters that have none kept yet, each at the place of its
    /// parameter. A name kept already is moved and not made again: a caller may still read it.
    fn name_new_parameters(&mut self) -> Result<()> {
        let parameters = self.circuit.parameters();
        for (place, parameter) in parameters.iter().enumerate() {
            let kept = self.parameter_names.get(place);
            if kept.is_none_or(|name| name.as_bytes() != parameter.as_bytes()) {
                let name = get_c_string(parameter)?;
                self.parameter_names.insert(place, name);
            }
        }
        Ok(())
    }
}

/// Changes a circuit, and keeps the names of the registers and the parameters the change added.
///
/// # Safety
///
/// `circuit` must be null or a handle of a circuit that nothing else is using.
unsafe fn change(
    circuit: *mut QraceQuantumCircuit,
    action: impl FnOnce(&mut QuantumCircuit) -> Result<()>,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get_mut(circuit, "circuit") }?;
        let outcome = action(&mut handle.circuit);
        handle.name_new_registers()?;
        if handle.circuit.parameters().len() > handle.parameter_names.len() {
            handle.name_new_parameters()?;
        }
        outcome
    })
}

/// Refuses a circuit whose program cannot be given to C as text.
fn check_fits_in_text(circuit: &QuantumCircuit) -> Result<()> {
    if circuit.to_qasm().contains('\0') {
        return Err(get_invalid("the program holds a zero byte".to_owned()));
    }
    Ok(())
}

/// Adds the names of the registers that come after those named already.
fn add_names(names: &mut Vec<CString>, registers: &[Register]) -> Result<()> {
    for register in &registers[names.len()..] {
        names.push(get_c_string(&register.name)?);
    }
    Ok(())
}
