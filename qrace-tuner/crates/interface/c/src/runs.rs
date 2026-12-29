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

//! What a node found and measured, as handles a caller reads in place: no text to write and to parse.
//!
//! A run holds each element's fits, or why it is not calibrated, and its dataset. A dataset holds its axes
//! and variables as arrays; only their attributes, which a node fills as it likes, are JSON.

use std::ffi::{CString, c_char};
use std::path::Path;
use std::sync::Arc;

use qrace_tuner::fit::dataset::{self, Attributes, Axis, Dataset, Values, Variable};
use qrace_tuner::{Error, Fit, Fits, NodeRun, nodes};

use crate::text::{Texts, get_c_string};
use crate::{QraceTunerStatus, free, get, get_start, get_status, get_text, put, run, write};

/// What a node found of each element, and what it measured, from `qrace_tuner_run_node` or a tune.
// `Arc`: a copy of it, of its fits or of its dataset is one more owner of the same, and copies nothing.
#[derive(Clone)]
pub struct QraceTunerRun(Arc<RunEntries>);

struct RunEntries {
    node: CString,
    outcomes: Vec<Outcome>,
    dataset: QraceTunerDataset,
}

/// One element's fits, or why it is not calibrated.
struct Outcome {
    element: CString,
    status: QraceTunerStatus,
    message: Option<CString>,
    fits: Option<QraceTunerFits>,
}

/// The values an analysis found of one element, by name.
#[derive(Clone)]
pub struct QraceTunerFits(Arc<Vec<(CString, Fit)>>);

/// A value an analysis found, with its standard error if the fit gives one. `name` is valid until what holds
/// it is freed.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTunerFit {
    pub name: *const c_char,
    pub value: f64,
    /// The standard error, if `has_error`.
    pub error: f64,
    pub has_error: bool,
}

/// One element of a run: `QRACE_TUNER_OK` with a null `message`, or the status and the message of why it is not
/// calibrated. Its pointers are valid until the run is freed.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTunerOutcome {
    pub element: *const c_char,
    pub status: QraceTunerStatus,
    pub message: *const c_char,
}

/// What a node measured: its axes and variables by name, and what it was run with.
#[derive(Clone)]
pub struct QraceTunerDataset(Arc<DatasetEntries>);

struct DatasetEntries {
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
    axes: Texts,
    real: Vec<f64>,
    imaginary: Vec<f64>,
    attributes: CString,
}

/// What a sweep steps through. Its pointers are valid until what holds the dataset is freed.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTunerAxis {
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
pub struct QraceTunerVariable {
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
pub unsafe extern "C" fn qrace_tuner_run_get_node(
    run: *const QraceTunerRun,
    node: *mut *const c_char,
) -> QraceTunerStatus {
    crate::run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { write(node, "node", get(run, "run")?.0.node.as_ptr()) }
    })
}

/// Writes to `*count` how many elements the node ran for.
///
/// # Safety
///
/// `run` is a live run, and `count` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_run_get_count(
    run: *const QraceTunerRun,
    count: *mut usize,
) -> QraceTunerStatus {
    crate::run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { write(count, "count", get(run, "run")?.0.outcomes.len()) }
    })
}

/// Writes to `*outcome` the element at `index`, from 0, in the order of their names, and what the node found
/// of it.
///
/// # Safety
///
/// `run` is a live run, and `outcome` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_run_get(
    run: *const QraceTunerRun,
    index: usize,
    outcome: *mut QraceTunerOutcome,
) -> QraceTunerStatus {
    crate::run(|| {
        // SAFETY: as the caller guarantees.
        let run = unsafe { get(run, "run") }?;
        let entry = get_entry(&run.0.outcomes, index, "the run")?;
        // SAFETY: as the caller guarantees.
        unsafe { write(outcome, "outcome", entry.get_c_outcome()) }
    })
}

