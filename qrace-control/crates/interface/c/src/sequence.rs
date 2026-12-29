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

//! What a sequencer runs, built from typed values and checked once.

use std::collections::BTreeMap;
use std::ffi::c_char;

use qrace_control::qblox::{AcquisitionSpec, Sequence, Waveform};
use qrace_control::{Error, ErrorKind, Result};

use crate::documents::{free, put};
use crate::error::QraceControlStatus;
use crate::text::{get_array, get_text};

/// A waveform or a weight of a sequence, by name.
#[repr(C)]
#[derive(Debug)]
pub struct QraceControlWaveform {
    /// Zero-terminated.
    pub name: *const c_char,
    /// The samples, each between -1 and 1; null if `length` is 0.
    pub data: *const f64,
    pub length: usize,
    /// The number the program refers to it by, or null for the cluster to pick one.
    pub index: *const u32,
}

/// Room for what a program acquires, by name.
#[repr(C)]
#[derive(Debug)]
pub struct QraceControlAcquisitionSpec {
    /// Zero-terminated.
    pub name: *const c_char,
    pub num_bins: u32,
    /// The number the program refers to it by, or null for the cluster to pick one.
    pub index: *const u32,
}

/// What one sequencer runs, checked.
pub struct QraceControlSequence(pub(crate) Sequence);

/// Makes a sequence of a Q1ASM program, its waveforms, its weights and its acquisitions, which
/// `qrace_control_qblox_upload_sequence` takes. All of them are copied. An array with a count of 0 may be
/// null.
///
/// On success `*sequence` is a handle to free with `qrace_control_sequence_free`; on failure it is null. A
/// program that is not ASCII or too long, a name a cluster cannot hold or that is given twice, and
/// a sample outside -1 to 1 are `QRACE_CONTROL_INVALID_INPUT`.
///
/// # Safety
///
/// `program` must be a zero-terminated string. `waveforms`, `weights` and `acquisitions` must be
/// arrays of their counts, whose names are zero-terminated strings, whose data are arrays of their
/// lengths and whose indices are null or point to a number. `sequence` must point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_sequence_new(
    program: *const c_char,
    waveforms: *const QraceControlWaveform,
    waveform_count: usize,
    weights: *const QraceControlWaveform,
    weight_count: usize,
    acquisitions: *const QraceControlAcquisitionSpec,
    acquisition_count: usize,
    sequence: *mut *mut QraceControlSequence,
) -> QraceControlStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(sequence, "sequence", || {
            let acquisitions = get_array(acquisitions, acquisition_count, "acquisitions")?;
            let made = Sequence {
                program: get_text(program, "program")?.to_owned(),
                waveforms: get_waveforms(waveforms, waveform_count, "waveform")?,
                weights: get_waveforms(weights, weight_count, "weight")?,
                acquisitions: get_acquisition_specs(acquisitions)?,
            };
            made.check()?;
            Ok(QraceControlSequence(made))
        })
    }
}

/// Frees a sequence. Passing null does nothing.
///
/// # Safety
///
/// `sequence` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_sequence_free(sequence: *mut QraceControlSequence) {
    // SAFETY: as the caller guarantees.
    unsafe { free(sequence) }
}

/// The waveforms or weights by name, copied; `what` is what an error calls them.
///
/// # Safety
///
/// As `qrace_control_sequence_new` requires of `waveforms`.
unsafe fn get_waveforms(
    waveforms: *const QraceControlWaveform,
    count: usize,
    what: &str,
) -> Result<BTreeMap<String, Waveform>> {
    // SAFETY: as the caller guarantees.
    let waveforms = unsafe { get_array(waveforms, count, what) }?;
    let mut named = BTreeMap::new();
    for waveform in waveforms {
        // SAFETY: as the caller guarantees.
        let name = unsafe { get_text(waveform.name, "name") }?;
        // SAFETY: as the caller guarantees.
        let data = unsafe { get_array(waveform.data, waveform.length, "data") }?.to_vec();
        // SAFETY: as the caller guarantees: null, which gives `None`, or a number.
        let index = unsafe { waveform.index.as_ref() }.copied();
        add_named(&mut named, what, name, Waveform { data, index })?;
    }
    Ok(named)
}

/// The room for each acquisition, by name.
///
/// # Safety
///
/// As `qrace_control_sequence_new` requires of `acquisitions`.
unsafe fn get_acquisition_specs(
    acquisitions: &[QraceControlAcquisitionSpec],
) -> Result<BTreeMap<String, AcquisitionSpec>> {
    let mut named = BTreeMap::new();
    for acquisition in acquisitions {
        // SAFETY: as the caller guarantees.
        let name = unsafe { get_text(acquisition.name, "name") }?;
        // SAFETY: as the caller guarantees: null, which gives `None`, or a number.
        let index = unsafe { acquisition.index.as_ref() }.copied();
        let spec = AcquisitionSpec {
            num_bins: acquisition.num_bins,
            index,
        };
        add_named(&mut named, "acquisition", name, spec)?;
    }
    Ok(named)
}

/// Adds an entry under its name, refusing a name that is given twice.
fn add_named<T>(named: &mut BTreeMap<String, T>, what: &str, name: &str, value: T) -> Result<()> {
    if named.insert(name.to_owned(), value).is_some() {
        let message = format!("the {what} '{name}' is given twice");
        return Err(Error::new(ErrorKind::InvalidInput, message));
    }
    Ok(())
}
