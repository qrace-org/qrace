// This code is part of rfqontrol-tuner.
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

//! What a node found and measured, as handles a caller reads in place: no text to write and to parse.
//!
//! A run holds each element's fits, or why it is not calibrated, and its dataset. A dataset holds its axes
//! and variables as arrays; only their attributes, which a node fills as it likes, are JSON.

use std::ffi::{CString, c_char};
use std::path::Path;

use rfqontrol_tuner::fit::dataset::{self, Attributes, Axis, Dataset, Values, Variable};
use rfqontrol_tuner::{Error, Fit, Fits, NodeRun, nodes};

use crate::{
    RfqTunerStatus, free, get, get_c_string, get_c_strings, get_start, get_status, get_text, put,
    run, write,
};

/// What a node found of each element, and what it measured, from `rfq_tuner_run_node` or a tune's progress.
pub struct RfqTunerRun {
    node: CString,
    outcomes: Vec<Outcome>,
    dataset: RfqTunerDataset,
}

/// One element's fits, or why it is not calibrated.
struct Outcome {
    element: CString,
    status: RfqTunerStatus,
    message: Option<CString>,
    fits: Option<RfqTunerFits>,
}

/// The values an analysis found of one element, by name.
pub struct RfqTunerFits {
    fits: Vec<(CString, Fit)>,
}

/// A value an analysis found, with its standard error if the fit gives one. `name` is valid until what holds
/// it is freed.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RfqTunerFit {
    pub name: *const c_char,
    pub value: f64,
    /// The standard error, if `has_error`.
    pub error: f64,
    pub has_error: bool,
}

/// One element of a run: `RFQ_TUNER_OK` with its `fits`, or the status and the `message` of why it is not
/// calibrated, with `fits` null. Its pointers are valid until the run is freed.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RfqTunerOutcome {
    pub element: *const c_char,
    pub status: RfqTunerStatus,
    pub message: *const c_char,
    pub fits: *const RfqTunerFits,
}

/// What a node measured: its axes and variables by name, and what it was run with.
pub struct RfqTunerDataset {
    dataset: Dataset,
    attributes: CString,
    axes: Vec<AxisEntry>,
    variables: Vec<VariableEntry>,
}

/// An axis of a dataset, with what C is given pointers into.
struct AxisEntry {
    name: CString,
    values: Vec<f64>,
    attributes: CString,
}

/// A variable of a dataset, with what C is given pointers into.
struct VariableEntry {
    name: CString,
    /// The names of its axes, which `axis_names` points to.
    _axes: Vec<CString>,
    axis_names: Vec<*const c_char>,
    real: Vec<f64>,
    imaginary: Vec<f64>,
    attributes: CString,
}

/// What a sweep steps through. Its pointers are valid until what holds the dataset is freed.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RfqTunerAxis {
    pub name: *const c_char,
    pub values: *const f64,
    pub length: usize,
    /// Its attributes, a JSON object.
    pub attributes: *const c_char,
}

/// What was measured over the axes it names, in C order, the last axis varying fastest: `length` is the
/// product of their lengths. `imaginary` is null for a real variable. Its pointers are valid until what
/// holds the dataset is freed.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RfqTunerVariable {
    pub name: *const c_char,
    pub axes: *const *const c_char,
    pub axis_count: usize,
    pub real: *const f64,
    pub imaginary: *const f64,
    pub length: usize,
    /// Its attributes, a JSON object.
    pub attributes: *const c_char,
}

/// Writes to `*node` the name of the node that ran. It is valid until the run is freed.
///
/// # Safety
///
/// `run` is a live run, and `node` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_run_get_node(
    run: *const RfqTunerRun,
    node: *mut *const c_char,
) -> RfqTunerStatus {
    crate::run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { write(node, "node", get(run, "run")?.node.as_ptr()) }
    })
}

