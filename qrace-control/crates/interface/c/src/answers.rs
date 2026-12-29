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

//! What a cluster answers, as values and arrays a caller reads in place.

use std::collections::BTreeMap;
use std::ffi::{CString, c_char};
use std::panic::AssertUnwindSafe;

use qrace_control::qblox::{
    Acquisition, ChannelMap, Identity, Module, ScopePath, SequencerStates, SequencerStatus,
    SequencerStatuses,
};
use qrace_control::{Error, ErrorKind, Result};

use crate::documents::{free, get};
use crate::error::{QraceControlStatus, run};
use crate::results::get_start;
use crate::text::{get_c_string, get_null_error, get_pointer};

/// A cluster's answer to `*IDN?`. Its strings are the cluster handle's, valid until it is closed.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceControlIdentity {
    pub manufacturer: *const c_char,
    pub model: *const c_char,
    /// Null if the cluster did not report it.
    pub serial: *const c_char,
    /// Null if the cluster did not report it.
    pub firmware_version: *const c_char,
    /// The version of the SCPI command set the firmware speaks.
    pub scpi_major: u32,
    pub scpi_minor: u32,
}

/// A module in one of a cluster's slots.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceControlModule {
    pub slot: u32,
    /// As the cluster names it, e.g. `cluster_qcm`; the cluster handle's, valid until it is closed.
    pub model: *const c_char,
    pub is_rf: bool,
}

/// What a cluster said of itself when it was connected to, as C strings.
pub(crate) struct Answers {
    manufacturer: CString,
    model: CString,
    serial: Option<CString>,
    firmware_version: Option<CString>,
    scpi_major: u32,
    scpi_minor: u32,
    modules: Vec<(u32, CString, bool)>,
}

impl Answers {
    /// Copies what the cluster said into C strings.
    pub(crate) fn new(identity: &Identity, modules: &BTreeMap<u32, Module>) -> Result<Self> {
        let manufacturer = get_c_string(&identity.manufacturer)?;
        let model = get_c_string(&identity.model)?;
        let serial = match &identity.serial {
            Some(serial) => Some(get_c_string(serial)?),
            None => None,
        };
        let firmware_version = match &identity.firmware_version {
            Some(version) => Some(get_c_string(version)?),
            None => None,
        };
        Ok(Self {
            manufacturer,
            model,
            serial,
            firmware_version,
            scpi_major: identity.scpi_version.major,
            scpi_minor: identity.scpi_version.minor,
            modules: modules
                .values()
                .map(|module| Ok((module.slot, get_c_string(&module.model)?, module.is_rf)))
                .collect::<Result<_>>()?,
        })
    }

    /// What the cluster said it is, with pointers into `self`.
    pub(crate) fn get_identity(&self) -> QraceControlIdentity {
        QraceControlIdentity {
            manufacturer: self.manufacturer.as_ptr(),
            model: self.model.as_ptr(),
            serial: get_pointer(&self.serial),
            firmware_version: get_pointer(&self.firmware_version),
            scpi_major: self.scpi_major,
            scpi_minor: self.scpi_minor,
        }
    }

    /// How many modules the cluster has.
    pub(crate) fn get_module_count(&self) -> usize {
        self.modules.len()
    }

    /// The module at `index`, in the order of the slots.
    pub(crate) fn get_module(&self, index: usize) -> Result<QraceControlModule> {
        let (slot, model, is_rf) = self
            .modules
            .get(index)
            .ok_or_else(|| get_index_error(index, "cluster has", self.modules.len()))?;
        Ok(QraceControlModule {
            slot: *slot,
            model: model.as_ptr(),
            is_rf: *is_rf,
        })
    }
}

/// The error of an index past the end: `what` reads as in "the index is 3, and the cluster has 2".
pub(crate) fn get_index_error(index: usize, what: &str, count: usize) -> Error {
    let message = format!("the index is {index}, and the {what} {count}");
    Error::new(ErrorKind::InvalidInput, message)
}

