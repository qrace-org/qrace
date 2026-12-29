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

//! The C ABI called and read as a C caller would, for the tests of it.

use std::collections::BTreeMap;
use std::ffi::{CStr, CString, c_char};
use std::path::{Path, PathBuf};
use std::{fs, ptr};

use qrace_tuner_ffi::*;
use qrace_twin::{Emulators, Options, Twin};
use serde_json::Value;

/// The name the twin's cluster is started and connected under.
pub const CLUSTER: &str = "cluster0";

/// The folder of the two-transmon test chip.
pub fn get_chip_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tuner/tests/chips/two_transmons")
}

/// The folder of a recorded run of resonator spectroscopy.
pub fn get_recorded_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tuner/tests/data/resonator_spectroscopy/20240904-151511-375")
}

/// The text of a file of the test chip's folder.
pub fn read(file: &str) -> String {
    fs::read_to_string(get_chip_folder().join(file)).unwrap()
}

/// The twin of the two-transmon test chip, and its cluster's address.
pub fn start_twin() -> (Emulators, String) {
    let options = Options {
        cluster: CLUSTER.into(),
        ..Options::default()
    };
    let twin = Twin::start_from_text(&read("chip.toml"), &read("wiring.toml"), &options).unwrap();
    let (address, _) = twin.get_addresses();
    (twin, address)
}

/// The library's message for the last call of this thread that failed.
pub fn get_message() -> String {
    // SAFETY: the library returns a zero-terminated string it owns, valid until this thread calls it again.
    unsafe { CStr::from_ptr(qrace_tuner_last_error_message()) }
        .to_string_lossy()
        .into_owned()
}

/// Takes a string the library returned, and frees it.
pub fn take(text: *mut c_char) -> String {
    // SAFETY: `text` is a string the library returned and has not freed.
    let owned = unsafe { CStr::from_ptr(text) }
        .to_string_lossy()
        .into_owned();
    // SAFETY: `text` is the library's, and is freed once.
    unsafe { qrace_tuner_free_string(text) };
    owned
}

/// Borrows a string the library owns.
pub fn borrow(text: *const c_char) -> String {
    // SAFETY: `text` is a zero-terminated string the library owns and has not freed.
    unsafe { CStr::from_ptr(text) }
        .to_string_lossy()
        .into_owned()
}

/// A function of the library that reads one kind of document.
pub type Reader<T> =
    unsafe extern "C" fn(*const c_char, QraceControlFormat, *mut *mut T) -> QraceTunerStatus;

/// Has the library read a document, and gives its handle, or its status and message.
pub fn try_read<T>(
    reader: Reader<T>,
    text: &str,
    format: QraceControlFormat,
) -> Result<*mut T, (QraceTunerStatus, String)> {
    let text = CString::new(text).unwrap();
    let mut handle = ptr::dangling_mut();
    // SAFETY: `text` is a zero-terminated string, and `handle` can be written to.
    let status = unsafe { reader(text.as_ptr(), format, &mut handle) };
    if status == QraceTunerStatus::QRACE_TUNER_OK {
        Ok(handle)
    } else {
        assert!(handle.is_null());
        Err((status, get_message()))
    }
}

/// The handle of a document the library reads.
pub fn read_document<T>(reader: Reader<T>, text: &str, format: QraceControlFormat) -> *mut T {
    try_read(reader, text, format).unwrap_or_else(|(_, message)| panic!("{message}"))
}

/// What a session is opened with, as a C caller holds it: the documents' handles, its qubits and its cluster.
pub struct Documents {
    pub device: *mut QraceTunerDeviceConfig,
    pub nodes: *mut QraceTunerNodeConfig,
    pub hardware: *mut QraceTunerHardwareConfig,
    pub qubits: Vec<CString>,
    pub cluster: CString,
    pub address: CString,
}

impl Documents {
    /// The test chip's documents, for `qubits` on the cluster at `address`.
    pub fn new(qubits: &[&str], address: &str) -> Self {
        Self::with_device(qubits, address, &read("device_config.toml"))
    }

    /// As [`Self::new`], with `device` as the device configuration's TOML.
    pub fn with_device(qubits: &[&str], address: &str, device: &str) -> Self {
        let mut names = Vec::new();
        for qubit in qubits {
            names.push(CString::new(*qubit).unwrap());
        }
        Self {
            device: read_document(
                qrace_tuner_device_config_read,
                device,
                QraceControlFormat::QRACE_CONTROL_FORMAT_TOML,
            ),
            nodes: read_document(
                qrace_tuner_node_config_read,
                &read("node_config.toml"),
                QraceControlFormat::QRACE_CONTROL_FORMAT_TOML,
            ),
            hardware: read_document(
                qrace_tuner_hardware_config_read,
                &read("hardware.json"),
                QraceControlFormat::QRACE_CONTROL_FORMAT_JSON,
            ),
            qubits: names,
            cluster: CString::new(CLUSTER).unwrap(),
            address: CString::new(address).unwrap(),
        }
    }