/// Writes to `*count` how many elements the node ran for.
///
/// # Safety
///
/// `run` is a live run, and `count` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_run_get_count(
    run: *const RfqTunerRun,
    count: *mut usize,
) -> RfqTunerStatus {
    crate::run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { write(count, "count", get(run, "run")?.outcomes.len()) }
    })
}

/// Writes to `*outcome` the element at `index`, from 0, in the order of their names, and what the node found
/// of it.
///
/// # Safety
///
/// `run` is a live run, and `outcome` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_run_get(
    run: *const RfqTunerRun,
    index: usize,
    outcome: *mut RfqTunerOutcome,
) -> RfqTunerStatus {
    crate::run(|| {
        // SAFETY: as the caller guarantees.
        let run = unsafe { get(run, "run") }?;
        let entry = get_entry(&run.outcomes, index, "the run")?;
        // SAFETY: as the caller guarantees.
        unsafe { write(outcome, "outcome", entry.get_c_outcome()) }
    })
}

/// Writes to `*dataset` what the node measured. It is the run's, valid until the run is freed: do not free it.
///
/// # Safety
///
/// `run` is a live run, and `dataset` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_run_get_dataset(
    run: *const RfqTunerRun,
    dataset: *mut *const RfqTunerDataset,
) -> RfqTunerStatus {
    crate::run(|| {
        // SAFETY: as the caller guarantees.
        let run = unsafe { get(run, "run") }?;
        // SAFETY: as the caller guarantees.
        unsafe { write(dataset, "dataset", &run.dataset as *const RfqTunerDataset) }
    })
}

/// Frees a run from `rfq_tuner_run_node`. Null is ignored. A run a tune's progress tells of is the library's.
///
/// # Safety
///
/// `run` is null or a run `rfq_tuner_run_node` gave that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_run_free(run: *mut RfqTunerRun) {
    // SAFETY: as the caller guarantees.
    unsafe { free(run) }
}

/// Writes to `*count` how many values the fits hold.
///
/// # Safety
///
/// `fits` is a live handle of fits, and `count` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_fits_get_count(
    fits: *const RfqTunerFits,
    count: *mut usize,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { write(count, "count", get(fits, "fits")?.fits.len()) }
    })
}

/// Writes to `*fit` the value at `index`, from 0, in the order of their names.
///
/// # Safety
///
/// `fits` is a live handle of fits, and `fit` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_fits_get(
    fits: *const RfqTunerFits,
    index: usize,
    fit: *mut RfqTunerFit,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let fits = unsafe { get(fits, "fits") }?;
        let (name, found) = get_entry(&fits.fits, index, "the fits")?;
        let written = RfqTunerFit {
            name: name.as_ptr(),
            value: found.value,
            error: found.error.unwrap_or(f64::NAN),
            has_error: found.error.is_some(),
        };
        // SAFETY: as the caller guarantees.
        unsafe { write(fit, "fit", written) }
    })
}

/// Frees fits from `rfq_tuner_analyse`. Null is ignored. The fits of a run are the run's.
///
/// # Safety
///
/// `fits` is null or fits `rfq_tuner_analyse` gave that were not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_fits_free(fits: *mut RfqTunerFits) {
    // SAFETY: as the caller guarantees.
    unsafe { free(fits) }
}

/// Reads the dataset recorded in the folder at `path`, as a session with an output writes it. It is the
/// caller's, to free with `rfq_tuner_dataset_free`.
///
/// # Safety
///
/// `path` is a zero-terminated string, and `dataset` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_dataset_read(
    path: *const c_char,
    dataset: *mut *mut RfqTunerDataset,
) -> RfqTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(dataset, "dataset", || {
            let path = get_text(path, "path")?;
            RfqTunerDataset::new(dataset::read(Path::new(path))?)
        })
    }
}

/// Writes to `*attributes` what the dataset was run with, a JSON object. It is the dataset's: do not free it.
///
/// # Safety
///
/// `dataset` is a live dataset, and `attributes` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_dataset_get_attributes(
    dataset: *const RfqTunerDataset,
    attributes: *mut *const c_char,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let dataset = unsafe { get(dataset, "dataset") }?;
        // SAFETY: as the caller guarantees.
        unsafe { write(attributes, "attributes", dataset.attributes.as_ptr()) }
    })
}

