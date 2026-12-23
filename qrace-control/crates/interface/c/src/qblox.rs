// This code is part of rfqontrol.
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

//! Qblox clusters over the C ABI.

use std::ffi::c_char;
use std::panic::AssertUnwindSafe;
use std::ptr;
use std::time::Duration;

use rfqontrol::qblox::{ChannelMap, Cluster, ModuleParameter, compile};
use rfqontrol::{Error, ErrorKind, Result};

use serde_json::{Map, Value};

use crate::answers::{
    Answers, RfqAcquisitions, RfqChannelMap, RfqChannels, RfqIdentity, RfqModule,
    RfqSequencerReport,
};
use crate::documents::{
    RfqClusterInstructions, RfqCompiledInstructions, RfqHardwareConfig, RfqTimedSchedule, get, put,
};
use crate::error::{RfqStatus, run};
use crate::results::RfqResults;
use crate::sequence::RfqSequence;
use crate::text::{get_array, get_null_error, get_text, set_json};

/// An open connection to a Qblox cluster. Use it from one thread at a time.
pub struct RfqQbloxCluster {
    cluster: Cluster,
    answers: Answers,
}

/// A setting of a module that is one number. The index says which output, input or oscillator.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqModuleParameter {
    /// Decibels, a whole even number. RF modules only.
    RFQ_OUTPUT_ATTENUATION = 1,
    /// Decibels, a whole even number. RF readout modules only.
    RFQ_INPUT_ATTENUATION = 2,
    /// Decibels, a whole number. Baseband readout modules only.
    RFQ_INPUT_GAIN = 3,
    /// Volts, on a baseband module's output.
    RFQ_DAC_OFFSET = 4,
    /// Millivolts, on one path of an RF module's output: index 0 and 1 are output 0.
    RFQ_OUTPUT_AMPLIFIER_OFFSET = 5,
    /// Volts, on a readout module's input.
    RFQ_INPUT_OFFSET = 6,
    /// Hertz, a whole number. RF modules only. A control module has oscillator 0 for output 0
    /// and 1 for output 1; a readout module has only oscillator 1.
    RFQ_LO_FREQUENCY = 7,
    /// 1 if the local oscillator is on, else 0. RF modules only.
    RFQ_LO_ENABLED = 8,
}

/// Connects to the cluster at `address`: a host, or a `host:port` (the port defaults to 5025).
///
/// `timeout_ms` bounds the connection attempt and every later exchange with the cluster.
/// On success `*cluster` is a handle to close with `rfq_qblox_close`; on failure it is null.
///
/// # Safety
///
/// `address` must be a zero-terminated string. `cluster` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_connect(
    address: *const c_char,
    timeout_ms: u32,
    cluster: *mut *mut RfqQbloxCluster,
) -> RfqStatus {
    run(|| {
        if cluster.is_null() {
            return Err(get_null_error("cluster"));
        }
        // SAFETY: `cluster` is not null, and the caller guarantees it can be written to.
        unsafe { *cluster = ptr::null_mut() };
        // SAFETY: the caller guarantees `address` is a zero-terminated string.
        let address = unsafe { get_text(address, "address") }?;
        let connected = Cluster::connect(address, get_duration(timeout_ms))?;
        let answers = Answers::new(connected.get_identity(), connected.get_modules())?;
        let handle = Box::new(RfqQbloxCluster {
            cluster: connected,
            answers,
        });
        // SAFETY: as above.
        unsafe { *cluster = Box::into_raw(handle) };
        Ok(())
    })
}

/// Closes a connection and frees its handle. Passing null does nothing.
///
/// # Safety
///
/// `cluster` must be null or a handle from `rfq_qblox_connect` that was not closed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_close(cluster: *mut RfqQbloxCluster) {
    if cluster.is_null() {
        return;
    }
    // SAFETY: the caller guarantees `cluster` came from `Box::into_raw` in `rfq_qblox_connect`.
    let handle = unsafe { Box::from_raw(cluster) };
    // Dropping a connection only closes a socket, but nothing may unwind into the caller.
    let _ = run(AssertUnwindSafe(move || {
        drop(handle);
        Ok(())
    }));
}

