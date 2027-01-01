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

//! Qblox clusters over the C ABI.

use std::ffi::c_char;
use std::panic::AssertUnwindSafe;
use std::time::Duration;

use qrace_control::qblox::{ChannelMap, Cluster, ModuleParameter, RunControl, compile};
use qrace_control::{Error, ErrorKind, Result};

use serde_json::{Map, Value};

use crate::answers::{
    Answers, QraceControlAcquisitions, QraceControlChannelMap, QraceControlChannels,
    QraceControlIdentity, QraceControlModule, QraceControlSequencerReport,
};
use crate::documents::{
    QraceControlClusterInstructions, QraceControlCompiledInstructions, QraceControlHardwareConfig,
    QraceControlTimedSchedule, free, get, put,
};
use crate::error::{QraceControlStatus, run};
use crate::results::QraceControlResults;
use crate::sequence::QraceControlSequence;
use crate::text::{get_array, get_null_error, get_text, set_json};

/// An open connection to a Qblox cluster. Use it from one thread at a time.
pub struct QraceControlQbloxCluster {
    cluster: Cluster,
    answers: Answers,
}

/// What stops the run of a cluster. It may be used from any thread, also while another uses the
/// cluster, and after the cluster is closed.
pub struct QraceControlRunControl {
    control: RunControl,
}

/// A setting of a module that is one number. The index says which output, input or oscillator.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum QraceControlModuleParameter {
    /// Decibels, a whole even number. RF modules only.
    QRACE_CONTROL_OUTPUT_ATTENUATION = 1,
    /// Decibels, a whole even number. RF readout modules only.
    QRACE_CONTROL_INPUT_ATTENUATION = 2,
    /// Decibels, a whole number. Baseband readout modules only.
    QRACE_CONTROL_INPUT_GAIN = 3,
    /// Volts, on a baseband module's output.
    QRACE_CONTROL_DAC_OFFSET = 4,
    /// Millivolts, on one path of an RF module's output: index 0 and 1 are output 0.
    QRACE_CONTROL_OUTPUT_AMPLIFIER_OFFSET = 5,
    /// Volts, on a readout module's input.
    QRACE_CONTROL_INPUT_OFFSET = 6,
    /// Hertz, a whole number. RF modules only. A control module has oscillator 0 for output 0
    /// and 1 for output 1; a readout module has only oscillator 1.
    QRACE_CONTROL_LO_FREQUENCY = 7,
    /// 1 if the local oscillator is on, else 0. RF modules only.
    QRACE_CONTROL_LO_ENABLED = 8,
}

/// Connects to the cluster at `address`: a host, or a `host:port` (the port defaults to 5025).
///
/// `timeout_ms` bounds the connection attempt and every later exchange with the cluster.
/// On success `*cluster` is a handle to close with `qrace_control_qblox_close`; on failure it is null.
///
/// # Safety
///
/// `address` must be a zero-terminated string. `cluster` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_connect(
    address: *const c_char,
    timeout_ms: u32,
    cluster: *mut *mut QraceControlQbloxCluster,
) -> QraceControlStatus {
    // SAFETY: the caller guarantees `cluster` can be written to, and `address` is a
    // zero-terminated string.
    unsafe {
        put(cluster, "cluster", || {
            let address = get_text(address, "address")?;
            open_cluster(address, get_duration(timeout_ms))
        })
    }
}

/// Closes a connection and frees its handle. Passing null does nothing.
///
/// # Safety
///
/// `cluster` must be null or a handle from `qrace_control_qblox_connect` that was not closed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_close(cluster: *mut QraceControlQbloxCluster) {
    // SAFETY: the caller guarantees `cluster` is null or came from `qrace_control_qblox_connect`.
    unsafe { free(cluster) }
}

