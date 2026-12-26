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

//! How noisy the qubits of a simulation are.

use alqontrol::{NoiseModel, Relaxation};

use crate::error::{AlqStatus, run};
use crate::handles::{free, get_mut, put};

/// How noisy the qubits of a simulation are. Each kind of noise is set by a function of its
/// own.
///
/// A chance is from 0 to 1. What is set is checked when a circuit is simulated with it.
pub struct AlqNoiseModel(pub(crate) NoiseModel);

/// Makes a noise model without noise, to set the noise of.
///
/// On success `*noise` is a handle to free with `alq_noise_model_free`; on failure it is null.
///
/// # Safety
///
/// `noise` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_noise_model_new(noise: *mut *mut AlqNoiseModel) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { put(noise, "noise", || Ok(AlqNoiseModel(NoiseModel::default()))) }
}

/// Sets the chance that a gate flips a qubit it is on: an X after it.
///
/// # Safety
///
/// `noise` must be a handle of a noise model that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_noise_model_set_bit_flip(
    noise: *mut AlqNoiseModel,
    chance: f64,
) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { change(noise, |noise| noise.bit_flip = chance) }
}

/// Sets the chance that a gate flips the phase of a qubit it is on: a Z after it.
///
/// # Safety
///
/// `noise` must be a handle of a noise model that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_noise_model_set_phase_flip(
    noise: *mut AlqNoiseModel,
    chance: f64,
) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { change(noise, |noise| noise.phase_flip = chance) }
}

/// Sets the chance that a gate on one qubit is followed by an X, a Y or a Z, each as likely.
///
/// # Safety
///
/// `noise` must be a handle of a noise model that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_noise_model_set_depolarizing(
    noise: *mut AlqNoiseModel,
    chance: f64,
) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { change(noise, |noise| noise.depolarizing = chance) }
}

/// Sets the same chance as `alq_noise_model_set_depolarizing` for a gate on two qubits or more,
/// for each of its qubits.
///
/// # Safety
///
/// `noise` must be a handle of a noise model that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_noise_model_set_depolarizing_two_qubit(
    noise: *mut AlqNoiseModel,
    chance: f64,
) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { change(noise, |noise| noise.depolarizing_two_qubit = chance) }
}

/// Sets the chance that a qubit at 0 is read as 1.
///
/// # Safety
///
/// `noise` must be a handle of a noise model that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_noise_model_set_readout_0_as_1(
    noise: *mut AlqNoiseModel,
    chance: f64,
) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { change(noise, |noise| noise.readout_0_as_1 = chance) }
}

/// Sets the chance that a qubit at 1 is read as 0.
///
/// # Safety
///
/// `noise` must be a handle of a noise model that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_noise_model_set_readout_1_as_0(
    noise: *mut AlqNoiseModel,
    chance: f64,
) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { change(noise, |noise| noise.readout_1_as_0 = chance) }
}

/// Sets how a qubit loses its state as time passes, during a `delay` and during each gate. All
/// three times are in seconds.
///
/// `t1` is how long a qubit at 1 takes to have fallen to 0 with a chance of 63%, `t2` how long
/// the phase between 0 and 1 takes to fade to 37%, at most twice `t1`, and `gate_seconds` how
/// long a gate lasts, 0 for gates that take no time. A qubit keeps its state unless this is set.
///
/// # Safety
///
/// `noise` must be a handle of a noise model that nothing else is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_noise_model_set_relaxation(
    noise: *mut AlqNoiseModel,
    t1: f64,
    t2: f64,
    gate_seconds: f64,
) -> AlqStatus {
    let relaxation = Relaxation {
        t1,
        t2,
        gate_seconds,
    };
    // SAFETY: as the caller guarantees.
    unsafe { change(noise, |noise| noise.relaxation = Some(relaxation)) }
}

/// Frees a noise model. Passing null does nothing.
///
/// # Safety
///
/// `noise` must be null or a handle of a noise model that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_noise_model_free(noise: *mut AlqNoiseModel) {
    // SAFETY: as the caller guarantees.
    unsafe { free(noise) }
}

/// Changes the noise model a handle holds.
///
/// # Safety
///
/// `noise` must be null or a handle of a noise model that nothing else is using.
unsafe fn change(noise: *mut AlqNoiseModel, action: impl FnOnce(&mut NoiseModel)) -> AlqStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let noise = unsafe { get_mut(noise, "noise") }?;
        action(&mut noise.0);
        Ok(())
    })
}