/// What the node found of the element at `index`, from 0. That of an element that is not calibrated is
/// `QRACE_TUNER_INVALID_INPUT`. The fits are the caller's, to free with `qrace_tuner_fits_free`, and may outlive the run.
///
/// # Safety
///
/// `run` is a live run, and `fits` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_run_get_fits(
    run: *const QraceTunerRun,
    index: usize,
    fits: *mut *mut QraceTunerFits,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(fits, "fits", || {
            let outcome = get_entry(&get(run, "run")?.0.outcomes, index, "the run")?;
            (outcome.fits.clone()).ok_or_else(|| {
                let element = outcome.element.to_string_lossy();
                Error::invalid_input(format!("{element} is not calibrated: it has no fits"))
            })
        })
    }
}

/// What the node measured. The dataset is the caller's, to free with `qrace_tuner_dataset_free`, and may outlive the
/// run.
///
/// # Safety
///
/// `run` is a live run, and `dataset` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_run_get_dataset(
    run: *const QraceTunerRun,
    dataset: *mut *mut QraceTunerDataset,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(dataset, "dataset", || {
            Ok(get(run, "run")?.0.dataset.clone())
        })
    }
}

/// Frees a run. Null is ignored.
///
/// # Safety
///
/// `run` is null or a run of this library that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_run_free(run: *mut QraceTunerRun) {
    // SAFETY: as the caller guarantees.
    unsafe { free(run) }
}

/// Writes to `*count` how many values the fits hold.
///
/// # Safety
///
/// `fits` is a live handle of fits, and `count` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_fits_get_count(
    fits: *const QraceTunerFits,
    count: *mut usize,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { write(count, "count", get(fits, "fits")?.0.len()) }
    })
}

/// Writes to `*fit` the value at `index`, from 0, in the order of their names.
///
/// # Safety
///
/// `fits` is a live handle of fits, and `fit` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_fits_get(
    fits: *const QraceTunerFits,
    index: usize,
    fit: *mut QraceTunerFit,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let fits = unsafe { get(fits, "fits") }?;
        let (name, found) = get_entry(&fits.0, index, "the fits")?;
        let written = QraceTunerFit {
            name: name.as_ptr(),
            value: found.value,
            error: found.error.unwrap_or(f64::NAN),
            has_error: found.error.is_some(),
        };
        // SAFETY: as the caller guarantees.
        unsafe { write(fit, "fit", written) }
    })
}

/// Frees fits. Null is ignored.
///
/// # Safety
///
/// `fits` is null or fits of this library that were not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_fits_free(fits: *mut QraceTunerFits) {
    // SAFETY: as the caller guarantees.
    unsafe { free(fits) }
}

/// Reads the dataset recorded in the folder at `path`, as a session with an output writes it. It is the
/// caller's, to free with `qrace_tuner_dataset_free`.
///
/// # Safety
///
/// `path` is a zero-terminated string, and `dataset` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_dataset_read(
    path: *const c_char,
    dataset: *mut *mut QraceTunerDataset,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(dataset, "dataset", || {
            let path = get_text(path, "path")?;
            QraceTunerDataset::new(dataset::read(Path::new(path))?)
        })
    }
}

/// Writes to `*attributes` what the dataset was run with, a JSON object. It is the dataset's: do not free it.
///
/// # Safety
///
/// `dataset` is a live dataset, and `attributes` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_dataset_get_attributes(
    dataset: *const QraceTunerDataset,
    attributes: *mut *const c_char,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let dataset = unsafe { get(dataset, "dataset") }?;
        // SAFETY: as the caller guarantees.
        unsafe { write(attributes, "attributes", dataset.0.attributes.as_ptr()) }
    })
}

/// Writes to `*count` how many axes the dataset has.
///
/// # Safety
///
/// `dataset` is a live dataset, and `count` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_dataset_get_axis_count(
    dataset: *const QraceTunerDataset,
    count: *mut usize,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { write(count, "count", get(dataset, "dataset")?.0.axes.len()) }
    })
}