/// Writes to `*identity` what the cluster said it is when it was connected to. Its strings are
/// valid until the cluster is closed.
///
/// # Safety
///
/// `cluster` must be an open handle. `identity` must point to memory a `QraceControlIdentity` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_get_identity(
    cluster: *const QraceControlQbloxCluster,
    identity: *mut QraceControlIdentity,
) -> QraceControlStatus {
    run(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let cluster = unsafe { get_handle(cluster) }?;
        if identity.is_null() {
            return Err(get_null_error("identity"));
        }
        // SAFETY: `identity` is not null, and the caller guarantees it can be written to.
        unsafe { identity.write(cluster.answers.get_identity()) };
        Ok(())
    })
}

/// Writes to `*count` how many modules were in the cluster when it was connected to.
///
/// # Safety
///
/// `cluster` must be an open handle. `count` must point to memory a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_get_module_count(
    cluster: *const QraceControlQbloxCluster,
    count: *mut usize,
) -> QraceControlStatus {
    run(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let cluster = unsafe { get_handle(cluster) }?;
        if count.is_null() {
            return Err(get_null_error("count"));
        }
        // SAFETY: `count` is not null, and the caller guarantees it can be written to.
        unsafe { count.write(cluster.answers.get_module_count()) };
        Ok(())
    })
}

/// Writes to `*module` the module at `index`, from 0, in the order of the slots. Its strings are
/// valid until the cluster is closed.
///
/// # Safety
///
/// `cluster` must be an open handle. `module` must point to memory a `QraceControlModule` can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_get_module(
    cluster: *const QraceControlQbloxCluster,
    index: usize,
    module: *mut QraceControlModule,
) -> QraceControlStatus {
    run(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let cluster = unsafe { get_handle(cluster) }?;
        if module.is_null() {
            return Err(get_null_error("module"));
        }
        let found = cluster.answers.get_module(index)?;
        // SAFETY: `module` is not null, and the caller guarantees it can be written to.
        unsafe { module.write(found) };
        Ok(())
    })
}

/// Empties the cluster's error queue. Fails with `QRACE_CONTROL_INSTRUMENT_ERROR` if it held anything.
///
/// # Safety
///
/// `cluster` must be an open handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_check_error_queue(
    cluster: *mut QraceControlQbloxCluster,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.check_error_queue()
    }))
}

/// Replaces the sequence of a sequencer.
///
/// # Safety
///
/// `cluster` must be an open handle, and `sequence` a handle from `qrace_control_sequence_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_upload_sequence(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    sequencer: u32,
    sequence: *const QraceControlSequence,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `sequence` is a handle of a sequence.
        let sequence = &unsafe { get(sequence, "sequence") }?.0;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.upload_sequence(slot, sequencer, sequence)
    }))
}

/// Readies a sequencer to start. What it acquired before is kept until `delete_acquisition_data`.
///
/// # Safety
///
/// `cluster` must be an open handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_arm_sequencer(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    sequencer: u32,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.arm_sequencer(slot, sequencer)
    }))
}

/// Starts an armed sequencer.
///
/// # Safety
///
/// `cluster` must be an open handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_start_sequencer(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    sequencer: u32,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.start_sequencer(slot, sequencer)
    }))
}

/// Stops a sequencer.
///
/// # Safety
///
/// `cluster` must be an open handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_stop_sequencer(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    sequencer: u32,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.stop_sequencer(slot, sequencer)
    }))
}

/// Starts every armed sequencer of every module together.
///
/// # Safety
///
/// `cluster` must be an open handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_start_all_sequencers(
    cluster: *mut QraceControlQbloxCluster,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.start_all_sequencers()
    }))
}

/// Stops every sequencer of every module, armed ones included.
///
/// # Safety
///
/// `cluster` must be an open handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_stop_all_sequencers(
    cluster: *mut QraceControlQbloxCluster,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.stop_all_sequencers()
    }))
}

/// Clears what a sequencer acquired, keeping its acquisitions.
///
/// # Safety
///
/// `cluster` must be an open handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_delete_acquisition_data(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    sequencer: u32,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.delete_acquisition_data(slot, sequencer)
    }))
}