/// Writes to `*count` how many axes the dataset has.
///
/// # Safety
///
/// `dataset` is a live dataset, and `count` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_dataset_get_axis_count(
    dataset: *const RfqTunerDataset,
    count: *mut usize,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { write(count, "count", get(dataset, "dataset")?.axes.len()) }
    })
}

/// Writes to `*axis` the axis at `index`, from 0, in the order of their names.
///
/// # Safety
///
/// `dataset` is a live dataset, and `axis` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_dataset_get_axis(
    dataset: *const RfqTunerDataset,
    index: usize,
    axis: *mut RfqTunerAxis,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let dataset = unsafe { get(dataset, "dataset") }?;
        let entry = get_entry(&dataset.axes, index, "the dataset's axes")?;
        let written = RfqTunerAxis {
            name: entry.name.as_ptr(),
            values: get_start(&entry.values),
            length: entry.values.len(),
            attributes: entry.attributes.as_ptr(),
        };
        // SAFETY: as the caller guarantees.
        unsafe { write(axis, "axis", written) }
    })
}

/// Writes to `*count` how many variables the dataset has.
///
/// # Safety
///
/// `dataset` is a live dataset, and `count` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_dataset_get_variable_count(
    dataset: *const RfqTunerDataset,
    count: *mut usize,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { write(count, "count", get(dataset, "dataset")?.variables.len()) }
    })
}

/// Writes to `*variable` the variable at `index`, from 0, in the order of their names.
///
/// # Safety
///
/// `dataset` is a live dataset, and `variable` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_dataset_get_variable(
    dataset: *const RfqTunerDataset,
    index: usize,
    variable: *mut RfqTunerVariable,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let dataset = unsafe { get(dataset, "dataset") }?;
        let entry = get_entry(&dataset.variables, index, "the dataset's variables")?;
        let written = RfqTunerVariable {
            name: entry.name.as_ptr(),
            axes: get_start(&entry.axis_names),
            axis_count: entry.axis_names.len(),
            real: get_start(&entry.real),
            imaginary: get_start(&entry.imaginary),
            length: entry.real.len(),
            attributes: entry.attributes.as_ptr(),
        };
        // SAFETY: as the caller guarantees.
        unsafe { write(variable, "variable", written) }
    })
}

/// Frees a dataset from `rfq_tuner_dataset_read`. Null is ignored. A run's dataset is the run's.
///
/// # Safety
///
/// `dataset` is null or a dataset `rfq_tuner_dataset_read` gave that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_dataset_free(dataset: *mut RfqTunerDataset) {
    // SAFETY: as the caller guarantees.
    unsafe { free(dataset) }
}

/// Analyses a dataset for one element, with no instrument, and gives what it found: fits the caller frees
/// with `rfq_tuner_fits_free`.
///
/// # Safety
///
/// `node` and `element` are zero-terminated strings, `dataset` a live dataset, and `fits` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_analyse(
    node: *const c_char,
    dataset: *const RfqTunerDataset,
    element: *const c_char,
    fits: *mut *mut RfqTunerFits,
) -> RfqTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(fits, "fits", || {
            let (node, element) = (get_text(node, "node")?, get_text(element, "element")?);
            let dataset = get(dataset, "dataset")?;
            RfqTunerFits::new(&nodes::analyse(node, &dataset.dataset, element)?)
        })
    }
}

impl RfqTunerRun {
    /// The handle of what `node` found and measured.
    pub(crate) fn new(node: &str, run: &NodeRun) -> Result<Self, Error> {
        let mut outcomes = Vec::new();
        for (element, result) in &run.fits {
            outcomes.push(Outcome::new(element, result)?);
        }
        Ok(Self {
            node: get_c_string(node)?,
            outcomes,
            dataset: RfqTunerDataset::new(run.dataset.clone())?,
        })
    }
}