/// Writes to `*identity` what the cluster said it is when it was connected to. Its strings are
/// valid until the cluster is closed.
///
/// # Safety
///
/// `cluster` must be an open handle. `identity` must point to memory an `RfqIdentity` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_identity(
    cluster: *const RfqQbloxCluster,
    identity: *mut RfqIdentity,
) -> RfqStatus {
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
pub unsafe extern "C" fn rfq_qblox_get_module_count(
    cluster: *const RfqQbloxCluster,
    count: *mut usize,
) -> RfqStatus {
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
/// `cluster` must be an open handle. `module` must point to memory an `RfqModule` can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_module(
    cluster: *const RfqQbloxCluster,
    index: usize,
    module: *mut RfqModule,
) -> RfqStatus {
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

/// Empties the cluster's error queue. Fails with `RFQ_INSTRUMENT_ERROR` if it held anything.
///
/// # Safety
///
/// `cluster` must be an open handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_check_error_queue(cluster: *mut RfqQbloxCluster) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.check_error_queue()
    }))
}

/// Replaces the sequence of a sequencer.
///
/// # Safety
///
/// `cluster` must be an open handle, and `sequence` a handle from `rfq_sequence_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_upload_sequence(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    sequence: *const RfqSequence,
) -> RfqStatus {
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
pub unsafe extern "C" fn rfq_qblox_arm_sequencer(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
) -> RfqStatus {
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
pub unsafe extern "C" fn rfq_qblox_start_sequencer(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
) -> RfqStatus {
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
pub unsafe extern "C" fn rfq_qblox_stop_sequencer(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
) -> RfqStatus {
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
pub unsafe extern "C" fn rfq_qblox_start_all_sequencers(
    cluster: *mut RfqQbloxCluster,
) -> RfqStatus {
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
pub unsafe extern "C" fn rfq_qblox_stop_all_sequencers(cluster: *mut RfqQbloxCluster) -> RfqStatus {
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
pub unsafe extern "C" fn rfq_qblox_delete_acquisition_data(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.delete_acquisition_data(slot, sequencer)
    }))
}

/// Moves the trace the module's scope recorded into the acquisition `name` of a sequencer, where
/// `rfq_qblox_get_acquisitions` finds it.
///
/// # Safety
///
/// `cluster` must be an open handle. `name` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_store_scope_acquisition(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    name: *const c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `name` is a zero-terminated string.
        let name = unsafe { get_text(name, "name") }?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.store_scope_acquisition(slot, sequencer, name)
    }))
}

/// Writes to `*report` a handle of a sequencer's status, state and flags, which
/// `rfq_sequencer_report_get` reads. Free it with `rfq_sequencer_report_free`; on failure it is
/// null.
///
/// # Safety
///
/// `cluster` must be an open handle. `report` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_sequencer_status(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    report: *mut *mut RfqSequencerReport,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(report, "report", || {
            let status = get_cluster_mut(cluster)?.get_sequencer_status(slot, sequencer)?;
            RfqSequencerReport::new(&status)
        })
    }
}

/// Waits until a sequencer is no longer running, then writes its status to `*report` as
/// `rfq_qblox_get_sequencer_status` does. Fails with `RFQ_TIMEOUT` if it is still running after
/// `timeout_ms`.
///
/// # Safety
///
/// `cluster` must be an open handle. `report` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_wait_for_sequencer(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    timeout_ms: u32,
    report: *mut *mut RfqSequencerReport,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(report, "report", || {
            let status = get_cluster_mut(cluster)?.wait_for_sequencer(
                slot,
                sequencer,
                get_duration(timeout_ms),
            )?;
            RfqSequencerReport::new(&status)
        })
    }
}

/// Writes to `*acquisitions` a handle of everything a sequencer acquired, by acquisition name,
/// which `rfq_acquisitions_get_count` and `rfq_acquisitions_get` read as arrays. Free it with
/// `rfq_acquisitions_free`; on failure it is null.
///
/// # Safety
///
/// `cluster` must be an open handle. `acquisitions` must point to memory a pointer can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_acquisitions(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    acquisitions: *mut *mut RfqAcquisitions,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(acquisitions, "acquisitions", || {
            RfqAcquisitions::new(get_cluster_mut(cluster)?.get_acquisitions(slot, sequencer)?)
        })
    }
}