/// Moves the trace the module's scope recorded into the acquisition `name` of a sequencer, where
/// `qrace_control_qblox_get_acquisitions` finds it.
///
/// # Safety
///
/// `cluster` must be an open handle. `name` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_store_scope_acquisition(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    sequencer: u32,
    name: *const c_char,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `name` is a zero-terminated string.
        let name = unsafe { get_text(name, "name") }?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.store_scope_acquisition(slot, sequencer, name)
    }))
}

/// Writes to `*report` a handle of a sequencer's status, state and flags, which
/// `qrace_control_sequencer_report_get` reads. Free it with `qrace_control_sequencer_report_free`; on failure it is
/// null.
///
/// # Safety
///
/// `cluster` must be an open handle. `report` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_get_sequencer_status(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    sequencer: u32,
    report: *mut *mut QraceControlSequencerReport,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(report, "report", || {
            let status = get_cluster_mut(cluster)?.get_sequencer_status(slot, sequencer)?;
            QraceControlSequencerReport::new(&status)
        })
    }
}

/// Waits until a sequencer is no longer running, then writes its status to `*report` as
/// `qrace_control_qblox_get_sequencer_status` does. Fails with `QRACE_CONTROL_TIMEOUT` if it is still running after
/// `timeout_ms`, and with `QRACE_CONTROL_STOPPED` if `qrace_control_run_control_stop` stopped the run.
///
/// # Safety
///
/// `cluster` must be an open handle. `report` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_wait_for_sequencer(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    sequencer: u32,
    timeout_ms: u32,
    report: *mut *mut QraceControlSequencerReport,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(report, "report", || {
            let timeout = get_duration(timeout_ms);
            let status = get_cluster_mut(cluster)?.wait_for_sequencer(slot, sequencer, timeout)?;
            QraceControlSequencerReport::new(&status)
        })
    }
}

/// Writes to `*acquisitions` a handle of everything a sequencer acquired, by acquisition name,
/// which `qrace_control_acquisitions_get_count` and `qrace_control_acquisitions_get` read as arrays. Free it with
/// `qrace_control_acquisitions_free`; on failure it is null.
///
/// # Safety
///
/// `cluster` must be an open handle. `acquisitions` must point to memory a pointer can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_get_acquisitions(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    sequencer: u32,
    acquisitions: *mut *mut QraceControlAcquisitions,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(acquisitions, "acquisitions", || {
            let acquisitions = get_cluster_mut(cluster)?.get_acquisitions(slot, sequencer)?;
            QraceControlAcquisitions::new(acquisitions)
        })
    }
}

/// Compiles a timed schedule for the Qblox clusters of a hardware configuration.
///
/// On success `*compiled` is a handle to free with `qrace_control_compiled_instructions_free`; on failure it
/// is null. `qrace_control_compiled_instructions_get_cluster` gives the instructions of each cluster.
///
/// # Safety
///
/// `schedule` and `hardware` must be handles of their types, and `compiled` must point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_compile(
    schedule: *const QraceControlTimedSchedule,
    hardware: *const QraceControlHardwareConfig,
    compiled: *mut *mut QraceControlCompiledInstructions,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(compiled, "compiled", || {
            let (schedule, hardware) = (get(schedule, "schedule")?, get(hardware, "hardware")?);
            let instructions = compile(&schedule.0, &hardware.0)?;
            QraceControlCompiledInstructions::new(instructions)
        })
    }
}

/// Sets the cluster up to run one cluster's instructions: its settings, and each sequencer's
/// program, waveforms, weights and acquisitions.
///
/// # Safety
///
/// `cluster` must be an open handle, and `instructions` a handle of a cluster's instructions.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_prepare(
    cluster: *mut QraceControlQbloxCluster,
    instructions: *const QraceControlClusterInstructions,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `instructions` is a handle of a cluster's instructions.
        let instructions = unsafe { get(instructions, "instructions") }?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.prepare(&instructions.0)
    }))
}

