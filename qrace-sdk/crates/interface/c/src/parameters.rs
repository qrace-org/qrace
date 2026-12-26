// This code is part of alqontrol.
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

//! The parameters of a circuit: the inputs of its program, and the circuit with values for them.

use std::ffi::c_char;

use alqontrol::Result;

use crate::arrays::get_array;
use crate::circuit::AlqQuantumCircuit;
use crate::error::{AlqStatus, get_invalid, run};
use crate::handles::{get, put, set};
use crate::text::get_texts;

/// Writes to `*count` how many parameters the circuit has: the inputs of its program that are
/// yet to be given a value, as `input float theta;`.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `count` must point to memory a `size_t` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_quantum_circuit_get_parameter_count(
    circuit: *const AlqQuantumCircuit,
    count: *mut usize,
) -> AlqStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(circuit, "circuit") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(count, "count", handle.parameter_names.len()) }
    })
}

/// Writes to `*name` the name of the parameter at `index`, from 0. The parameters are in the
/// order the program declares them.
///
/// The name is zero-terminated text the circuit owns: do not free it. It is valid until the
/// circuit is freed.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `name` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_quantum_circuit_get_parameter(
    circuit: *const AlqQuantumCircuit,
    index: usize,
    name: *mut *const c_char,
) -> AlqStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(circuit, "circuit") }?;
        let Some(found) = handle.parameter_names.get(index) else {
            let count = handle.parameter_names.len();
            let message = format!("there is no parameter {index}: the circuit has {count}");
            return Err(get_invalid(message));
        };
        // SAFETY: as the caller guarantees.
        unsafe { set(name, "name", found.as_ptr()) }
    })
}

/// Makes the circuit with parameters given values: `values[i]` is for the parameter
/// `names[i]`. The parameters it is not given stay parameters, and `circuit` is not changed.
///
/// An integer is given as a whole number, and a `bool` or a `bit` as 0 or 1. On success
/// `*assigned` is a handle to free with `alq_quantum_circuit_free`; on failure it is null. A
/// name that is no parameter of the circuit is `ALQ_INVALID_INPUT`, and so are names and values
/// that are not as many.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, `names` must point to `name_count` pointers to
/// zero-terminated text, `values` to `value_count` doubles, and `assigned` to memory a pointer
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_quantum_circuit_assign_parameters(
    circuit: *const AlqQuantumCircuit,
    names: *const *const c_char,
    name_count: usize,
    values: *const f64,
    value_count: usize,
    assigned: *mut *mut AlqQuantumCircuit,
) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(assigned, "assigned", || {
            let handle = get(circuit, "circuit")?;
            let names = get_texts(names, name_count, "names")?;
            let values = get_array(values, value_count, "values")?;
            let named_values = pair(&names, values)?;
            AlqQuantumCircuit::new(handle.circuit.assign_parameters(&named_values)?)
        })
    }
}

/// Each name with the value at its place.
fn pair<'a>(names: &[&'a str], values: &[f64]) -> Result<Vec<(&'a str, f64)>> {
    if names.len() != values.len() {
        let message = format!(
            "each name has a value: 'names' has {} and 'values' has {}",
            names.len(),
            values.len()
        );
        return Err(get_invalid(message));
    }
    // `zip` walks two lists side by side, as it does in Python, and `copied` gives each value
    // itself where the lists hold borrowed ones.
    Ok(names.iter().copied().zip(values.iter().copied()).collect())
}
