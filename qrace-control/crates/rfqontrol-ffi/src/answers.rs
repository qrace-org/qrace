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

//! What a cluster answers, as values and arrays a caller reads in place.

use std::collections::BTreeMap;
use std::ffi::{CString, c_char};
use std::panic::AssertUnwindSafe;
use std::ptr;

use rfqontrol::qblox::{
    Acquisition, ChannelMap, Identity, Module, ScopePath, SequencerStates, SequencerStatus,
    SequencerStatuses,
};
use rfqontrol::{Error, ErrorKind, Result};

use crate::documents::{free, get};
use crate::error::{RfqStatus, run};
use crate::results::get_start;
use crate::text::{get_c_string, get_null_error};

/// A cluster's answer to `*IDN?`. Its strings are the cluster handle's, valid until it is closed.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RfqIdentity {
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
pub struct RfqModule {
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
    pub(crate) fn new(identity: &Identity, modules: &BTreeMap<u32, Module>) -> Result<Self> {
        Ok(Self {
            manufacturer: get_c_string(&identity.manufacturer)?,
            model: get_c_string(&identity.model)?,
            serial: identity.serial.as_deref().map(get_c_string).transpose()?,
            firmware_version: (identity.firmware_version.as_deref())
                .map(get_c_string)
                .transpose()?,
            scpi_major: identity.scpi_version.major,
            scpi_minor: identity.scpi_version.minor,
            modules: modules
                .values()
                .map(|module| Ok((module.slot, get_c_string(&module.model)?, module.is_rf)))
                .collect::<Result<_>>()?,
        })
    }

    pub(crate) fn get_identity(&self) -> RfqIdentity {
        let get = |text: &Option<CString>| text.as_ref().map_or(ptr::null(), |text| text.as_ptr());
        RfqIdentity {
            manufacturer: self.manufacturer.as_ptr(),
            model: self.model.as_ptr(),
            serial: get(&self.serial),
            firmware_version: get(&self.firmware_version),
            scpi_major: self.scpi_major,
            scpi_minor: self.scpi_minor,
        }
    }

    pub(crate) fn get_module_count(&self) -> usize {
        self.modules.len()
    }

    /// The module at `index`, in the order of the slots.
    pub(crate) fn get_module(&self, index: usize) -> Result<RfqModule> {
        let (slot, model, is_rf) = self
            .modules
            .get(index)
            .ok_or_else(|| get_index_error(index, "cluster has", self.modules.len()))?;
        Ok(RfqModule {
            slot: *slot,
            model: model.as_ptr(),
            is_rf: *is_rf,
        })
    }
}

pub(crate) fn get_index_error(index: usize, what: &str, count: usize) -> Error {
    let message = format!("the index is {index}, and the {what} {count}");
    Error::new(ErrorKind::InvalidInput, message)
}

/// How bad a sequencer's flags are.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqSequencerStatuses {
    RFQ_SEQUENCER_STATUS_OKAY = 0,
    RFQ_SEQUENCER_STATUS_WARNING = 1,
    RFQ_SEQUENCER_STATUS_ERROR = 2,
}

/// Where a sequencer is in a run.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqSequencerStates {
    RFQ_SEQUENCER_STATE_IDLE = 0,
    RFQ_SEQUENCER_STATE_ARMED = 1,
    RFQ_SEQUENCER_STATE_RUNNING = 2,
    /// The program has ended; the real-time part is still finishing.
    RFQ_SEQUENCER_STATE_Q1_STOPPED = 3,
    RFQ_SEQUENCER_STATE_STOPPED = 4,
}

/// A sequencer's status. Its pointers are into an `RfqSequencerReport`, and valid until that is
/// freed; a list of no flags is null, with a count of 0.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RfqSequencerStatus {
    pub status: RfqSequencerStatuses,
    pub state: RfqSequencerStates,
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

/// What a sequencer answered, from `rfq_qblox_get_sequencer_status`.
pub struct RfqSequencerReport {
    status: RfqSequencerStatuses,
    state: RfqSequencerStates,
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

impl RfqSequencerReport {
    pub(crate) fn new(status: &SequencerStatus) -> Result<Self> {
        use RfqSequencerStates::*;
        use RfqSequencerStatuses::*;
        Ok(Self {
            status: match status.status {
                SequencerStatuses::Okay => RFQ_SEQUENCER_STATUS_OKAY,
                SequencerStatuses::Warning => RFQ_SEQUENCER_STATUS_WARNING,
                SequencerStatuses::Error => RFQ_SEQUENCER_STATUS_ERROR,
            },
            state: match status.state {
                SequencerStates::Idle => RFQ_SEQUENCER_STATE_IDLE,
                SequencerStates::Armed => RFQ_SEQUENCER_STATE_ARMED,
                SequencerStates::Running => RFQ_SEQUENCER_STATE_RUNNING,
                SequencerStates::Q1Stopped => RFQ_SEQUENCER_STATE_Q1_STOPPED,
                SequencerStates::Stopped => RFQ_SEQUENCER_STATE_STOPPED,
            },
            exit_code: status.exit_code,
            info_flags: Flags::new(&status.info_flags)?,
            warn_flags: Flags::new(&status.warn_flags)?,
            err_flags: Flags::new(&status.err_flags)?,
            log: get_c_string(&status.log)?,
        })
    }
}

/// Writes to `*status` the status a report holds. Its pointers are valid until the report is
/// freed.
///
/// # Safety
///
/// `report` must be a handle of a sequencer's report, and `status` must point to memory an
/// `RfqSequencerStatus` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_sequencer_report_get(
    report: *const RfqSequencerReport,
    status: *mut RfqSequencerStatus,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let report = unsafe { get(report, "report") }?;
        if status.is_null() {
            return Err(get_null_error("status"));
        }
        let written = RfqSequencerStatus {
            status: report.status,
            state: report.state,
            exit_code: report.exit_code,
            info_flags: get_start(&report.info_flags.pointers),
            info_flag_count: report.info_flags.pointers.len(),
            warn_flags: get_start(&report.warn_flags.pointers),
            warn_flag_count: report.warn_flags.pointers.len(),
            err_flags: get_start(&report.err_flags.pointers),
            err_flag_count: report.err_flags.pointers.len(),
            log: report.log.as_ptr(),
        };
        // SAFETY: `status` is not null, and the caller guarantees it can be written to.
        unsafe { status.write(written) };
        Ok(())
    }))
}

