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

//! How large a circuit is: its depth, its size, and how many of each operation it has.

use qrace_sdk::Counts;

use crate::circuit::QraceQuantumCircuit;
use crate::counts::QraceCounts;
use crate::error::{QraceStatus, run};
use crate::handles::{get, put, set};

/// Writes to `*depth` how many steps the circuit takes if operations on different qubits are
/// done at once: the longest row of operations that each wait for the one before. A barrier is
/// no step.
///
/// The circuit is evaluated for it, so a circuit that cannot be is refused as it is when it is
/// drawn.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `depth` must point to memory a `size_t` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_depth(
    circuit: *const QraceQuantumCircuit,
    depth: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(circuit, "circuit") }?;
        let found = handle.circuit.depth()?;
        // SAFETY: as the caller guarantees.
        unsafe { set(depth, "depth", found) }
    })
}

/// Writes to `*size` how many operations the circuit has: its gates, measurements, resets and
/// delays. The circuit is evaluated for it.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `size` must point to memory a `size_t` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_size(
    circuit: *const QraceQuantumCircuit,
    size: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(circuit, "circuit") }?;
        let found = handle.circuit.size()?;
        // SAFETY: as the caller guarantees.
        unsafe { set(size, "size", found) }
    })
}

/// Gives how many of each operation the circuit has, by name: 1 for the key `cx`, 2 for
/// `measure`. A barrier is counted too. The circuit is evaluated for it.
///
/// On success `*counts` is a handle to read as the counts of a simulation are and to free with
/// `qrace_counts_free`; on failure it is null.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `counts` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_count_ops(
    circuit: *const QraceQuantumCircuit,
    counts: *mut *mut QraceCounts,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(counts, "counts", || {
            let handle = get(circuit, "circuit")?;
            let mut counts = Counts::new();
            for (name, count) in handle.circuit.count_ops()? {
                // A `usize` is of 64 bits at most, so it fits: `as` only says its type.
                counts.insert(name, count as u64);
            }
            QraceCounts::new(counts)
        })
    }
}
