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

//! What a sequencer runs, built from typed values and checked once.

use std::collections::BTreeMap;
use std::ffi::c_char;

use rfqontrol::qblox::{AcquisitionSpec, Sequence, Waveform};
use rfqontrol::{Error, ErrorKind, Result};

use crate::documents::{free, put};
use crate::error::RfqStatus;
use crate::text::{get_array, get_text};

/// A waveform or a weight of a sequence, by name.
#[repr(C)]
#[derive(Debug)]
pub struct RfqWaveform {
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
pub struct RfqAcquisitionSpec {
    /// Zero-terminated.
    pub name: *const c_char,
    pub num_bins: u32,
    /// The number the program refers to it by, or null for the cluster to pick one.
    pub index: *const u32,
}

/// What one sequencer runs, checked.
pub struct RfqSequence(pub(crate) Sequence);

/// Makes a sequence of a Q1ASM program, its waveforms, its weights and its acquisitions, which
/// `rfq_qblox_upload_sequence` takes. All of them are copied. An array with a count of 0 may be
/// null.
///
/// On success `*sequence` is a handle to free with `rfq_sequence_free`; on failure it is null. A
/// program that is not ASCII or too long, a name a cluster cannot hold or that is given twice, and
/// a sample outside -1 to 1 are `RFQ_INVALID_INPUT`.
///
/// # Safety
///
/// `program` must be a zero-terminated string. `waveforms`, `weights` and `acquisitions` must be
/// arrays of their counts, whose names are zero-terminated strings, whose data are arrays of their
/// lengths and whose indices are null or point to a number. `sequence` must point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_sequence_new(
    program: *const c_char,
    waveforms: *const RfqWaveform,
    waveform_count: usize,
    weights: *const RfqWaveform,
    weight_count: usize,
    acquisitions: *const RfqAcquisitionSpec,
    acquisition_count: usize,
    sequence: *mut *mut RfqSequence,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(sequence, "sequence", || {
            let acquisitions = get_array(acquisitions, acquisition_count, "acquisitions")?;
            let made = Sequence {
                program: get_text(program, "program")?.to_owned(),
                waveforms: get_waveforms(waveforms, waveform_count, "waveform")?,
                weights: get_waveforms(weights, weight_count, "weight")?,
                acquisitions: get_named(acquisitions.iter(), "acquisition", |spec| {
                    let name = get_text(spec.name, "name")?;
                    let spec = AcquisitionSpec {
                        num_bins: spec.num_bins,
                        index: spec.index.as_ref().copied(),
                    };
                    Ok((name, spec))
                })?,
            };
            made.check()?;
            Ok(RfqSequence(made))
        })
    }
}

/// Frees a sequence. Passing null does nothing.
///
/// # Safety
///
/// `sequence` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_sequence_free(sequence: *mut RfqSequence) {
    // SAFETY: as the caller guarantees.
    unsafe { free(sequence) }
}

/// # Safety
///
/// As `rfq_sequence_new` requires of `waveforms`.
unsafe fn get_waveforms(
    waveforms: *const RfqWaveform,
    count: usize,
    what: &str,
) -> Result<BTreeMap<String, Waveform>> {
    // SAFETY: as the caller guarantees.
    let waveforms = unsafe { get_array(waveforms, count, what) }?;
    get_named(waveforms.iter(), what, |waveform| {
        // SAFETY: as the caller guarantees.
        unsafe {
            let name = get_text(waveform.name, "name")?;
            let data = get_array(waveform.data, waveform.length, "data")?.to_vec();
            let index = waveform.index.as_ref().copied();
            Ok((name, Waveform { data, index }))
        }
    })
}

/// The entries by name, refusing a name that is given twice.
fn get_named<'a, E, T>(
    entries: impl Iterator<Item = E>,
    what: &str,
    read: impl Fn(E) -> Result<(&'a str, T)>,
) -> Result<BTreeMap<String, T>> {
    let mut named = BTreeMap::new();
    for entry in entries {
        let (name, value) = read(entry)?;
        if named.insert(name.to_owned(), value).is_some() {
            let message = format!("the {what} '{name}' is given twice");
            return Err(Error::new(ErrorKind::InvalidInput, message));
        }
    }
    Ok(named)
}