/// Frees a sequencer's report. Passing null does nothing.
///
/// # Safety
///
/// `report` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_sequencer_report_free(report: *mut RfqSequencerReport) {
    // SAFETY: as the caller guarantees.
    unsafe { free(report) }
}

/// The raw input of one path: samples between -1 and 1, averaged over `avg_cnt` traces.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RfqScopePath {
    pub data: *const f64,
    pub length: usize,
    pub is_out_of_range: bool,
    pub avg_cnt: u32,
}

/// One named acquisition of a sequencer, in the layout qblox-instruments returns. Its pointers are
/// into an `RfqAcquisitions`, and valid until that is freed; an empty array is null, with a length
/// of 0. A bin nothing was acquired into is NaN, with an `avg_cnt` of 0.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RfqAcquisition {
    /// Zero-terminated.
    pub name: *const c_char,
    pub index: u32,
    pub scope_path0: RfqScopePath,
    pub scope_path1: RfqScopePath,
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

/// What a sequencer acquired, by name, from `rfq_qblox_get_acquisitions`.
pub struct RfqAcquisitions(Vec<(CString, Acquisition)>);

impl RfqAcquisitions {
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
/// `acquisitions` must be a handle from `rfq_qblox_get_acquisitions`, and `count` must point to
/// memory a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_acquisitions_get_count(
    acquisitions: *const RfqAcquisitions,
    count: *mut usize,
) -> RfqStatus {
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
/// `acquisitions` must be a handle from `rfq_qblox_get_acquisitions`, and `acquisition` must point
/// to memory an `RfqAcquisition` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_acquisitions_get(
    acquisitions: *const RfqAcquisitions,
    index: usize,
    acquisition: *mut RfqAcquisition,
) -> RfqStatus {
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
        let (scope, bins) = (&entry.acquisition.scope, &entry.acquisition.bins);
        let get_path = |path: &ScopePath| RfqScopePath {
            data: get_start(&path.data),
            length: path.data.len(),
            is_out_of_range: path.is_out_of_range,
            avg_cnt: path.avg_cnt,
        };
        let written = RfqAcquisition {
            name: name.as_ptr(),
            index: entry.index,
            scope_path0: get_path(&scope.path0),
            scope_path1: get_path(&scope.path1),
            integration_path0: get_start(&bins.integration.path0),
            integration_path0_length: bins.integration.path0.len(),
            integration_path1: get_start(&bins.integration.path1),
            integration_path1_length: bins.integration.path1.len(),
            threshold: get_start(&bins.threshold),
            threshold_length: bins.threshold.len(),
            avg_cnt: get_start(&bins.avg_cnt),
            avg_cnt_length: bins.avg_cnt.len(),
        };
        // SAFETY: `acquisition` is not null, and the caller guarantees it can be written to.
        unsafe { acquisition.write(written) };
        Ok(())
    }))
}

/// Frees acquisitions. Passing null does nothing.
///
/// # Safety
///
/// `acquisitions` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_acquisitions_free(acquisitions: *mut RfqAcquisitions) {
    // SAFETY: as the caller guarantees.
    unsafe { free(acquisitions) }
}

/// The outputs, or the inputs, a sequencer's paths are connected to: those of path 0 (I) and
/// those of path 1 (Q). A list of none may be null, with a length of 0.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RfqChannelMap {
    pub path0: *const u32,
    pub path0_length: usize,
    pub path1: *const u32,
    pub path1_length: usize,
}

/// A channel map a cluster answered with, from `rfq_qblox_get_channel_map`.
pub struct RfqChannels(pub(crate) ChannelMap);

/// Writes to `*map` the channel map a handle holds. Its pointers are valid until the handle is
/// freed.
///
/// # Safety
///
/// `channels` must be a handle of a channel map, and `map` must point to memory an
/// `RfqChannelMap` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_channels_get(
    channels: *const RfqChannels,
    map: *mut RfqChannelMap,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let channels = unsafe { get(channels, "channels") }?;
        if map.is_null() {
            return Err(get_null_error("map"));
        }
        let [path0, path1] = &channels.0;
        let written = RfqChannelMap {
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
pub unsafe extern "C" fn rfq_channels_free(channels: *mut RfqChannels) {
    // SAFETY: as the caller guarantees.
    unsafe { free(channels) }
}