/// How bad a sequencer's flags are.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum QraceControlSequencerStatuses {
    QRACE_CONTROL_SEQUENCER_STATUS_OKAY = 0,
    QRACE_CONTROL_SEQUENCER_STATUS_WARNING = 1,
    QRACE_CONTROL_SEQUENCER_STATUS_ERROR = 2,
}

/// Where a sequencer is in a run.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum QraceControlSequencerStates {
    QRACE_CONTROL_SEQUENCER_STATE_IDLE = 0,
    QRACE_CONTROL_SEQUENCER_STATE_ARMED = 1,
    QRACE_CONTROL_SEQUENCER_STATE_RUNNING = 2,
    /// The program has ended; the real-time part is still finishing.
    QRACE_CONTROL_SEQUENCER_STATE_Q1_STOPPED = 3,
    QRACE_CONTROL_SEQUENCER_STATE_STOPPED = 4,
}

/// A sequencer's status. Its pointers are into an `QraceControlSequencerReport`, and valid until that is
/// freed; a list of no flags is null, with a count of 0.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceControlSequencerStatus {
    pub status: QraceControlSequencerStatuses,
    pub state: QraceControlSequencerStates,
    /// Zero on firmware that reports none.
    pub exit_code: i32,
    pub info_flags: *const *const c_char,
    pub info_flag_count: usize,
    pub warn_flags: *const *const c_char,
    pub warn_flag_count: usize,
    pub err_flags: *const *const c_char,
    pub err_flag_count: usize,
    /// Zero-terminated, and empty if there is nothing in it.
    pub log: *const c_char,
}

/// What a sequencer answered, from `qrace_control_qblox_get_sequencer_status`.
pub struct QraceControlSequencerReport {
    status: QraceControlSequencerStatuses,
    state: QraceControlSequencerStates,
    exit_code: i32,
    info_flags: Flags,
    warn_flags: Flags,
    err_flags: Flags,
    log: CString,
}

/// Names of flags, and the pointers to them that C reads.
struct Flags {
    // The pointers are into these, which are not changed after.
    _names: Vec<CString>,
    pointers: Vec<*const c_char>,
}

impl Flags {
    /// Copies the names, and points to each copy.
    fn new(flags: &[String]) -> Result<Self> {
        let names = flags
            .iter()
            .map(|flag| get_c_string(flag))
            .collect::<Result<Vec<_>>>()?;
        let pointers = names.iter().map(|name| name.as_ptr()).collect();
        Ok(Self {
            _names: names,
            pointers,
        })
    }
}

impl QraceControlSequencerReport {
    /// Copies a sequencer's status into the form C reads it in.
    pub(crate) fn new(status: &SequencerStatus) -> Result<Self> {
        Ok(Self {
            status: get_status_code(status.status),
            state: get_state_code(status.state),
            exit_code: status.exit_code,
            info_flags: Flags::new(&status.info_flags)?,
            warn_flags: Flags::new(&status.warn_flags)?,
            err_flags: Flags::new(&status.err_flags)?,
            log: get_c_string(&status.log)?,
        })
    }

    /// The status, with pointers into `self`.
    fn get_status(&self) -> QraceControlSequencerStatus {
        QraceControlSequencerStatus {
            status: self.status,
            state: self.state,
            exit_code: self.exit_code,
            info_flags: get_start(&self.info_flags.pointers),
            info_flag_count: self.info_flags.pointers.len(),
            warn_flags: get_start(&self.warn_flags.pointers),
            warn_flag_count: self.warn_flags.pointers.len(),
            err_flags: get_start(&self.err_flags.pointers),
            err_flag_count: self.err_flags.pointers.len(),
            log: self.log.as_ptr(),
        }
    }
}

/// Writes to `*status` the status a report holds. Its pointers are valid until the report is
/// freed.
///
/// # Safety
///
/// `report` must be a handle of a sequencer's report, and `status` must point to memory an
/// `QraceControlSequencerStatus` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_sequencer_report_get(
    report: *const QraceControlSequencerReport,
    status: *mut QraceControlSequencerStatus,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let report = unsafe { get(report, "report") }?;
        if status.is_null() {
            return Err(get_null_error("status"));
        }
        // SAFETY: `status` is not null, and the caller guarantees it can be written to.
        unsafe { status.write(report.get_status()) };
        Ok(())
    }))
}

