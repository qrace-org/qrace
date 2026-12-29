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

//! The state a circuit leaves, as the amplitude of each value of its qubits.

use std::ffi::c_char;
use std::sync::OnceLock;

use qrace_sdk::{Complex64, Statevector};

use crate::arrays::{get_array, set_array};
use crate::circuit::QraceQuantumCircuit;
use crate::counts::QraceCounts;
use crate::error::{QraceStatus, get_invalid, run};
use crate::handles::{free, get, put, set};
use crate::text::{get_text, put_text};

/// `QraceComplex` is read from the memory of a `Complex64`, so the two must be as large.
const _: () = assert!(size_of::<QraceComplex>() == size_of::<Complex64>());

/// A complex number: a real and an imaginary part.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QraceComplex {
    pub re: f64,
    pub im: f64,
}

/// The state of the qubits of a circuit: an amplitude for each value they can have.
pub struct QraceStatevector {
    pub(crate) statevector: Statevector,
    /// Worked out on the first call that asks for them, which `OnceLock` keeps, so that the
    /// array a caller is given is valid as long as the state.
    probabilities: OnceLock<Vec<f64>>,
}

/// What some qubits of a state were measured as, and the state after that.
pub struct QraceMeasuredState {
    value: String,
    after: Statevector,
}

/// Gives the state a circuit leaves that neither measures nor resets a qubit it has used.
///
/// On success `*statevector` is a handle to free with `qrace_statevector_free`; on failure it is
/// null. Any other circuit is `QRACE_INVALID_INPUT`, since it leaves a different
/// state from shot to shot, and one of more than 28 qubits is `QRACE_UNSUPPORTED`.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `statevector` must point to memory a pointer
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_get_statevector(
    circuit: *const QraceQuantumCircuit,
    statevector: *mut *mut QraceStatevector,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(statevector, "statevector", || {
            let handle = get(circuit, "circuit")?;
            let statevector = qrace_sdk::get_statevector(&handle.circuit)?;
            Ok(QraceStatevector::new(statevector))
        })
    }
}

/// Makes a state with a letter a qubit, qubit 0 last: `0`, `1`, `+` for `h` of a 0, `-` for `h` of
/// a 1, and `r` and `l` for those with an `s` after the `h`.
///
/// On success `*statevector` is a handle to free with `qrace_statevector_free`; on failure it is
/// null.
///
/// # Safety
///
/// `label` must be text that ends with a zero, and `statevector` must point to memory a pointer can
/// be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_statevector_from_label(
    label: *const c_char,
    statevector: *mut *mut QraceStatevector,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(statevector, "statevector", || {
            let label = get_text(label, "label")?;
            Ok(QraceStatevector::new(Statevector::from_label(label)?))
        })
    }
}

/// Gives the state that the gates of a circuit leave of a state, which stays as it is.
///
/// On success `*evolved` is a handle to free with `qrace_statevector_free`; on failure it is null. The
/// circuit is on as many qubits as the state, and one that measures or resets a qubit is
/// `QRACE_INVALID_INPUT`.
///
/// # Safety
///
/// `statevector` must be a handle of a state, `circuit` a handle of a circuit, and `evolved` must
/// point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_statevector_evolve(
    statevector: *const QraceStatevector,
    circuit: *const QraceQuantumCircuit,
    evolved: *mut *mut QraceStatevector,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(evolved, "evolved", || {
            let state = get(statevector, "statevector")?;
            let handle = get(circuit, "circuit")?;
            let evolved = qrace_sdk::evolve_statevector(&state.statevector, &handle.circuit)?;
            Ok(QraceStatevector::new(evolved))
        })
    }
}

/// Measures every qubit of `shots` copies of a state, and counts what they were.
///
/// `seed` is null, or what the random numbers start from: the same one gives the same counts. On
/// success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null.
///
/// # Safety
///
/// `statevector` must be a handle of a state, `seed` null or point to a `uint64_t`, and `counts` must
/// point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_statevector_sample_counts(
    statevector: *const QraceStatevector,
    shots: u64,
    seed: *const u64,
    counts: *mut *mut QraceCounts,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(counts, "counts", || {
            let state = get(statevector, "statevector")?;
            // `as_ref` gives `None` for null, and `copied` the number itself.
            QraceCounts::new(
                state
                    .statevector
                    .sample_counts(shots, seed.as_ref().copied())?,
            )
        })
    }
}

/// Measures some qubits of a state, which stays as it is, or every one if `qubit_count` is 0.
///
/// `seed` is null, or what the random numbers start from. On success `*measured` is a handle to free
/// with `qrace_measured_state_free`, which says what the qubits were and gives the state after that; on
/// failure it is null.
///
/// # Safety
///
/// `statevector` must be a handle of a state, `qubits` must point to `qubit_count` numbers, `seed`
/// must be null or point to a `uint64_t`, and `measured` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_statevector_measure(
    statevector: *const QraceStatevector,
    qubits: *const usize,
    qubit_count: usize,
    seed: *const u64,
    measured: *mut *mut QraceMeasuredState,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(measured, "measured", || {
            let state = get(statevector, "statevector")?;
            let qubits = get_array(qubits, qubit_count, "qubits")?;
            let (value, after) = state.statevector.measure(qubits, seed.as_ref().copied())?;
            Ok(QraceMeasuredState { value, after })
        })
    }
}