impl Outcome {
    /// The handle's copy of one element's result.
    fn new(element: &str, result: &Result<Fits, Error>) -> Result<Self, Error> {
        let element = get_c_string(element)?;
        Ok(match result {
            Ok(fits) => Self {
                element,
                status: RfqTunerStatus::RFQ_TUNER_OK,
                message: None,
                fits: Some(RfqTunerFits::new(fits)?),
            },
            Err(error) => Self {
                element,
                status: get_status(error.kind),
                message: Some(get_c_string(&error.to_string().replace('\0', " "))?),
                fits: None,
            },
        })
    }

    /// What C reads of the element, pointing into this.
    fn get_c_outcome(&self) -> RfqTunerOutcome {
        RfqTunerOutcome {
            element: self.element.as_ptr(),
            status: self.status,
            message: match &self.message {
                Some(message) => message.as_ptr(),
                None => std::ptr::null(),
            },
            fits: match &self.fits {
                Some(fits) => fits as *const RfqTunerFits,
                None => std::ptr::null(),
            },
        }
    }
}

impl RfqTunerFits {
    /// Copies an element's fits, their names as C strings.
    fn new(fits: &Fits) -> Result<Self, Error> {
        let fits = (fits.iter())
            .map(|(name, fit)| Ok((get_c_string(name)?, *fit)))
            .collect::<Result<_, Error>>()?;
        Ok(Self { fits })
    }
}

impl RfqTunerDataset {
    /// The handle of a dataset, with its names and attributes as C strings.
    fn new(dataset: Dataset) -> Result<Self, Error> {
        let mut axes = Vec::new();
        for (name, axis) in &dataset.axes {
            axes.push(AxisEntry::new(name, axis)?);
        }
        let mut variables = Vec::new();
        for (name, variable) in &dataset.variables {
            variables.push(VariableEntry::new(name, variable)?);
        }
        Ok(Self {
            attributes: get_attributes(&dataset.attributes)?,
            dataset,
            axes,
            variables,
        })
    }
}

impl AxisEntry {
    /// Copies an axis, its name and attributes as C strings.
    fn new(name: &str, axis: &Axis) -> Result<Self, Error> {
        Ok(Self {
            name: get_c_string(name)?,
            values: axis.values.clone(),
            attributes: get_attributes(&axis.attributes)?,
        })
    }
}

impl VariableEntry {
    /// Copies a variable, its real and imaginary parts apart, as C reads them.
    fn new(name: &str, variable: &Variable) -> Result<Self, Error> {
        let axes = get_c_strings(&variable.axes)?;
        // C reads the real and the imaginary parts as two arrays.
        let (real, imaginary) = match &variable.values {
            Values::Real(values) => (values.clone(), Vec::new()),
            Values::Complex(values) => (
                values.iter().map(|value| value.re).collect(),
                values.iter().map(|value| value.im).collect(),
            ),
        };
        Ok(Self {
            name: get_c_string(name)?,
            // The pointers stay good as `axes` moves into `_axes`: each string is on the heap, and stays.
            axis_names: axes.iter().map(|axis| axis.as_ptr()).collect(),
            _axes: axes,
            real,
            imaginary,
            attributes: get_attributes(&variable.attributes)?,
        })
    }
}

/// The entry at `index`, or an error that says how many there are.
// `'a`: the entry returned is borrowed from `entries`, not copied; `T` is any kind of entry.
fn get_entry<'a, T>(entries: &'a [T], index: usize, what: &str) -> Result<&'a T, Error> {
    entries.get(index).ok_or_else(|| {
        Error::invalid_input(format!(
            "the index is {index}, and {what} hold {}",
            entries.len()
        ))
    })
}

/// A dataset's, axis's or variable's attributes as a JSON object.
fn get_attributes(attributes: &Attributes) -> Result<CString, Error> {
    let text = serde_json::to_string(attributes)
        .map_err(|error| Error::invalid_input(format!("attributes as JSON: {error}")))?;
    get_c_string(&text)
}