/// Starts the sequencers of prepared instructions together: `qrace_control_qblox_arm`, then
/// `qrace_control_qblox_start_all_sequencers`.
///
/// # Safety
///
/// `cluster` must be an open handle, and `instructions` a handle of a cluster's instructions.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_start(
    cluster: *mut QraceControlQbloxCluster,
    instructions: *const QraceControlClusterInstructions,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `instructions` is a handle of a cluster's instructions.
        let instructions = &unsafe { get(instructions, "instructions") }?.0;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.start(instructions)
    }))
}

/// Arms the sequencers of prepared instructions, to be started by
/// `qrace_control_qblox_start_all_sequencers`. Anything still running on the cluster is stopped first,
/// and what the sequencers acquired before is cleared. Clusters joined by SYNQ play together
/// when each is armed before any is started.
///
/// # Safety
///
/// `cluster` must be an open handle, and `instructions` a handle of a cluster's instructions.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_arm(
    cluster: *mut QraceControlQbloxCluster,
    instructions: *const QraceControlClusterInstructions,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `instructions` is a handle of a cluster's instructions.
        let instructions = &unsafe { get(instructions, "instructions") }?.0;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.arm(instructions)
    }))
}

/// Waits until every sequencer of the instructions has stopped. Fails with `QRACE_CONTROL_TIMEOUT`
/// if one is still running after `timeout_ms`, with `QRACE_CONTROL_INSTRUMENT_ERROR` if one stopped on an
/// error, and with `QRACE_CONTROL_STOPPED` if `qrace_control_run_control_stop` stopped the run.
///
/// # Safety
///
/// `cluster` must be an open handle, and `instructions` a handle of a cluster's instructions.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_wait_done(
    cluster: *mut QraceControlQbloxCluster,
    instructions: *const QraceControlClusterInstructions,
    timeout_ms: u32,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `instructions` is a handle of a cluster's instructions.
        let instructions = &unsafe { get(instructions, "instructions") }?.0;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.wait_done(instructions, get_duration(timeout_ms))
    }))
}

/// Writes to `*control` a handle to what stops the run of the cluster. Free it with
/// `qrace_control_run_control_free`; on failure it is null.
///
/// Ask for it before the run is waited for: the cluster is used by one thread at a time. The
/// control is then used from another thread.
///
/// # Safety
///
/// `cluster` must be an open handle. `control` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_get_run_control(
    cluster: *mut QraceControlQbloxCluster,
    control: *mut *mut QraceControlRunControl,
) -> QraceControlStatus {
    // SAFETY: the caller guarantees `control` can be written to, and `cluster` is an open handle.
    unsafe {
        put(control, "control", || {
            let control = get_cluster_mut(cluster)?.get_run_control();
            Ok(QraceControlRunControl { control })
        })
    }
}

/// Stops the run that was armed last: the call that waits for it stops every sequencer of the
/// cluster and returns `QRACE_CONTROL_STOPPED`, and so does one that waits for it later. The next run is
/// not stopped.
///
/// # Safety
///
/// `control` must be a handle from `qrace_control_qblox_get_run_control` that was not freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_run_control_stop(
    control: *const QraceControlRunControl,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `control` is a handle that is not freed.
        unsafe { get(control, "control") }?.control.stop();
        Ok(())
    }))
}

/// Frees a handle from `qrace_control_qblox_get_run_control`. Passing null does nothing.
///
/// # Safety
///
/// `control` must be null or a handle from `qrace_control_qblox_get_run_control` that was not freed
/// before, and that no other thread is using.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_run_control_free(control: *mut QraceControlRunControl) {
    // SAFETY: the caller guarantees `control` is null or a handle that is not freed or in use.
    unsafe { free(control) }
}

