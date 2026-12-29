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

//! Circuits fitted to a device.

use qrace_sdk::{FittedCircuit, TranspileOptions};

use crate::arrays::{get_array, set_array};
use crate::circuit::QraceQuantumCircuit;
use crate::error::{QraceStatus, run};
use crate::handles::{free, get, get_mut, put};
use crate::target::QraceTarget;

/// How a circuit is fitted to a device. Each option is set by a function of its own.
pub struct QraceTranspileOptions(TranspileOptions);

/// A circuit fitted to a device, and where its qubits are.
pub struct QraceFittedCircuit(FittedCircuit);

/// Makes the options a circuit is fitted with unless told otherwise: optimization level 2, a
/// layout that is chosen, and a reset of the qubits it uses at its start.
///
/// On success `*options` is a handle to free with `qrace_transpile_options_free`; on failure it
/// is null.
///
/// # Safety
///
/// `options` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_transpile_options_new(
    options: *mut *mut QraceTranspileOptions,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(options, "options", || {
            Ok(QraceTranspileOptions(TranspileOptions::default()))
        })
    }
}

/// Sets how much is done to make the circuit short, from 0 to 3. `qrace_transpile` refuses another
/// level.
///
/// # Safety
///
/// `options` must be a handle of transpile options that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_transpile_options_set_optimization_level(
    options: *mut QraceTranspileOptions,
    level: u8,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe { change(options, |options| options.optimization_level = level) }
}

/// Sets the qubit of the device that each qubit of the circuit starts on. The options take a copy.
///
/// # Safety
///
/// `options` must be a handle of transpile options that nothing else is using, and
/// `qubits` must point to `qubit_count` numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_transpile_options_set_initial_layout(
    options: *mut QraceTranspileOptions,
    qubits: *const usize,
    qubit_count: usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_mut(options, "options") }?;
        // SAFETY: as the caller guarantees.
        let layout = unsafe { get_array(qubits, qubit_count, "qubits") }?;
        options.0.initial_layout = Some(layout.to_vec());
        Ok(())
    })
}

/// Sets whether the circuit starts by resetting the qubits it uses. A device starts a shot with
/// them as its last one left them.
///
/// # Safety
///
/// `options` must be a handle of transpile options that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_transpile_options_set_should_reset_qubits(
    options: *mut QraceTranspileOptions,
    should_reset_qubits: bool,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        change(options, |options| {
            options.should_reset_qubits = should_reset_qubits
        })
    }
}

/// Frees transpile options. Passing null does nothing.
///
/// # Safety
///
/// `options` must be null or a handle of transpile options that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_transpile_options_free(options: *mut QraceTranspileOptions) {
    // SAFETY: as the caller guarantees.
    unsafe { free(options) }
}

/// Fits a circuit to a device: gives one that does the same, but for a phase of the whole state,
/// with the gates of the device only, on qubits it couples.
///
/// `options` is null, or how it is fitted. On success `*fitted` is a handle to free with
/// `qrace_fitted_circuit_free`; on failure it is null. A circuit the device has no room for is
/// `QRACE_INVALID_INPUT`.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, `target` one of a target, `options` null or a handle
/// of transpile options, and `fitted` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_transpile(
    circuit: *const QraceQuantumCircuit,
    target: *const QraceTarget,
    options: *const QraceTranspileOptions,
    fitted: *mut *mut QraceFittedCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(fitted, "fitted", || {
            let handle = get(circuit, "circuit")?;
            let target = get(target, "target")?;
            let default = QraceTranspileOptions(TranspileOptions::default());
            let options = options.as_ref().unwrap_or(&default);
            let fitted = qrace_sdk::transpile(&handle.circuit, &target.0, &options.0)?;
            Ok(QraceFittedCircuit(fitted))
        })
    }
}

/// Gives the circuit on the qubits of the device, which it names as hardware qubits: `$3`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it
/// is null. It may outlive the fitted circuit.
///
/// # Safety
///
/// `fitted` must be a handle of a fitted circuit, and `circuit` must point to memory a pointer can
/// be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_fitted_circuit_get_circuit(
    fitted: *const QraceFittedCircuit,
    circuit: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(circuit, "circuit", || {
            let handle = get(fitted, "fitted")?;
            QraceQuantumCircuit::new(handle.0.circuit.clone())
        })
    }
}

/// Writes to `*qubits` the qubit of the device that each qubit of the circuit starts on, and to
/// `*qubit_count` how many there are. The array is the fitted circuit's, and valid until it is
/// freed. On a failure neither is written.
///
/// # Safety
///
/// `fitted` must be a handle of a fitted circuit, and `qubits` and `qubit_count` must point to
/// memory a pointer and a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_fitted_circuit_get_initial_layout(
    fitted: *const QraceFittedCircuit,
    qubits: *mut *const usize,
    qubit_count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let layout = unsafe { &get(fitted, "fitted")?.0.initial_layout };
        let names = ["qubits", "qubit_count"];
        // SAFETY: as the caller guarantees.
        unsafe { set_array(qubits, qubit_count, names, layout.as_ptr(), layout.len()) }
    })
}

/// Writes to `*qubits` the qubit of the device that each qubit of the circuit is on at the end,
/// and to `*qubit_count` how many there are. The array is the fitted circuit's, and valid until it
/// is freed. On a failure neither is written.
///
/// # Safety
///
/// `fitted` must be a handle of a fitted circuit, and `qubits` and `qubit_count` must point to
/// memory a pointer and a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_fitted_circuit_get_final_layout(
    fitted: *const QraceFittedCircuit,
    qubits: *mut *const usize,
    qubit_count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let layout = unsafe { &get(fitted, "fitted")?.0.final_layout };
        let names = ["qubits", "qubit_count"];
        // SAFETY: as the caller guarantees.
        unsafe { set_array(qubits, qubit_count, names, layout.as_ptr(), layout.len()) }
    })
}

/// Frees a fitted circuit. Passing null does nothing.
///
/// # Safety
///
/// `fitted` must be null or a handle of a fitted circuit that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_fitted_circuit_free(fitted: *mut QraceFittedCircuit) {
    // SAFETY: as the caller guarantees.
    unsafe { free(fitted) }
}

/// Changes the options behind a handle.
///
/// # Safety
///
/// `options` must be null or a handle of transpile options that nothing else is using.
unsafe fn change(
    options: *mut QraceTranspileOptions,
    set: impl FnOnce(&mut TranspileOptions),
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_mut(options, "options") }?;
        set(&mut options.0);
        Ok(())
    })
}
