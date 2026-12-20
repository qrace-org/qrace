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

use std::collections::BTreeMap;
use std::ffi::c_char;
use std::panic::AssertUnwindSafe;
use std::ptr;
use std::time::Duration;

use rfqontrol::qblox::{
    AcquisitionResult, ChannelMap, Cluster, ClusterInstructions, HardwareConfig, ModuleParameter,
    Sequence, compile, join_bits,
};
use rfqontrol::schedule::TimedSchedule;
use rfqontrol::{Error, ErrorKind, Result};

use serde_json::{Map, Value};

use crate::error::{RfqStatus, run};
use crate::text::{get_null_error, get_text, set_json};

/// An open connection to a Qblox cluster. Use it from one thread at a time.
pub struct RfqQbloxCluster {
    cluster: Cluster,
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
        let handle = Box::new(RfqQbloxCluster { cluster: connected });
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

/// Writes the cluster's identity to `*json`: `manufacturer`, `model`, `serial`,
/// `firmware_version` and `scpi_version` (`major`, `minor`). Free it with `rfq_free_string`.
///
/// # Safety
///
/// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_identity(
    cluster: *const RfqQbloxCluster,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle, and `json` can be written to.
        unsafe { set_json(json, "json", get_cluster(cluster)?.get_identity()) }
    })
}

/// Writes the cluster's modules to `*json`: an object from slot to `slot`, `model` and `is_rf`.
/// Free it with `rfq_free_string`.
///
/// # Safety
///
/// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_modules(
    cluster: *const RfqQbloxCluster,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle, and `json` can be written to.
        unsafe { set_json(json, "json", get_cluster(cluster)?.get_modules()) }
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

/// Replaces the sequence of a sequencer. `sequence_json` has the layout of a qblox-instruments
/// sequence file: `program`, `waveforms`, `weights` and `acquisitions`.
///
/// # Safety
///
/// `cluster` must be an open handle. `sequence_json` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_upload_sequence(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    sequence_json: *const c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `sequence_json` is a zero-terminated string.
        let json = unsafe { get_text(sequence_json, "sequence_json") }?;
        let sequence: Sequence = serde_json::from_str(json).map_err(|error| {
            Error::new(
                ErrorKind::InvalidInput,
                format!("'sequence_json' is not a sequence: {error}"),
            )
        })?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.upload_sequence(slot, sequencer, &sequence)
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

/// Writes a sequencer's status to `*json`: `status` (`OKAY`, `WARNING`, `ERROR`), `state`
/// (`IDLE`, `ARMED`, `RUNNING`, `Q1_STOPPED`, `STOPPED`), `exit_code`, `info_flags`,
/// `warn_flags`, `err_flags` and `log`. Free it with `rfq_free_string`.
///
/// # Safety
///
/// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_sequencer_status(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let status = unsafe { get_cluster_mut(cluster) }?.get_sequencer_status(slot, sequencer)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &status) }
    }))
}

/// Waits until a sequencer is no longer running, then writes its status to `*json` as
/// `rfq_qblox_get_sequencer_status` does. Fails with `RFQ_TIMEOUT` if it is still running after
/// `timeout_ms`.
///
/// # Safety
///
/// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_wait_for_sequencer(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    timeout_ms: u32,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let status = unsafe { get_cluster_mut(cluster) }?.wait_for_sequencer(
            slot,
            sequencer,
            get_duration(timeout_ms),
        )?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &status) }
    }))
}

/// Writes everything a sequencer acquired to `*json`, by acquisition name, in the layout
/// qblox-instruments returns. A bin nothing was acquired into is `null`. Free it with
/// `rfq_free_string`.
///
/// # Safety
///
/// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_acquisitions(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let acquisitions =
            unsafe { get_cluster_mut(cluster) }?.get_acquisitions(slot, sequencer)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &acquisitions) }
    }))
}

/// Compiles a timed schedule for the Qblox clusters of a hardware configuration.
///
/// `schedule_json` is a timed schedule: `name`, `repetitions`, `clocks` and `operations`.
/// `hardware_config` is the text of a qblox-scheduler hardware configuration file, JSON or YAML.
/// `*json` becomes an object from cluster name to that cluster's instructions, each of which
/// `rfq_qblox_prepare` takes. Free it with `rfq_free_string`.
///
/// # Safety
///
/// `schedule_json` and `hardware_config` must be zero-terminated strings. `json` must point to
/// memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_compile(
    schedule_json: *const c_char,
    hardware_config: *const c_char,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(|| {
        // SAFETY: the caller guarantees both are zero-terminated strings.
        let (schedule, config) = unsafe {
            (
                get_text(schedule_json, "schedule_json")?,
                get_text(hardware_config, "hardware_config")?,
            )
        };
        let schedule = TimedSchedule::from_json(schedule)?;
        let config = HardwareConfig::from_json_or_yaml(config)?;
        let compiled = compile(&schedule, &config)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &compiled) }
    })
}