/// Writes to `*axis` the axis at `index`, from 0, in the order of their names.
///
/// # Safety
///
/// `dataset` is a live dataset, and `axis` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_dataset_get_axis(
    dataset: *const QraceTunerDataset,
    index: usize,
    axis: *mut QraceTunerAxis,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let dataset = unsafe { get(dataset, "dataset") }?;
        let entry = get_entry(&dataset.0.axes, index, "the dataset's axes")?;
        let written = QraceTunerAxis {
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
pub unsafe extern "C" fn qrace_tuner_dataset_get_variable_count(
    dataset: *const QraceTunerDataset,
    count: *mut usize,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { write(count, "count", get(dataset, "dataset")?.0.variables.len()) }
    })
}

/// Writes to `*variable` the variable at `index`, from 0, in the order of their names.
///
/// # Safety
///
/// `dataset` is a live dataset, and `variable` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_dataset_get_variable(
    dataset: *const QraceTunerDataset,
    index: usize,
    variable: *mut QraceTunerVariable,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let dataset = unsafe { get(dataset, "dataset") }?;
        let entry = get_entry(&dataset.0.variables, index, "the dataset's variables")?;
        let written = QraceTunerVariable {
            name: entry.name.as_ptr(),
            axes: entry.axes.as_ptr(),
            axis_count: entry.axes.len(),
            real: get_start(&entry.real),
            imaginary: get_start(&entry.imaginary),
            length: entry.real.len(),
            attributes: entry.attributes.as_ptr(),
        };
        // SAFETY: as the caller guarantees.
        unsafe { write(variable, "variable", written) }
    })
}

/// Frees a dataset. Null is ignored.
///
/// # Safety
///
/// `dataset` is null or a dataset of this library that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_dataset_free(dataset: *mut QraceTunerDataset) {
    // SAFETY: as the caller guarantees.
    unsafe { free(dataset) }
}

/// Analyses a dataset for one element, with no instrument, and gives what it found: fits the caller frees
/// with `qrace_tuner_fits_free`.
///
/// # Safety
///
/// `node` and `element` are zero-terminated strings, `dataset` a live dataset, and `fits` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_analyse(
    node: *const c_char,
    dataset: *const QraceTunerDataset,
    element: *const c_char,
    fits: *mut *mut QraceTunerFits,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(fits, "fits", || {
            let (node, element) = (get_text(node, "node")?, get_text(element, "element")?);
            let dataset = get(dataset, "dataset")?;
            QraceTunerFits::new(&nodes::analyse(node, &dataset.0.dataset, element)?)
        })
    }
}

impl QraceTunerRun {
    /// The handle of what `node` found and measured.
    pub(crate) fn new(node: &str, run: NodeRun) -> Result<Self, Error> {
        let mut outcomes = Vec::new();
        for (element, result) in &run.fits {
            outcomes.push(Outcome::new(element, result)?);
        }
        Ok(Self(Arc::new(RunEntries {
            node: get_c_string(node)?,
            outcomes,
            dataset: QraceTunerDataset::new(run.dataset)?,
        })))
    }
}

impl Outcome {
    /// The handle's copy of one element's result.
    fn new(element: &str, result: &Result<Fits, Error>) -> Result<Self, Error> {
        let element = get_c_string(element)?;
        Ok(match result {
            Ok(fits) => Self {
                element,
                status: QraceTunerStatus::QRACE_TUNER_OK,
                message: None,
                fits: Some(QraceTunerFits::new(fits)?),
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
    fn get_c_outcome(&self) -> QraceTunerOutcome {
        QraceTunerOutcome {
            element: self.element.as_ptr(),
            status: self.status,
            message: match &self.message {
                Some(message) => message.as_ptr(),
                None => std::ptr::null(),
            },
        }
    }
}

impl QraceTunerFits {
    /// Copies an element's fits, their names as C strings.
    fn new(fits: &Fits) -> Result<Self, Error> {
        let fits = (fits.iter())
            .map(|(name, fit)| Ok((get_c_string(name)?, *fit)))
            .collect::<Result<_, Error>>()?;
        Ok(Self(Arc::new(fits)))
    }
}

impl QraceTunerDataset {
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
        Ok(Self(Arc::new(DatasetEntries {
            attributes: get_attributes(&dataset.attributes)?,
            dataset,
            axes,
            variables,
        })))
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
            axes: Texts::new(&variable.axes)?,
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