/// Writes to `*results` a handle of what a run of the instructions measured, by acquisition
/// label, which `qrace_control_results_get_count` and `qrace_control_results_get` read as arrays. Call it after
/// `qrace_control_qblox_wait_done`. Free it with `qrace_control_results_free`; on failure it is null.
///
/// # Safety
///
/// `cluster` must be an open handle, and `instructions` a handle of a cluster's instructions.
/// `results` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_get_results(
    cluster: *mut QraceControlQbloxCluster,
    instructions: *const QraceControlClusterInstructions,
    results: *mut *mut QraceControlResults,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(results, "results", || {
            let instructions = &get(instructions, "instructions")?.0;
            let results = get_cluster_mut(cluster)?.get_results(instructions)?;
            QraceControlResults::new(results)
        })
    }
}

/// Takes the 10 MHz reference from the cluster's own clock, or from its reference input.
///
/// # Safety
///
/// `cluster` must be an open handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_set_reference_source(
    cluster: *mut QraceControlQbloxCluster,
    is_internal: bool,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.set_reference_source(is_internal)
    }))
}

/// Sets a setting of a module that is one number. `index` says which output, input or oscillator
/// of the module.
///
/// # Safety
///
/// `cluster` must be an open handle. `parameter` must be one of `QraceControlModuleParameter`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_set_module_parameter(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    parameter: QraceControlModuleParameter,
    index: u32,
    value: f64,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        let parameter = get_parameter(parameter, index);
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.set_module_parameter(slot, parameter, value)
    }))
}

/// Writes a setting of a module to `*value`. The parameters are those of
/// `qrace_control_qblox_set_module_parameter`.
///
/// # Safety
///
/// `cluster` must be an open handle. `parameter` must be one of `QraceControlModuleParameter`. `value`
/// must point to memory a double can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_get_module_parameter(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    parameter: QraceControlModuleParameter,
    index: u32,
    value: *mut f64,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        if value.is_null() {
            return Err(get_null_error("value"));
        }
        let parameter = get_parameter(parameter, index);
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let read = unsafe { get_cluster_mut(cluster) }?.get_module_parameter(slot, parameter)?;
        // SAFETY: `value` is not null, and the caller guarantees it can be written to.
        unsafe { value.write(read) };
        Ok(())
    }))
}

/// The parameter a `QraceControlModuleParameter` names, of the output, input or oscillator at `index`.
fn get_parameter(parameter: QraceControlModuleParameter, index: u32) -> ModuleParameter {
    use QraceControlModuleParameter::*;
    match parameter {
        QRACE_CONTROL_OUTPUT_ATTENUATION => ModuleParameter::OutputAttenuation(index),
        QRACE_CONTROL_INPUT_ATTENUATION => ModuleParameter::InputAttenuation(index),
        QRACE_CONTROL_INPUT_GAIN => ModuleParameter::InputGain(index),
        QRACE_CONTROL_DAC_OFFSET => ModuleParameter::DacOffset(index),
        QRACE_CONTROL_OUTPUT_AMPLIFIER_OFFSET => ModuleParameter::OutputAmplifierOffset(index),
        QRACE_CONTROL_INPUT_OFFSET => ModuleParameter::InputOffset(index),
        QRACE_CONTROL_LO_FREQUENCY => ModuleParameter::LoFrequency(index),
        QRACE_CONTROL_LO_ENABLED => ModuleParameter::LoEnabled(index),
    }
}

/// Writes the whole configuration of a sequencer to `*json`, as the cluster keeps it. Free it
/// with `qrace_control_free_string`.
///
/// # Safety
///
/// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_get_sequencer_config(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    sequencer: u32,
    json: *mut *mut c_char,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let config = unsafe { get_cluster_mut(cluster) }?.get_sequencer_config(slot, sequencer)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &config) }
    }))
}

/// Sets some values of a sequencer's configuration and leaves the rest as it is.
///
/// `changes_json` is an object: each key is a JSON pointer into the configuration, such as
/// `/awg/0/nco/freq_hz`, and its value is what to put there. Fails with `QRACE_CONTROL_INVALID_INPUT` if
/// the configuration has no such value.
///
/// # Safety
///
/// `cluster` must be an open handle. `changes_json` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_update_sequencer_config(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    sequencer: u32,
    changes_json: *const c_char,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `changes_json` is a zero-terminated string.
        let changes = unsafe { get_changes(changes_json) }?;
        let changes = get_pairs(&changes);
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.update_sequencer_config(slot, sequencer, &changes)
    }))
}

