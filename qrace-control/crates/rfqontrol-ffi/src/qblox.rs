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

use rfqontrol::qblox::{Cluster, ClusterInstructions, HardwareConfig, Sequence, compile};
use rfqontrol::schedule::TimedSchedule;
use rfqontrol::{Error, ErrorKind, Result};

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

/// Readies a sequencer to start. Its acquisitions are cleared.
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
/// thresholded acquisition; one nothing was acquired for is `null`. Call it after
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