/// Frees a sequencer's report. Passing null does nothing.
///
/// # Safety
///
/// `report` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_sequencer_report_free(
    report: *mut QraceControlSequencerReport,
) {
    // SAFETY: as the caller guarantees.
    unsafe { free(report) }
}

/// The raw input of one path: samples between -1 and 1, averaged over `avg_cnt` traces.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceControlScopePath {
    pub data: *const f64,
    pub length: usize,
    pub is_out_of_range: bool,
    pub avg_cnt: u32,
}

/// One named acquisition of a sequencer, in the layout qblox-instruments returns. Its pointers are
/// into an `QraceControlAcquisitions`, and valid until that is freed; an empty array is null, with a length
/// of 0. A bin nothing was acquired into is NaN, with an `avg_cnt` of 0.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceControlAcquisition {
    /// Zero-terminated.
    pub name: *const c_char,
    pub index: u32,
    pub scope_path0: QraceControlScopePath,
    pub scope_path1: QraceControlScopePath,
    /// The integrated input of each path, one value per bin.
    pub integration_path0: *const f64,
    pub integration_path0_length: usize,
    pub integration_path1: *const f64,
    pub integration_path1_length: usize,
    pub threshold: *const f64,
    pub threshold_length: usize,
    pub avg_cnt: *const u32,
    pub avg_cnt_length: usize,
}

/// What a sequencer acquired, by name, from `qrace_control_qblox_get_acquisitions`.
pub struct QraceControlAcquisitions(Vec<(CString, Acquisition)>);

impl QraceControlAcquisitions {
    /// Keeps the acquisitions, each with its name as C reads it.
    pub(crate) fn new(acquisitions: BTreeMap<String, Acquisition>) -> Result<Self> {
        let entries = acquisitions
            .into_iter()
            .map(|(name, acquisition)| Ok((get_c_string(&name)?, acquisition)))
            .collect::<Result<_>>()?;
        Ok(Self(entries))
    }
}

/// Writes to `*count` how many acquisitions there are.
///
/// # Safety
///
/// `acquisitions` must be a handle from `qrace_control_qblox_get_acquisitions`, and `count` must point to
/// memory a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_acquisitions_get_count(
    acquisitions: *const QraceControlAcquisitions,
    count: *mut usize,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let acquisitions = unsafe { get(acquisitions, "acquisitions") }?;
        if count.is_null() {
            return Err(get_null_error("count"));
        }
        // SAFETY: `count` is not null, and the caller guarantees it can be written to.
        unsafe { count.write(acquisitions.0.len()) };
        Ok(())
    }))
}

/// Writes to `*acquisition` the acquisition at `index`, from 0, in the order of the names as
/// strings. Its pointers are valid until the acquisitions are freed.
///
/// # Safety
///
/// `acquisitions` must be a handle from `qrace_control_qblox_get_acquisitions`, and `acquisition` must point
/// to memory an `QraceControlAcquisition` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_acquisitions_get(
    acquisitions: *const QraceControlAcquisitions,
    index: usize,
    acquisition: *mut QraceControlAcquisition,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let acquisitions = unsafe { get(acquisitions, "acquisitions") }?;
        if acquisition.is_null() {
            return Err(get_null_error("acquisition"));
        }
        let (name, entry) = acquisitions
            .0
            .get(index)
            .ok_or_else(|| get_index_error(index, "acquisitions number", acquisitions.0.len()))?;
        // SAFETY: `acquisition` is not null, and the caller guarantees it can be written to.
        unsafe { acquisition.write(get_acquisition(name, entry)) };
        Ok(())
    }))
}

/// Frees acquisitions. Passing null does nothing.
///
/// # Safety
///
/// `acquisitions` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_acquisitions_free(
    acquisitions: *mut QraceControlAcquisitions,
) {
    // SAFETY: as the caller guarantees.
    unsafe { free(acquisitions) }
}