/// Compiles a timed schedule for the Qblox clusters of a hardware configuration.
///
/// On success `*compiled` is a handle to free with `rfq_compiled_instructions_free`; on failure it
/// is null. `rfq_compiled_instructions_get_cluster` gives the instructions of each cluster.
///
/// # Safety
///
/// `schedule` and `hardware` must be handles of their types, and `compiled` must point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_compile(
    schedule: *const RfqTimedSchedule,
    hardware: *const RfqHardwareConfig,
    compiled: *mut *mut RfqCompiledInstructions,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(compiled, "compiled", || {
            let (schedule, hardware) = (get(schedule, "schedule")?, get(hardware, "hardware")?);
            RfqCompiledInstructions::new(compile(&schedule.0, &hardware.0)?)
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
pub unsafe extern "C" fn rfq_qblox_prepare(
    cluster: *mut RfqQbloxCluster,
    instructions: *const RfqClusterInstructions,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `instructions` is a handle of a cluster's instructions.
        let instructions = unsafe { get(instructions, "instructions") }?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.prepare(&instructions.0)
    }))
}

/// Starts the sequencers of prepared instructions together: `rfq_qblox_arm`, then
/// `rfq_qblox_start_all_sequencers`.
///
/// # Safety
///
/// `cluster` must be an open handle, and `instructions` a handle of a cluster's instructions.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_start(
    cluster: *mut RfqQbloxCluster,
    instructions: *const RfqClusterInstructions,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `instructions` is a handle of a cluster's instructions.
        let instructions = &unsafe { get(instructions, "instructions") }?.0;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.start(instructions)
    }))
}

/// Arms the sequencers of prepared instructions, to be started by
/// `rfq_qblox_start_all_sequencers`. Anything still running on the cluster is stopped first,
/// and what the sequencers acquired before is cleared. Clusters joined by SYNQ play together
/// when each is armed before any is started.
///
/// # Safety
///
/// `cluster` must be an open handle, and `instructions` a handle of a cluster's instructions.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_arm(
    cluster: *mut RfqQbloxCluster,
    instructions: *const RfqClusterInstructions,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `instructions` is a handle of a cluster's instructions.
        let instructions = &unsafe { get(instructions, "instructions") }?.0;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.arm(instructions)
    }))
}

/// Waits until every sequencer of the instructions has stopped. Fails with `RFQ_TIMEOUT`
/// if one is still running after `timeout_ms`, and with `RFQ_INSTRUMENT_ERROR` if one stopped
/// on an error.
///
/// # Safety
///
/// `cluster` must be an open handle, and `instructions` a handle of a cluster's instructions.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_wait_done(
    cluster: *mut RfqQbloxCluster,
    instructions: *const RfqClusterInstructions,
    timeout_ms: u32,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `instructions` is a handle of a cluster's instructions.
        let instructions = &unsafe { get(instructions, "instructions") }?.0;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.wait_done(instructions, get_duration(timeout_ms))
    }))
}

/// Writes to `*results` a handle of what a run of the instructions measured, by acquisition
/// label, which `rfq_results_get_count` and `rfq_results_get` read as arrays. Call it after
/// `rfq_qblox_wait_done`. Free it with `rfq_results_free`; on failure it is null.
///
/// # Safety
///
/// `cluster` must be an open handle, and `instructions` a handle of a cluster's instructions.
/// `results` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_results(
    cluster: *mut RfqQbloxCluster,
    instructions: *const RfqClusterInstructions,
    results: *mut *mut RfqResults,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(results, "results", || {
            let instructions = &get(instructions, "instructions")?.0;
            RfqResults::new(get_cluster_mut(cluster)?.get_results(instructions)?)
        })
    }
}

/// Takes the 10 MHz reference from the cluster's own clock, or from its reference input.
///
/// # Safety
///
/// `cluster` must be an open handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_set_reference_source(
    cluster: *mut RfqQbloxCluster,
    is_internal: bool,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.set_reference_source(is_internal)
    }))
}

/// Sets a setting of a module that is one number. `parameter` is an `RfqModuleParameter`, and
/// `index` says which output, input or oscillator of the module.
///
/// # Safety
///
/// `cluster` must be an open handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_set_module_parameter(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    parameter: u32,
    index: u32,
    value: f64,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        let parameter = get_parameter(parameter, index)?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.set_module_parameter(slot, parameter, value)
    }))
}

