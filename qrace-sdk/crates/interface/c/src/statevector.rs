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

use std::sync::OnceLock;

use alqontrol::{Complex64, Statevector};

use crate::arrays::set_array;
use crate::circuit::AlqQuantumCircuit;
use crate::error::{AlqStatus, get_invalid, run};
use crate::handles::{free, get, put, set};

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
pub struct AlqStatevector {
    pub(crate) statevector: Statevector,
    /// Worked out on the first call that asks for them, which `OnceLock` keeps, so that the
    /// array a caller is given is valid as long as the state.
    probabilities: OnceLock<Vec<f64>>,
}

impl AlqStatevector {
    fn get_probabilities(&self) -> &[f64] {
        self.probabilities
            .get_or_init(|| self.statevector.probabilities())
    }
}

/// Gives the state a circuit leaves that neither measures nor resets a qubit it has used.
///
/// On success `*statevector` is a handle to free with `alq_statevector_free`; on failure it is
/// null. Any other circuit is `ALQ_INVALID_INPUT`, since it leaves a different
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
            Ok(AlqStatevector {
                statevector,
                probabilities: OnceLock::new(),
            })
        })
    }
}

/// Writes to `*num_qubits` how many qubits the state is of.
///
/// # Safety
///
/// `statevector` must be a handle of a state, and `num_qubits` must point to memory a `size_t`
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_statevector_num_qubits(
    statevector: *const AlqStatevector,
    num_qubits: *mut usize,
) -> AlqStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(statevector, "statevector") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(num_qubits, "num_qubits", handle.statevector.num_qubits()) }
    })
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
        let handle = unsafe { get(statevector, "statevector") }?;
        let values = handle.statevector.amplitudes();
        // A `Complex64` is laid out as C lays out a struct of a real and an imaginary double,
        // which is what an `AlqComplex` is: the amplitudes are read where they are, not copied.
        let first = values.as_ptr().cast::<AlqComplex>();
        let names = ["amplitudes", "amplitude_count"];
        // SAFETY: as the caller guarantees.
        unsafe { set_array(amplitudes, amplitude_count, names, first, values.len()) }
    })
}

/// Writes to `*amplitude` one amplitude of the state: the one at `index` of the array
/// `alq_statevector_get_amplitudes` gives.
///
/// An index past the last amplitude is `ALQ_INVALID_INPUT`.
///
/// # Safety
///
/// `statevector` must be a handle of a state, and `amplitude` must point to memory an
/// `AlqComplex` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_statevector_get_amplitude(
    statevector: *const AlqStatevector,
    index: usize,
    amplitude: *mut AlqComplex,
) -> AlqStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(statevector, "statevector") }?;
        let values = handle.statevector.amplitudes();
        let Some(value) = values.get(index) else {
            let count = values.len();
            let message = format!("there is no amplitude {index}: the state has {count}");
            return Err(get_invalid(message));
        };
        let found = AlqComplex {
            re: value.re,
            im: value.im,
        };
        // SAFETY: as the caller guarantees.
        unsafe { set(amplitude, "amplitude", found) }
    })
}

/// Writes to `*probabilities` how likely each value of the qubits is to be measured, and to
/// `*probabilities_count` how many there are: 2 to the power of the qubits.
///
/// The probability at an index is that of the value whose number the index is, as with
/// `alq_statevector_get_amplitudes`. The array is the state's, and valid until the state is
/// freed. The first call works it out, and takes half as much memory again as the state does.
/// On a failure neither is written.
///
/// # Safety
///
/// `statevector` must be a handle of a state, and `probabilities` and `probabilities_count` must
/// point to memory a pointer and a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_statevector_get_probabilities(
    statevector: *const AlqStatevector,
    probabilities: *mut *const f64,
    probabilities_count: *mut usize,
) -> AlqStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(statevector, "statevector") }?;
        let values = handle.get_probabilities();
        let names = ["probabilities", "probabilities_count"];
        // SAFETY: as the caller guarantees.
        unsafe {
            set_array(
                probabilities,
                probabilities_count,
                names,
                values.as_ptr(),
                values.len(),
            )
        }
    })
}

/// Writes to `*probabilities` a part of what `alq_statevector_get_probabilities` gives, from the
/// index `first` up to, and not with, the index `end`, and to `*probabilities_count` how many
/// they are.
///
/// It is for a language that copies an array, and has no room for all of it at once. The array
/// is the state's, and valid until the state is freed. A part that is not within the
/// probabilities is `ALQ_INVALID_INPUT`. On a failure neither is written.
///
/// # Safety
///
/// `statevector` must be a handle of a state, and `probabilities` and `probabilities_count` must
/// point to memory a pointer and a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_statevector_get_probabilities_between(
    statevector: *const AlqStatevector,
    first: usize,
    end: usize,
    probabilities: *mut *const f64,
    probabilities_count: *mut usize,
) -> AlqStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(statevector, "statevector") }?;
        let values = handle.get_probabilities();
        let Some(part) = values.get(first..end) else {
            let count = values.len();
            let message = format!("{first} to {end} is no part of the {count} probabilities");
            return Err(get_invalid(message));
        };
        let names = ["probabilities", "probabilities_count"];
        // SAFETY: as the caller guarantees.
        unsafe {
            set_array(
                probabilities,
                probabilities_count,
                names,
                part.as_ptr(),
                part.len(),
            )
        }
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