/// The outputs, or the inputs, a sequencer's paths are connected to: those of path 0 (I) and
/// those of path 1 (Q). A list of none may be null, with a length of 0.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceControlChannelMap {
    pub path0: *const u32,
    pub path0_length: usize,
    pub path1: *const u32,
    pub path1_length: usize,
}

/// A channel map a cluster answered with, from `qrace_control_qblox_get_channel_map`.
pub struct QraceControlChannels(pub(crate) ChannelMap);

/// Writes to `*map` the channel map a handle holds. Its pointers are valid until the handle is
/// freed.
///
/// # Safety
///
/// `channels` must be a handle of a channel map, and `map` must point to memory an
/// `QraceControlChannelMap` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_channels_get(
    channels: *const QraceControlChannels,
    map: *mut QraceControlChannelMap,
) -> QraceControlStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let channels = unsafe { get(channels, "channels") }?;
        if map.is_null() {
            return Err(get_null_error("map"));
        }
        let [path0, path1] = &channels.0;
        let written = QraceControlChannelMap {
            path0: get_start(path0),
            path0_length: path0.len(),
            path1: get_start(path1),
            path1_length: path1.len(),
        };
        // SAFETY: `map` is not null, and the caller guarantees it can be written to.
        unsafe { map.write(written) };
        Ok(())
    }))
}

/// Frees a channel map. Passing null does nothing.
///
/// # Safety
///
/// `channels` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_channels_free(channels: *mut QraceControlChannels) {
    // SAFETY: as the caller guarantees.
    unsafe { free(channels) }
}

/// The status of a sequencer as the C ABI numbers it.
fn get_status_code(status: SequencerStatuses) -> QraceControlSequencerStatuses {
    use QraceControlSequencerStatuses::*;
    match status {
        SequencerStatuses::Okay => QRACE_CONTROL_SEQUENCER_STATUS_OKAY,
        SequencerStatuses::Warning => QRACE_CONTROL_SEQUENCER_STATUS_WARNING,
        SequencerStatuses::Error => QRACE_CONTROL_SEQUENCER_STATUS_ERROR,
    }
}

/// The state of a sequencer as the C ABI numbers it.
fn get_state_code(state: SequencerStates) -> QraceControlSequencerStates {
    use QraceControlSequencerStates::*;
    match state {
        SequencerStates::Idle => QRACE_CONTROL_SEQUENCER_STATE_IDLE,
        SequencerStates::Armed => QRACE_CONTROL_SEQUENCER_STATE_ARMED,
        SequencerStates::Running => QRACE_CONTROL_SEQUENCER_STATE_RUNNING,
        SequencerStates::Q1Stopped => QRACE_CONTROL_SEQUENCER_STATE_Q1_STOPPED,
        SequencerStates::Stopped => QRACE_CONTROL_SEQUENCER_STATE_STOPPED,
    }
}

/// One acquisition as C reads it, with pointers into `name` and `entry`.
fn get_acquisition(name: &CString, entry: &Acquisition) -> QraceControlAcquisition {
    let scope = &entry.acquisition.scope;
    let bins = &entry.acquisition.bins;
    QraceControlAcquisition {
        name: name.as_ptr(),
        index: entry.index,
        scope_path0: get_scope_path(&scope.path0),
        scope_path1: get_scope_path(&scope.path1),
        integration_path0: get_start(&bins.integration.path0),
        integration_path0_length: bins.integration.path0.len(),
        integration_path1: get_start(&bins.integration.path1),
        integration_path1_length: bins.integration.path1.len(),
        threshold: get_start(&bins.threshold),
        threshold_length: bins.threshold.len(),
        avg_cnt: get_start(&bins.avg_cnt),
        avg_cnt_length: bins.avg_cnt.len(),
    }
}

/// The trace of one path as C reads it, with a pointer into `path`.
fn get_scope_path(path: &ScopePath) -> QraceControlScopePath {
    QraceControlScopePath {
        data: get_start(&path.data),
        length: path.data.len(),
        is_out_of_range: path.is_out_of_range,
        avg_cnt: path.avg_cnt,
    }
}
