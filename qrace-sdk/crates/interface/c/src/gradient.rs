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

//! How fast the value of an observable grows with each parameter of a circuit.

use std::ffi::c_char;

use crate::arrays::{get_array, pair, set_array};
use crate::circuit::AlqQuantumCircuit;
use crate::error::{AlqStatus, run};
use crate::handles::{free, get, put};
use crate::observables::AlqSparsePauliOp;
use crate::text::get_texts;

/// How fast the value of an observable grows with each parameter of a circuit: a number a
/// parameter.
pub struct AlqGradient(Vec<f64>);

/// Works out how fast the value of an observable that a circuit is expected to measure grows with
/// each of its parameters, where the parameter `names[i]` has the value `values[i]`. Every
/// parameter is given one.
///
/// The circuit is one that `alq_get_statevector` takes, whose gates change smoothly with its
/// parameters: any other is `ALQ_INVALID_INPUT`. It is run once forward and once back, whatever
/// the number of its parameters. On success `*gradient` is a handle to free with
/// `alq_gradient_free`; on failure it is null.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, `names` must point to `name_count` pointers to
/// zero-terminated text, `values` to `value_count` doubles, `observable` must be a handle of an
/// observable, and `gradient` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_get_gradient(
    circuit: *const AlqQuantumCircuit,
    names: *const *const c_char,
    name_count: usize,
    values: *const f64,
    value_count: usize,
    observable: *const AlqSparsePauliOp,
    gradient: *mut *mut AlqGradient,
) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(gradient, "gradient", || {
            let handle = get(circuit, "circuit")?;
            let names = get_texts(names, name_count, "names")?;
            let values = get_array(values, value_count, "values")?;
            let named_values = pair(&names, values, ["names", "values"])?;
            let operator = &get(observable, "observable")?.operator;
            let slopes = alqontrol::get_gradient(&handle.circuit, &named_values, operator)?;
            Ok(AlqGradient(slopes))
        })
    }
}

/// Writes to `*values` the numbers of a gradient, in the order of the circuit's parameters, and to
/// `*value_count` how many there are. The array is the gradient's, and valid until the gradient is
/// freed. On a failure neither is written.
///
/// # Safety
///
/// `gradient` must be a handle of a gradient, `values` must point to memory a pointer can be
/// written to, and `value_count` to memory a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_gradient_get_values(
    gradient: *const AlqGradient,
    values: *mut *const f64,
    value_count: *mut usize,
) -> AlqStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let slopes = &unsafe { get(gradient, "gradient") }?.0;
        let names = ["values", "value_count"];
        // SAFETY: as the caller guarantees.
        unsafe { set_array(values, value_count, names, slopes.as_ptr(), slopes.len()) }
    })
}

/// Frees a gradient. Passing null does nothing.
///
/// # Safety
///
/// `gradient` must be null or a handle of a gradient that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_gradient_free(gradient: *mut AlqGradient) {
    // SAFETY: as the caller guarantees.
    unsafe { free(gradient) }
}