/// Writes a setting of a module to `*value`. The parameters are those of
/// `rfq_qblox_set_module_parameter`.
///
/// # Safety
///
/// `cluster` must be an open handle. `value` must point to memory a double can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_module_parameter(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    parameter: u32,
    index: u32,
    value: *mut f64,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        if value.is_null() {
            return Err(get_null_error("value"));
        }
        let parameter = get_parameter(parameter, index)?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let read = unsafe { get_cluster_mut(cluster) }?.get_module_parameter(slot, parameter)?;
        // SAFETY: `value` is not null, and the caller guarantees it can be written to.
        unsafe { value.write(read) };
        Ok(())
    }))
}

/// The parameter an `RfqModuleParameter` names. It is taken as a number, so that one that names
/// none is refused.
fn get_parameter(parameter: u32, index: u32) -> Result<ModuleParameter> {
    use ModuleParameter as Parameter;
    // In the order of the values of the enum, which start at 1.
    let parameters = [
        Parameter::OutputAttenuation,
        Parameter::InputAttenuation,
        Parameter::InputGain,
        Parameter::DacOffset,
        Parameter::OutputAmplifierOffset,
        Parameter::InputOffset,
        Parameter::LoFrequency,
        Parameter::LoEnabled,
    ];
    (parameter.checked_sub(1))
        .and_then(|position| parameters.get(position as usize))
        .map(|make| make(index))
        .ok_or_else(|| {
            let message = format!("a module has no parameter {parameter}");
            Error::new(ErrorKind::InvalidInput, message)
        })
}

/// Writes the whole configuration of a sequencer to `*json`, as the cluster keeps it. Free it
/// with `rfq_free_string`.
///
/// # Safety
///
/// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_sequencer_config(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    json: *mut *mut c_char,
) -> RfqStatus {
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
/// `/awg/0/nco/freq_hz`, and its value is what to put there. Fails with `RFQ_INVALID_INPUT` if
/// the configuration has no such value.
///
/// # Safety
///
/// `cluster` must be an open handle. `changes_json` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_update_sequencer_config(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    changes_json: *const c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `changes_json` is a zero-terminated string.
        let changes = unsafe { get_changes(changes_json) }?;
        let changes: Vec<(&str, Value)> = changes
            .iter()
            .map(|(pointer, value)| (pointer.as_str(), value.clone()))
            .collect();
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.update_sequencer_config(slot, sequencer, &changes)
    }))
}

/// Writes to `*channels` a handle of the outputs a sequencer's paths are connected to, which
/// `rfq_channels_get` reads. Free it with `rfq_channels_free`; on failure it is null.
///
/// # Safety
///
/// `cluster` must be an open handle. `channels` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_channel_map(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    channels: *mut *mut RfqChannels,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(channels, "channels", || {
            let cluster = get_cluster_mut(cluster)?;
            cluster.get_channel_map(slot, sequencer).map(RfqChannels)
        })
    }
}

/// Connects a sequencer's paths to the module's outputs; a map of two empty lists disconnects it.
///
/// # Safety
///
/// `cluster` must be an open handle. `map` must point to a map whose lists have their lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_set_channel_map(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    map: *const RfqChannelMap,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let map = unsafe { read_channel_map(map) }?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.set_channel_map(slot, sequencer, &map)
    }))
}

/// Writes to `*channels` the inputs a sequencer's acquisition paths are connected to, as
/// `rfq_qblox_get_channel_map` does for outputs. Readout modules only.
///
/// # Safety
///
/// `cluster` must be an open handle. `channels` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_acquisition_channel_map(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    channels: *mut *mut RfqChannels,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(channels, "channels", || {
            let cluster = get_cluster_mut(cluster)?;
            let map = cluster.get_acquisition_channel_map(slot, sequencer)?;
            Ok(RfqChannels(map))
        })
    }
}

/// Connects a sequencer's acquisition paths to the module's inputs. Readout modules only.
///
/// # Safety
///
/// As for `rfq_qblox_set_channel_map`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_set_acquisition_channel_map(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    map: *const RfqChannelMap,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let map = unsafe { read_channel_map(map) }?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.set_acquisition_channel_map(slot, sequencer, &map)
    }))
}