/// Sets the cluster up to run instructions: its settings, and each sequencer's program,
/// waveforms, weights and acquisitions. `instructions_json` is one cluster's instructions from
/// `rfq_qblox_compile`.
///
/// # Safety
///
/// `cluster` must be an open handle. `instructions_json` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_prepare(
    cluster: *mut RfqQbloxCluster,
    instructions_json: *const c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `instructions_json` is a zero-terminated string.
        let instructions = unsafe { get_instructions(instructions_json) }?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.prepare(&instructions)
    }))
}

/// Starts the sequencers of prepared instructions together. Anything still running on the
/// cluster is stopped first, and what the sequencers acquired before is cleared.
///
/// # Safety
///
/// `cluster` must be an open handle. `instructions_json` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_start(
    cluster: *mut RfqQbloxCluster,
    instructions_json: *const c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `instructions_json` is a zero-terminated string.
        let instructions = unsafe { get_instructions(instructions_json) }?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.start(&instructions)
    }))
}

/// Waits until every sequencer of the instructions has stopped. Fails with `RFQ_TIMEOUT`
/// if one is still running after `timeout_ms`, and with `RFQ_INSTRUMENT_ERROR` if one stopped
/// on an error.
///
/// # Safety
///
/// `cluster` must be an open handle. `instructions_json` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_wait_done(
    cluster: *mut RfqQbloxCluster,
    instructions_json: *const c_char,
    timeout_ms: u32,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `instructions_json` is a zero-terminated string.
        let instructions = unsafe { get_instructions(instructions_json) }?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.wait_done(&instructions, get_duration(timeout_ms))
    }))
}

/// Writes what a run of the instructions measured to `*json`: an object from acquisition label
/// to `protocol`, `bin_mode`, `repetitions` and `values`. A value is `[I, Q]`, or a number for a
/// thresholded acquisition and a count of triggers; one nothing was acquired for is `null`. The
/// values of a distribution of counts are an object of `counts` and `occurrences`. Call it after
/// `rfq_qblox_wait_done`. Free `*json` with `rfq_free_string`.
///
/// # Safety
///
/// `cluster` must be an open handle. `instructions_json` must be a zero-terminated string.
/// `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_results(
    cluster: *mut RfqQbloxCluster,
    instructions_json: *const c_char,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `instructions_json` is a zero-terminated string.
        let instructions = unsafe { get_instructions(instructions_json) }?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let results = unsafe { get_cluster_mut(cluster) }?.get_results(&instructions)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &results) }
    }))
}

/// Joins the bits of a register into one number for each repetition: bit `k` of the number is
/// what `register[k]` was measured as.
///
/// `results_json` is what `rfq_qblox_get_results` returned. `register` is the name of a
/// register of bits, or of one bit. `*json` becomes an array of whole numbers, one for each
/// repetition. Free it with `rfq_free_string`.
///
/// # Safety
///
/// `results_json` and `register` must be zero-terminated strings. `json` must point to memory
/// a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_join_bits(
    results_json: *const c_char,
    register: *const c_char,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(|| {
        // SAFETY: the caller guarantees both are zero-terminated strings.
        let (results, register) = unsafe {
            (
                get_text(results_json, "results_json")?,
                get_text(register, "register")?,
            )
        };
        let results: BTreeMap<String, AcquisitionResult> =
            serde_json::from_str(results).map_err(|error| {
                Error::new(
                    ErrorKind::InvalidInput,
                    format!("'results_json' is not what 'rfq_qblox_get_results' returns: {error}"),
                )
            })?;
        let numbers = join_bits(&results, register)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &numbers) }
    })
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

/// Sets a setting of a module that is one number.
///
/// `parameter` is `output_attenuation` or `input_attenuation` (decibels), `input_gain`
/// (decibels), `dac_offset` or `input_offset` (volts), `output_amplifier_offset` (millivolts),
/// `lo_frequency` (hertz) or `lo_enabled` (1 or 0). `index` says which output, input or
/// oscillator of the module.
///
/// # Safety
///
/// `cluster` must be an open handle. `parameter` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_set_module_parameter(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    parameter: *const c_char,
    index: u32,
    value: f64,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `parameter` is a zero-terminated string.
        let name = unsafe { get_text(parameter, "parameter") }?;
        let parameter = ModuleParameter::from_name(name, index)?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.set_module_parameter(slot, parameter, value)
    }))
}