    /// A configuration of the qubits and the documents that says nothing of the cluster yet.
    pub fn make_config_without_cluster(&self) -> *mut QraceTunerSessionConfig {
        let qubits: Vec<*const c_char> = self.qubits.iter().map(|qubit| qubit.as_ptr()).collect();
        let mut config = ptr::dangling_mut();
        // SAFETY: `qubits` holds as many strings as its length, the documents are live, and `config` can be
        // written to.
        unsafe {
            let status = qrace_tuner_session_config_new(
                qubits.as_ptr(),
                qubits.len(),
                self.device,
                self.hardware,
                &mut config,
            );
            assert_eq!(
                status,
                QraceTunerStatus::QRACE_TUNER_OK,
                "{}",
                get_message()
            );
            let status = qrace_tuner_session_config_set_node_config(config, self.nodes);
            assert_eq!(
                status,
                QraceTunerStatus::QRACE_TUNER_OK,
                "{}",
                get_message()
            );
        }
        config
    }

    /// The configuration of a session on the cluster, for the caller to free, or to open with [`try_open`].
    pub fn make_config(&self) -> *mut QraceTunerSessionConfig {
        let config = self.make_config_without_cluster();
        assert_eq!(self.add_cluster(config), QraceTunerStatus::QRACE_TUNER_OK);
        config
    }

    /// Adds the cluster to `config`.
    pub fn add_cluster(&self, config: *mut QraceTunerSessionConfig) -> QraceTunerStatus {
        // SAFETY: `config` is live, and the name and the address are strings.
        unsafe {
            qrace_tuner_session_config_add_cluster(
                config,
                self.cluster.as_ptr(),
                self.address.as_ptr(),
            )
        }
    }

    /// Opens a session with the configuration, and panics with the library's message if it cannot.
    pub fn open(&self) -> *mut QraceTunerSession {
        try_open(self.make_config()).unwrap_or_else(|(_, message)| panic!("{message}"))
    }
}

impl Drop for Documents {
    /// Frees the documents' handles.
    fn drop(&mut self) {
        // SAFETY: each is a handle of its type, freed once.
        unsafe {
            qrace_tuner_device_config_free(self.device);
            qrace_tuner_node_config_free(self.nodes);
            qrace_tuner_hardware_config_free(self.hardware);
        }
    }
}

/// Opens a session with `config`, which it frees, or gives the status and message of the failure.
pub fn try_open(
    config: *mut QraceTunerSessionConfig,
) -> Result<*mut QraceTunerSession, (QraceTunerStatus, String)> {
    let mut session = ptr::dangling_mut();
    // SAFETY: `config` is live and freed once, and `session` can be written to.
    let status = unsafe {
        let status = qrace_tuner_open(config, &mut session);
        qrace_tuner_session_config_free(config);
        status
    };
    if status == QraceTunerStatus::QRACE_TUNER_OK {
        Ok(session)
    } else {
        assert!(session.is_null());
        Err((status, get_message()))
    }
}

/// A run's fits by element, or each failure's status and message.
pub type Outcomes =
    BTreeMap<String, Result<BTreeMap<String, (f64, Option<f64>)>, (QraceTunerStatus, String)>>;

/// Reads a handle of fits.
pub fn get_fits(fits: *const QraceTunerFits) -> BTreeMap<String, (f64, Option<f64>)> {
    let mut count = 0;
    // SAFETY: `fits` is a live handle, and `count` can be written to.
    let status = unsafe { qrace_tuner_fits_get_count(fits, &mut count) };
    assert_eq!(status, QraceTunerStatus::QRACE_TUNER_OK);
    let mut read = BTreeMap::new();
    for index in 0..count {
        let mut fit = QraceTunerFit {
            name: ptr::null(),
            value: 0.0,
            error: 0.0,
            has_error: false,
        };
        // SAFETY: `fits` is a live handle, and `fit` can be written to.
        let status = unsafe { qrace_tuner_fits_get(fits, index, &mut fit) };
        assert_eq!(status, QraceTunerStatus::QRACE_TUNER_OK);
        let error = fit.has_error.then_some(fit.error);
        read.insert(borrow(fit.name), (fit.value, error));
    }
    read
}