/// Writes to `*channels` a handle of the outputs a sequencer's paths are connected to, which
/// `qrace_control_channels_get` reads. Free it with `qrace_control_channels_free`; on failure it is null.
///
/// # Safety
///
/// `cluster` must be an open handle. `channels` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_get_channel_map(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    sequencer: u32,
    channels: *mut *mut QraceControlChannels,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(channels, "channels", || {
            let map = get_cluster_mut(cluster)?.get_channel_map(slot, sequencer)?;
            Ok(QraceControlChannels(map))
        })
    }
}

/// Connects a sequencer's paths to the module's outputs; a map of two empty lists disconnects it.
///
/// # Safety
///
/// `cluster` must be an open handle. `map` must point to a map whose lists have their lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_set_channel_map(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    sequencer: u32,
    map: *const QraceControlChannelMap,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let map = unsafe { read_channel_map(map) }?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.set_channel_map(slot, sequencer, &map)
    }))
}

/// Writes to `*channels` the inputs a sequencer's acquisition paths are connected to, as
/// `qrace_control_qblox_get_channel_map` does for outputs. Readout modules only.
///
/// # Safety
///
/// `cluster` must be an open handle. `channels` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_get_acquisition_channel_map(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    sequencer: u32,
    channels: *mut *mut QraceControlChannels,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(channels, "channels", || {
            let map = get_cluster_mut(cluster)?.get_acquisition_channel_map(slot, sequencer)?;
            Ok(QraceControlChannels(map))
        })
    }
}

/// Connects a sequencer's acquisition paths to the module's inputs. Readout modules only.
///
/// # Safety
///
/// As for `qrace_control_qblox_set_channel_map`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_set_acquisition_channel_map(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    sequencer: u32,
    map: *const QraceControlChannelMap,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let map = unsafe { read_channel_map(map) }?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.set_acquisition_channel_map(slot, sequencer, &map)
    }))
}

/// Writes to `*json` the configuration of a readout module's scope, which records raw input.
/// Free it with `qrace_control_free_string`. Fails with `QRACE_CONTROL_INVALID_INPUT` on a module that does not
/// acquire.
///
/// # Safety
///
/// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_get_scope_config(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    json: *mut *mut c_char,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let config = unsafe { get_cluster_mut(cluster) }?.get_scope_config(slot)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &config) }
    }))
}

/// Sets some values of a scope's configuration, as `qrace_control_qblox_update_sequencer_config` does
/// for a sequencer.
///
/// # Safety
///
/// `cluster` must be an open handle. `changes_json` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_update_scope_config(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    changes_json: *const c_char,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `changes_json` is a zero-terminated string.
        let changes = unsafe { get_changes(changes_json) }?;
        let changes = get_pairs(&changes);
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.update_scope_config(slot, &changes)
    }))
}

/// Writes to `*json` the configuration of a channel of a QTM. Free it with `qrace_control_free_string`.
/// Fails with `QRACE_CONTROL_INVALID_INPUT` on a module that is not a QTM.
///
/// # Safety
///
/// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_get_io_channel_config(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    channel: u32,
    json: *mut *mut c_char,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let config = unsafe { get_cluster_mut(cluster) }?.get_io_channel_config(slot, channel)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &config) }
    }))
}

/// Sets some values of the configuration of a channel of a QTM and leaves the rest as it is.
/// `changes_json` is a JSON object from the name of a value, such as `out_mode`, to what to
/// set it to. Fails with `QRACE_CONTROL_INVALID_INPUT` if the configuration has no such value.
///
/// # Safety
///
/// `cluster` must be an open handle. `changes_json` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_update_io_channel_config(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    channel: u32,
    changes_json: *const c_char,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `changes_json` is a zero-terminated string.
        let changes = unsafe { get_changes(changes_json) }?;
        let changes = get_pairs(&changes);
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.update_io_channel_config(slot, channel, &changes)
    }))
}