/// Writes to `*json` the configuration of a readout module's scope, which records raw input.
/// Free it with `rfq_free_string`. Fails with `RFQ_INVALID_INPUT` on a module that does not
/// acquire.
///
/// # Safety
///
/// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_scope_config(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let config = unsafe { get_cluster_mut(cluster) }?.get_scope_config(slot)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &config) }
    }))
}

/// Sets some values of a scope's configuration, as `rfq_qblox_update_sequencer_config` does
/// for a sequencer.
///
/// # Safety
///
/// `cluster` must be an open handle. `changes_json` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_update_scope_config(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    changes_json: *const c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `changes_json` is a zero-terminated string.
        let changes = unsafe { get_changes(changes_json) }?;
        let changes: Vec<(&str, Value)> = changes
            .iter()
            .map(|(pointer, value)| (pointer.as_str(), value.clone()))
            .collect();
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.update_scope_config(slot, &changes)
    }))
}

/// Writes to `*json` the configuration of a channel of a QTM. Free it with `rfq_free_string`.
/// Fails with `RFQ_INVALID_INPUT` on a module that is not a QTM.
///
/// # Safety
///
/// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_io_channel_config(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    channel: u32,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let config = unsafe { get_cluster_mut(cluster) }?.get_io_channel_config(slot, channel)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &config) }
    }))
}

/// Sets some values of the configuration of a channel of a QTM and leaves the rest as it is.
/// `changes_json` is a JSON object from the name of a value, such as `out_mode`, to what to
/// set it to. Fails with `RFQ_INVALID_INPUT` if the configuration has no such value.
///
/// # Safety
///
/// `cluster` must be an open handle. `changes_json` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_update_io_channel_config(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    channel: u32,
    changes_json: *const c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `changes_json` is a zero-terminated string.
        let changes = unsafe { get_changes(changes_json) }?;
        let changes: Vec<(&str, Value)> = changes
            .iter()
            .map(|(name, value)| (name.as_str(), value.clone()))
            .collect();
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.update_io_channel_config(slot, channel, &changes)
    }))
}

/// Writes to `*json` what the scope of a channel of a QTM recorded since it was last read: a
/// JSON list of its level each nanosecond, or of `[kind, time]` for each event, as the
/// channel's `scope_mode` says. Free it with `rfq_free_string`.
///
/// # Safety
///
/// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_io_channel_scope_data(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    channel: u32,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let data = unsafe { get_cluster_mut(cluster) }?.get_io_channel_scope_data(slot, channel)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &data) }
    }))
}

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

/// # Safety
///
/// `map` must be null or point to a map whose lists have their lengths.
unsafe fn read_channel_map(map: *const RfqChannelMap) -> Result<ChannelMap> {
    // SAFETY: as the caller guarantees.
    let map = unsafe { map.as_ref() }.ok_or_else(|| get_null_error("map"))?;
    // SAFETY: as the caller guarantees.
    unsafe {
        Ok([
            get_array(map.path0, map.path0_length, "path0")?.to_vec(),
            get_array(map.path1, map.path1_length, "path1")?.to_vec(),
        ])
    }
}

/// # Safety
///
/// `cluster` must be null or an open handle that outlives `'a`.
unsafe fn get_handle<'a>(cluster: *const RfqQbloxCluster) -> Result<&'a RfqQbloxCluster> {
    // SAFETY: the caller guarantees a pointer that is not null is an open handle.
    unsafe { cluster.as_ref() }.ok_or_else(|| get_null_error("cluster"))
}

/// # Safety
///
/// `cluster` must be null or an open handle that outlives `'a` and that nothing else is using.
unsafe fn get_cluster_mut<'a>(cluster: *mut RfqQbloxCluster) -> Result<&'a mut Cluster> {
    // SAFETY: the caller guarantees a pointer that is not null is an open handle in sole use.
    unsafe { cluster.as_mut() }
        .map(|handle| &mut handle.cluster)
        .ok_or_else(|| get_null_error("cluster"))
}

fn get_duration(milliseconds: u32) -> Duration {
    Duration::from_millis(u64::from(milliseconds))
}