/// Reads the fits of the element at `index` of a run.
fn get_fits_at(run: *const QraceTunerRun, index: usize) -> BTreeMap<String, (f64, Option<f64>)> {
    let mut fits = ptr::dangling_mut();
    // SAFETY: `run` is a live run, and `fits` can be written to.
    let status = unsafe { qrace_tuner_run_get_fits(run, index, &mut fits) };
    assert_eq!(
        status,
        QraceTunerStatus::QRACE_TUNER_OK,
        "{}",
        get_message()
    );
    let read = get_fits(fits);
    // SAFETY: `fits` is live and freed once.
    unsafe { qrace_tuner_fits_free(fits) };
    read
}

/// Reads a run: its node, and each element's fits or failure.
pub fn get_run(run: *const QraceTunerRun) -> (String, Outcomes) {
    let mut node = ptr::null();
    let mut count = 0;
    // SAFETY: `run` is a live run, and the outputs can be written to.
    unsafe {
        assert_eq!(
            qrace_tuner_run_get_node(run, &mut node),
            QraceTunerStatus::QRACE_TUNER_OK
        );
        assert_eq!(
            qrace_tuner_run_get_count(run, &mut count),
            QraceTunerStatus::QRACE_TUNER_OK
        );
    }
    let mut outcomes = BTreeMap::new();
    for index in 0..count {
        let mut outcome = QraceTunerOutcome {
            element: ptr::null(),
            status: QraceTunerStatus::QRACE_TUNER_OK,
            message: ptr::null(),
        };
        // SAFETY: `run` is a live run, and `outcome` can be written to.
        let status = unsafe { qrace_tuner_run_get(run, index, &mut outcome) };
        assert_eq!(status, QraceTunerStatus::QRACE_TUNER_OK);
        let result = if outcome.status == QraceTunerStatus::QRACE_TUNER_OK {
            assert!(outcome.message.is_null());
            Ok(get_fits_at(run, index))
        } else {
            Err((outcome.status, borrow(outcome.message)))
        };
        outcomes.insert(borrow(outcome.element), result);
    }
    (borrow(node), outcomes)
}

/// A variable's axes, and its real and imaginary values.
pub type VariableValues = (Vec<String>, Vec<f64>, Option<Vec<f64>>);

/// A dataset's axes, and its variables.
pub struct DatasetValues {
    pub axes: BTreeMap<String, Vec<f64>>,
    pub variables: BTreeMap<String, VariableValues>,
    pub attributes: Value,
}

/// Reads a handle of a dataset.
pub fn get_dataset(dataset: *const QraceTunerDataset) -> DatasetValues {
    let (mut axis_count, mut variable_count, mut attributes) = (0, 0, ptr::null());
    // SAFETY: `dataset` is live, and the outputs can be written to.
    unsafe {
        assert_eq!(
            qrace_tuner_dataset_get_axis_count(dataset, &mut axis_count),
            QraceTunerStatus::QRACE_TUNER_OK
        );
        assert_eq!(
            qrace_tuner_dataset_get_variable_count(dataset, &mut variable_count),
            QraceTunerStatus::QRACE_TUNER_OK
        );
        assert_eq!(
            qrace_tuner_dataset_get_attributes(dataset, &mut attributes),
            QraceTunerStatus::QRACE_TUNER_OK
        );
    }
    let mut axes = BTreeMap::new();
    for index in 0..axis_count {
        let mut axis = QraceTunerAxis {
            name: ptr::null(),
            values: ptr::null(),
            length: 0,
            attributes: ptr::null(),
        };
        // SAFETY: `dataset` is live, and `axis` can be written to.
        let status = unsafe { qrace_tuner_dataset_get_axis(dataset, index, &mut axis) };
        assert_eq!(status, QraceTunerStatus::QRACE_TUNER_OK);
        axes.insert(borrow(axis.name), get_values(axis.values, axis.length));
    }
    let mut variables = BTreeMap::new();
    for index in 0..variable_count {
        let mut variable = QraceTunerVariable {
            name: ptr::null(),
            axes: ptr::null(),
            axis_count: 0,
            real: ptr::null(),
            imaginary: ptr::null(),
            length: 0,
            attributes: ptr::null(),
        };
        // SAFETY: `dataset` is live, and `variable` can be written to.
        let status = unsafe { qrace_tuner_dataset_get_variable(dataset, index, &mut variable) };
        assert_eq!(status, QraceTunerStatus::QRACE_TUNER_OK);
        // SAFETY: `axes` points to `axis_count` strings the dataset owns.
        let names = unsafe { std::slice::from_raw_parts(variable.axes, variable.axis_count) };
        let names = names.iter().map(|name| borrow(*name)).collect();
        let imaginary = (!variable.imaginary.is_null())
            .then(|| get_values(variable.imaginary, variable.length));
        let real = get_values(variable.real, variable.length);
        variables.insert(borrow(variable.name), (names, real, imaginary));
    }
    DatasetValues {
        axes,
        variables,
        attributes: serde_json::from_str(&borrow(attributes)).unwrap(),
    }
}