/// Writes to `*json` what the scope of a channel of a QTM recorded since it was last read: a
/// JSON list of its level each nanosecond, or of `[kind, time]` for each event, as the
/// channel's `scope_mode` says. Free it with `qrace_control_free_string`.
///
/// # Safety
///
/// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_qblox_get_io_channel_scope_data(
    cluster: *mut QraceControlQbloxCluster,
    slot: u32,
    channel: u32,
    json: *mut *mut c_char,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let data = unsafe { get_cluster_mut(cluster) }?.get_io_channel_scope_data(slot, channel)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &data) }
    }))
}

/// Connects to a cluster and keeps what it says of itself as C strings.
fn open_cluster(address: &str, timeout: Duration) -> Result<QraceControlQbloxCluster> {
    let cluster = Cluster::connect(address, timeout)?;
    let answers = Answers::new(cluster.get_identity(), cluster.get_modules())?;
    Ok(QraceControlQbloxCluster { cluster, answers })
}

/// The object of changes that the caller wrote.
///
/// # Safety
///
/// `changes_json` must be null or a zero-terminated string.
unsafe fn get_changes(changes_json: *const c_char) -> Result<Map<String, Value>> {
    // SAFETY: the caller guarantees a pointer that is not null is a zero-terminated string.
    let json = unsafe { get_text(changes_json, "changes_json") }?;
    serde_json::from_str(json).map_err(|error| {
        Error::new(
            ErrorKind::InvalidInput,
            format!("'changes_json' is not an object of settings and their values: {error}"),
        )
    })
}

/// The changes as the cluster takes them: each name with a copy of its value. The names are
/// borrowed from `changes`.
fn get_pairs(changes: &Map<String, Value>) -> Vec<(&str, Value)> {
    changes
        .iter()
        .map(|(name, value)| (name.as_str(), value.clone()))
        .collect()
}

/// The channel map that the caller wrote, copied.
///
/// # Safety
///
/// `map` must be null or point to a map whose lists have their lengths.
unsafe fn read_channel_map(map: *const QraceControlChannelMap) -> Result<ChannelMap> {
    // SAFETY: as the caller guarantees.
    let map = unsafe { map.as_ref() }.ok_or_else(|| get_null_error("map"))?;
    // SAFETY: as the caller guarantees.
    let path0 = unsafe { get_array(map.path0, map.path0_length, "path0") }?.to_vec();
    // SAFETY: as the caller guarantees.
    let path1 = unsafe { get_array(map.path1, map.path1_length, "path1") }?.to_vec();
    Ok([path0, path1])
}

/// Borrows an open handle.
///
/// # Safety
///
/// `cluster` must be null or an open handle that outlives `'a`.
// The lifetime `'a` is how long the borrow lasts. The compiler cannot see it behind a raw
// pointer, so the caller of this function answers for it.
unsafe fn get_handle<'a>(
    cluster: *const QraceControlQbloxCluster,
) -> Result<&'a QraceControlQbloxCluster> {
    // SAFETY: the caller guarantees a pointer that is not null is an open handle.
    unsafe { cluster.as_ref() }.ok_or_else(|| get_null_error("cluster"))
}

/// Borrows the connection of an open handle, to use it.
///
/// # Safety
///
/// `cluster` must be null or an open handle that outlives `'a` and that nothing else is using.
unsafe fn get_cluster_mut<'a>(cluster: *mut QraceControlQbloxCluster) -> Result<&'a mut Cluster> {
    // SAFETY: the caller guarantees a pointer that is not null is an open handle in sole use.
    let Some(handle) = (unsafe { cluster.as_mut() }) else {
        return Err(get_null_error("cluster"));
    };
    Ok(&mut handle.cluster)
}

/// The timeout that C gives in milliseconds.
fn get_duration(milliseconds: u32) -> Duration {
    Duration::from_millis(u64::from(milliseconds))
}
