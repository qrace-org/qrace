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

//! A circuit simulated: what is asked of a run, and what a run gives.

use alqontrol::{SimulationOptions, SimulationResult};

use crate::circuit::AlqQuantumCircuit;
use crate::counts::AlqCounts;
use crate::error::{AlqStatus, run};
use crate::handles::{free, get, get_mut, put, set};
use crate::noise::AlqNoiseModel;

/// What is asked of a simulation.
///
/// Each option is set by a function of its own, so that an option added later is one more
/// function, and a caller of the ones there are is not changed.
pub struct AlqSimulationOptions(SimulationOptions);

/// What a simulation gives: its counts, and the shots and the seed it ran with.
pub struct AlqSimulationResult(SimulationResult);

/// Makes the options a simulation has unless told otherwise: 1024 shots, a seed of its own for
/// each run, at most 28 qubits, and no noise.
///
/// On success `*options` is a handle to free with `alq_simulation_options_free`; on failure it
/// is null.
///
/// # Safety
///
/// `options` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_simulation_options_new(
    options: *mut *mut AlqSimulationOptions,
) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(options, "options", || {
            Ok(AlqSimulationOptions(SimulationOptions::default()))
        })
    }
}

/// Sets how many times the circuit is run. A simulation with no shots is refused.
///
/// # Safety
///
/// `options` must be a handle of simulation options that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_simulation_options_set_shots(
    options: *mut AlqSimulationOptions,
    shots: u64,
) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { change(options, |options| options.shots = shots) }
}

/// Sets what the random numbers start from: the same seed gives the same counts. Options whose
/// seed is not set give each run a seed of its own, which its result names.
///
/// # Safety
///
/// `options` must be a handle of simulation options that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_simulation_options_set_seed(
    options: *mut AlqSimulationOptions,
    seed: u64,
) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { change(options, |options| options.seed = Some(seed)) }
}

/// Sets the most qubits a circuit may use, unless its gates are Clifford gates alone. A state
/// takes 16 bytes times 2 to the power of its qubits, so each qubit more doubles it: the 28 it
/// is unless set are 4 GiB.
///
/// # Safety
///
/// `options` must be a handle of simulation options that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_simulation_options_set_max_qubits(
    options: *mut AlqSimulationOptions,
    max_qubits: usize,
) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { change(options, |options| options.max_qubits = max_qubits) }
}

/// Sets how noisy the qubits are. The options take a copy, so the noise model may be changed or
/// freed after. Gates are exact unless this is set.
///
/// # Safety
///
/// `options` must be a handle of simulation options that nothing else is using, and `noise` a
/// handle of a noise model.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_simulation_options_set_noise(
    options: *mut AlqSimulationOptions,
    noise: *const AlqNoiseModel,
) -> AlqStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_mut(options, "options") }?;
        // SAFETY: as the caller guarantees.
        let noise = unsafe { get(noise, "noise") }?;
        options.0.noise = noise.0.clone();
        Ok(())
    })
}

/// Runs a circuit shot by shot, with the noise of the options if they have any, and counts what
/// its bits measured.
///
/// `options` is null, or what is asked of the run. On success `*result` is a handle to free
/// with `alq_simulation_result_free`; on failure it is null. A circuit of more qubits than the
/// options allow is `ALQ_UNSUPPORTED`, and noise whose chances are not from 0 to 1, or whose
/// times are not possible, is `ALQ_INVALID_INPUT`.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, `options` null or a handle of simulation options,
/// and `result` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_simulate(
    circuit: *const AlqQuantumCircuit,
    options: *const AlqSimulationOptions,
    result: *mut *mut AlqSimulationResult,
) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(result, "result", || {
            let handle = get(circuit, "circuit")?;
            let options = get_options(options);
            let result = alqontrol::simulate(&handle.circuit, &options)?;
            Ok(AlqSimulationResult(result))
        })
    }
}

/// Gives how many shots measured each value of the bits, as counts of their own.
///
/// On success `*counts` is a handle to free with `alq_counts_free`, which may outlive the
/// result; on failure it is null.
///
/// # Safety
///
/// `result` must be a handle of a simulation result, and `counts` must point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_simulation_result_get_counts(
    result: *const AlqSimulationResult,
    counts: *mut *mut AlqCounts,
) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(counts, "counts", || {
            let result = get(result, "result")?;
            AlqCounts::new(result.0.counts.clone())
        })
    }
}

/// Writes to `*shots` how many times the circuit was run.
///
/// # Safety
///
/// `result` must be a handle of a simulation result, and `shots` must point to memory a
/// `uint64_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_simulation_result_get_shots(
    result: *const AlqSimulationResult,
    shots: *mut u64,
) -> AlqStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let result = unsafe { get(result, "result") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(shots, "shots", result.0.shots) }
    })
}

/// Writes to `*seed` the seed the run used: given again, it gives the same counts again.
///
/// # Safety
///
/// `result` must be a handle of a simulation result, and `seed` must point to memory a
/// `uint64_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_simulation_result_get_seed(
    result: *const AlqSimulationResult,
    seed: *mut u64,
) -> AlqStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let result = unsafe { get(result, "result") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(seed, "seed", result.0.seed) }
    })
}

/// Frees simulation options. Passing null does nothing.
///
/// # Safety
///
/// `options` must be null or a handle of simulation options that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_simulation_options_free(options: *mut AlqSimulationOptions) {
    // SAFETY: as the caller guarantees.
    unsafe { free(options) }
}

/// Frees a simulation result. Passing null does nothing.
///
/// # Safety
///
/// `result` must be null or a handle of a simulation result that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_simulation_result_free(result: *mut AlqSimulationResult) {
    // SAFETY: as the caller guarantees.
    unsafe { free(result) }
}

/// Changes the options a handle holds.
///
/// # Safety
///
/// `options` must be null or a handle of simulation options that nothing else is using.
unsafe fn change(
    options: *mut AlqSimulationOptions,
    action: impl FnOnce(&mut SimulationOptions),
) -> AlqStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_mut(options, "options") }?;
        action(&mut options.0);
        Ok(())
    })
}

/// The options a handle holds, or the ones a simulation has unless told otherwise if it is
/// null.
///
/// # Safety
///
/// `options` must be null or a handle of simulation options.
pub(crate) unsafe fn get_options(options: *const AlqSimulationOptions) -> SimulationOptions {
    // SAFETY: as the caller guarantees.
    match unsafe { options.as_ref() } {
        Some(options) => options.0.clone(),
        None => SimulationOptions::default(),
    }
}