/// A copy of the numbers of a dataset's array.
pub fn get_values(values: *const f64, length: usize) -> Vec<f64> {
    if length == 0 {
        return Vec::new();
    }
    // SAFETY: `values` points to `length` numbers the dataset owns.
    unsafe { std::slice::from_raw_parts(values, length) }.to_vec()
}

/// The session's device state, read as JSON.
pub fn get_device_state(session: *const QraceTunerSession) -> Value {
    let mut state = ptr::dangling_mut();
    let mut text = ptr::null_mut();
    // SAFETY: the session is open, the outputs can be written to, and `state` is freed once.
    unsafe {
        assert_eq!(
            qrace_tuner_get_device_state(session, &mut state),
            QraceTunerStatus::QRACE_TUNER_OK,
            "{}",
            get_message()
        );
        assert_eq!(
            qrace_tuner_device_state_to_json(state, &mut text),
            QraceTunerStatus::QRACE_TUNER_OK
        );
        qrace_tuner_device_state_free(state);
    }
    serde_json::from_str(&take(text)).unwrap()
}

/// What a tune's events told: each one's kind, node and elements, and a finished node's run.
pub type Events = Vec<(QraceTunerEventKind, String, Vec<String>, Option<Outcomes>)>;

/// Starts tuning `target`.
pub fn start_tune(session: *const QraceTunerSession, target: &str) -> *mut QraceTunerTune {
    let target = CString::new(target).unwrap();
    let mut tune = ptr::dangling_mut();
    // SAFETY: the session is open, `target` a string, and `tune` can be written to.
    let status = unsafe { qrace_tuner_start_tune(session, target.as_ptr(), &mut tune) };
    assert_eq!(
        status,
        QraceTunerStatus::QRACE_TUNER_OK,
        "{}",
        get_message()
    );
    tune
}

/// Goes on to a tune's next event: whether there is one, or the status of what ended the tune.
pub fn advance(tune: *mut QraceTunerTune) -> Result<bool, QraceTunerStatus> {
    let mut has_event = false;
    // SAFETY: `tune` is live and of this thread, and `has_event` can be written to.
    match unsafe { qrace_tuner_tune_advance(tune, &mut has_event) } {
        QraceTunerStatus::QRACE_TUNER_OK => Ok(has_event),
        status => Err(status),
    }
}

/// Goes through a tune to its end, and frees it: its events, and how it ended.
pub fn finish(tune: *mut QraceTunerTune) -> (Events, Result<(), QraceTunerStatus>) {
    let mut events = Vec::new();
    let ended = loop {
        match advance(tune) {
            Ok(true) => events.push(get_event(tune)),
            Ok(false) => break Ok(()),
            Err(status) => break Err(status),
        }
    };
    // SAFETY: `tune` is live and freed once.
    unsafe { qrace_tuner_tune_free(tune) };
    (events, ended)
}

/// Reads the event a tune is at.
fn get_event(
    tune: *const QraceTunerTune,
) -> (QraceTunerEventKind, String, Vec<String>, Option<Outcomes>) {
    let mut event = QraceTunerEvent {
        kind: QraceTunerEventKind::QRACE_TUNER_STARTED,
        node: ptr::null(),
        elements: ptr::null(),
        element_count: 0,
    };
    // SAFETY: `tune` is live and of this thread, and `event` can be written to.
    let status = unsafe { qrace_tuner_tune_get_event(tune, &mut event) };
    assert_eq!(
        status,
        QraceTunerStatus::QRACE_TUNER_OK,
        "{}",
        get_message()
    );
    // SAFETY: `elements` points to `element_count` strings, valid until the tune goes on.
    let elements = unsafe { std::slice::from_raw_parts(event.elements, event.element_count) };
    let elements = elements.iter().map(|element| borrow(*element)).collect();
    (event.kind, borrow(event.node), elements, get_outcomes(tune))
}

/// What the node found that has just ended, or none for one that has just started.
fn get_outcomes(tune: *const QraceTunerTune) -> Option<Outcomes> {
    let mut run = ptr::dangling_mut();
    // SAFETY: `tune` is live and of this thread, and `run` can be written to.
    if unsafe { qrace_tuner_tune_get_run(tune, &mut run) } != QraceTunerStatus::QRACE_TUNER_OK {
        assert!(run.is_null());
        return None;
    }
    let outcomes = get_run(run).1;
    // SAFETY: `run` is live and freed once.
    unsafe { qrace_tuner_run_free(run) };
    Some(outcomes)
}