/// Writes a setting of a module to `*value`. The parameters are those of
/// `rfq_qblox_set_module_parameter`.
///
/// # Safety
///
/// `cluster` must be an open handle. `parameter` must be a zero-terminated string. `value` must
/// point to memory a double can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_module_parameter(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    parameter: *const c_char,
    index: u32,
    value: *mut f64,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        if value.is_null() {
            return Err(get_null_error("value"));
        }
        // SAFETY: the caller guarantees `parameter` is a zero-terminated string.
        let name = unsafe { get_text(parameter, "parameter") }?;
        let parameter = ModuleParameter::from_name(name, index)?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let read = unsafe { get_cluster_mut(cluster) }?.get_module_parameter(slot, parameter)?;
        // SAFETY: `value` is not null, and the caller guarantees it can be written to.
        unsafe { value.write(read) };
        Ok(())
    }))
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

/// Writes to `*json` the outputs a sequencer's paths are connected to: two lists, those of
/// path 0 (I) and those of path 1 (Q), such as `[[0], [1]]`. Free it with `rfq_free_string`.
///
/// # Safety
///
/// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_channel_map(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let map = unsafe { get_cluster_mut(cluster) }?.get_channel_map(slot, sequencer)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &map) }
    }))
}

/// Connects a sequencer's paths to the module's outputs; `[[], []]` disconnects it.
/// `map_json` is as `rfq_qblox_get_channel_map` writes it.
///
/// # Safety
///
/// `cluster` must be an open handle. `map_json` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_set_channel_map(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    map_json: *const c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `map_json` is a zero-terminated string.
        let map = unsafe { get_channel_map(map_json) }?;
        // SAFETY: the caller guarantees `cluster` is an open handle.
        unsafe { get_cluster_mut(cluster) }?.set_channel_map(slot, sequencer, &map)
    }))
}

/// Writes to `*json` the inputs a sequencer's acquisition paths are connected to, as
/// `rfq_qblox_get_channel_map` does for outputs. Readout modules only.
///
/// # Safety
///
/// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_get_acquisition_channel_map(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `cluster` is an open handle.
        let cluster = unsafe { get_cluster_mut(cluster) }?;
        let map = cluster.get_acquisition_channel_map(slot, sequencer)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &map) }
    }))
}

/// Connects a sequencer's acquisition paths to the module's inputs. Readout modules only.
///
/// # Safety
///
/// `cluster` must be an open handle. `map_json` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qblox_set_acquisition_channel_map(
    cluster: *mut RfqQbloxCluster,
    slot: u32,
    sequencer: u32,
    map_json: *const c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `map_json` is a zero-terminated string.
        let map = unsafe { get_channel_map(map_json) }?;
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
/// `map_json` must be null or a zero-terminated string.
unsafe fn get_channel_map(map_json: *const c_char) -> Result<ChannelMap> {
    // SAFETY: the caller guarantees a pointer that is not null is a zero-terminated string.
    let json = unsafe { get_text(map_json, "map_json") }?;
    serde_json::from_str(json).map_err(|error| {
        Error::new(
            ErrorKind::InvalidInput,
            format!("'map_json' is not two lists of channels, such as [[0], [1]]: {error}"),
        )
    })
}

/// # Safety
///
/// `instructions_json` must be null or a zero-terminated string.
unsafe fn get_instructions(instructions_json: *const c_char) -> Result<ClusterInstructions> {
    // SAFETY: the caller guarantees a pointer that is not null is a zero-terminated string.
    let json = unsafe { get_text(instructions_json, "instructions_json") }?;
    serde_json::from_str(json).map_err(|error| {
        Error::new(
            ErrorKind::InvalidInput,
            format!("'instructions_json' is not a cluster's instructions: {error}"),
        )
    })
}

/// # Safety
///
/// `cluster` must be null or an open handle that outlives `'a`.
unsafe fn get_cluster<'a>(cluster: *const RfqQbloxCluster) -> Result<&'a Cluster> {
    // SAFETY: the caller guarantees a pointer that is not null is an open handle.
    unsafe { cluster.as_ref() }
        .map(|handle| &handle.cluster)
        .ok_or_else(|| get_null_error("cluster"))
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
