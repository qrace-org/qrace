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

//! The state a circuit leaves, as the amplitude of each value of its qubits.

use alqontrol::{Complex64, Statevector};

use crate::circuit::AlqQuantumCircuit;
use crate::error::{AlqStatus, get_null_error, run};
use crate::handles::{free, get, put};

/// `AlqComplex` is read from the memory of a `Complex64`, so the two must be as large.
const _: () = assert!(size_of::<AlqComplex>() == size_of::<Complex64>());

/// A complex number: a real and an imaginary part.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AlqComplex {
    pub re: f64,
    pub im: f64,
}

/// The state of the qubits of a circuit: an amplitude for each value they can have.
pub struct AlqStatevector(Statevector);

/// Gives the state a circuit that neither measures nor resets leaves.
///
/// On success `*statevector` is a handle to free with `alq_statevector_free`; on failure it is
/// null. A circuit that measures or resets is `ALQ_INVALID_INPUT`, since it leaves a different
/// state from shot to shot, and one of more than 28 qubits is `ALQ_UNSUPPORTED`.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `statevector` must point to memory a pointer
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_get_statevector(
    circuit: *const AlqQuantumCircuit,
    statevector: *mut *mut AlqStatevector,
) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(statevector, "statevector", || {
            let handle = get(circuit, "circuit")?;
            let statevector = alqontrol::get_statevector(&handle.circuit)?;
            Ok(AlqStatevector(statevector))
        })
    }
}

/// Writes to `*amplitudes` the amplitudes of the state, and to `*amplitude_count` how many
/// there are: 2 to the power of the qubits.
///
/// The amplitude at an index is that of the value of the qubits whose number the index is,
/// where bit `q` of the number is qubit `q`. The array is the state's, and valid until the
/// state is freed. On a failure neither is written.
///
/// # Safety
///
/// `statevector` must be a handle of a state, and `amplitudes` and `amplitude_count` must point
/// to memory a pointer and a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_statevector_get_amplitudes(
    statevector: *const AlqStatevector,
    amplitudes: *mut *const AlqComplex,
    amplitude_count: *mut usize,
) -> AlqStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let statevector = unsafe { get(statevector, "statevector") }?;
        if amplitudes.is_null() {
            return Err(get_null_error("amplitudes"));
        }
        if amplitude_count.is_null() {
            return Err(get_null_error("amplitude_count"));
        }
        // A `Complex64` is laid out as C lays out a struct of a real and an imaginary double,
        // which is what an `AlqComplex` is: the amplitudes are read where they are, not copied.
        let values = statevector.0.amplitudes();
        let first = values.as_ptr().cast::<AlqComplex>();
        // SAFETY: neither is null, and the caller guarantees both can be written to.
        unsafe {
            amplitudes.write(first);
            amplitude_count.write(values.len());
        }
        Ok(())
    })
}

/// Frees a state. Passing null does nothing.
///
/// # Safety
///
/// `statevector` must be null or a handle of a state that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_statevector_free(statevector: *mut AlqStatevector) {
    // SAFETY: as the caller guarantees.
    unsafe { free(statevector) }
}