/// Gives what the qubits were, as text to free with `qrace_free_string`: the first that was measured is
/// the last character. On failure `*value` is null.
///
/// # Safety
///
/// `measured` must be a handle of a measured state, and `value` must point to memory a pointer can
/// be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_measured_state_get_value(
    measured: *const QraceMeasuredState,
    value: *mut *mut c_char,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put_text(value, "value", || {
            Ok(get(measured, "measured")?.value.clone())
        })
    }
}

/// Gives the state after the measurement, as one of its own.
///
/// On success `*statevector` is a handle to free with `qrace_statevector_free`, which may outlive the
/// measured state; on failure it is null.
///
/// # Safety
///
/// `measured` must be a handle of a measured state, and `statevector` must point to memory a pointer
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_measured_state_get_statevector(
    measured: *const QraceMeasuredState,
    statevector: *mut *mut QraceStatevector,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(statevector, "statevector", || {
            Ok(QraceStatevector::new(
                get(measured, "measured")?.after.clone(),
            ))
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
pub unsafe extern "C" fn qrace_statevector_num_qubits(
    statevector: *const QraceStatevector,
    num_qubits: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(statevector, "statevector") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(num_qubits, "num_qubits", handle.statevector.num_qubits()) }
    })
}

/// Gives how many bytes the amplitudes of the state take, or 0 if it is null.
///
/// It is for a language whose garbage collector has to be told what a handle holds.
///
/// # Safety
///
/// `statevector` must be null or a handle of a state.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_statevector_get_memory_size(
    statevector: *const QraceStatevector,
) -> usize {
    // SAFETY: as the caller guarantees.
    match unsafe { statevector.as_ref() } {
        Some(handle) => size_of_val(handle.statevector.amplitudes()),
        None => 0,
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
pub unsafe extern "C" fn qrace_statevector_get_amplitudes(
    statevector: *const QraceStatevector,
    amplitudes: *mut *const QraceComplex,
    amplitude_count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(statevector, "statevector") }?;
        let values = handle.statevector.amplitudes();
        // A `Complex64` is laid out as C lays out a struct of a real and an imaginary double,
        // which is what an `QraceComplex` is: the amplitudes are read where they are, not copied.
        let first = values.as_ptr().cast::<QraceComplex>();
        let names = ["amplitudes", "amplitude_count"];
        // SAFETY: as the caller guarantees.
        unsafe { set_array(amplitudes, amplitude_count, names, first, values.len()) }
    })
}

/// Writes to `*amplitude` one amplitude of the state: the one at `index` of the array
/// `qrace_statevector_get_amplitudes` gives.
///
/// An index past the last amplitude is `QRACE_INVALID_INPUT`.
///
/// # Safety
///
/// `statevector` must be a handle of a state, and `amplitude` must point to memory an
/// `QraceComplex` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_statevector_get_amplitude(
    statevector: *const QraceStatevector,
    index: usize,
    amplitude: *mut QraceComplex,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(statevector, "statevector") }?;
        let values = handle.statevector.amplitudes();
        let Some(value) = values.get(index) else {
            let count = values.len();
            let message = format!("there is no amplitude {index}: the state has {count}");
            return Err(get_invalid(message));
        };
        let found = QraceComplex {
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
/// `qrace_statevector_get_amplitudes`. The array is the state's, and valid until the state is
/// freed. The first call works it out, and takes half as much memory again as the state does.
/// On a failure neither is written.
///
/// # Safety
///
/// `statevector` must be a handle of a state, and `probabilities` and `probabilities_count` must
/// point to memory a pointer and a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_statevector_get_probabilities(
    statevector: *const QraceStatevector,
    probabilities: *mut *const f64,
    probabilities_count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(statevector, "statevector") }?;
        let values = handle
            .probabilities
            .get_or_init(|| handle.statevector.probabilities());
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

/// Frees a state. Passing null does nothing.
///
/// # Safety
///
/// `statevector` must be null or a handle of a state that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_statevector_free(statevector: *mut QraceStatevector) {
    // SAFETY: as the caller guarantees.
    unsafe { free(statevector) }
}

/// Frees a measured state. Passing null does nothing.
///
/// # Safety
///
/// `measured` must be null or a handle of a measured state that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_measured_state_free(measured: *mut QraceMeasuredState) {
    // SAFETY: as the caller guarantees.
    unsafe { free(measured) }
}

impl QraceStatevector {
    fn new(statevector: Statevector) -> Self {
        Self {
            statevector,
            probabilities: OnceLock::new(),
        }
    }
}
