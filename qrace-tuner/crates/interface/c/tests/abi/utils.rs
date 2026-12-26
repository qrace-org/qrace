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

//! The C ABI called and read as a C caller would, for the tests of it.

use std::collections::BTreeMap;
use std::ffi::{CStr, CString, c_char, c_void};
use std::path::{Path, PathBuf};
use std::{fs, ptr};

use rfqontrol_tuner_ffi::*;
use rfqontrol_twin::{Emulators, Options, Twin};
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
    unsafe { CStr::from_ptr(rfq_tuner_last_error_message()) }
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
    unsafe { rfq_tuner_free_string(text) };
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
pub type Reader<T> = unsafe extern "C" fn(*const c_char, RfqFormat, *mut *mut T) -> RfqTunerStatus;

/// Has the library read a document, and gives its handle, or its status and message.
pub fn try_read<T>(
    reader: Reader<T>,
    text: &str,
    format: RfqFormat,
) -> Result<*mut T, (RfqTunerStatus, String)> {
    let text = CString::new(text).unwrap();
    let mut handle = ptr::dangling_mut();
    // SAFETY: `text` is a zero-terminated string, and `handle` can be written to.
    let status = unsafe { reader(text.as_ptr(), format, &mut handle) };
    if status == RfqTunerStatus::RFQ_TUNER_OK {
        Ok(handle)
    } else {
        assert!(handle.is_null());
        Err((status, get_message()))
    }
}

/// The handle of a document the library reads.
pub fn read_document<T>(reader: Reader<T>, text: &str, format: RfqFormat) -> *mut T {
    try_read(reader, text, format).unwrap_or_else(|(_, message)| panic!("{message}"))
}

/// What a session is opened with, as a C caller holds it: the documents' handles, and the strings and arrays
/// the configuration points to.
pub struct Documents {
    pub device: *mut RfqTunerDeviceConfig,
    pub nodes: *mut RfqTunerNodeConfig,
    pub hardware: *mut RfqTunerHardwareConfig,
    pub qubits: Vec<CString>,
    pub qubit_pointers: Vec<*const c_char>,
    _cluster: [CString; 2],
    pub clusters: Vec<RfqTunerCluster>,
}

impl Documents {
    /// The test chip's documents, for `qubits` on the cluster at `address`.
    pub fn new(qubits: &[&str], address: &str) -> Self {
        Self::with_device(qubits, address, &read("device_config.toml"))
    }

    /// As [`Self::new`], with `device` as the device configuration's TOML.
    pub fn with_device(qubits: &[&str], address: &str, device: &str) -> Self {
        let qubits: Vec<CString> = qubits
            .iter()
            .map(|qubit| CString::new(*qubit).unwrap())
            .collect();
        let cluster = [
            CString::new(CLUSTER).unwrap(),
            CString::new(address).unwrap(),
        ];
        let clusters = vec![RfqTunerCluster {
            name: cluster[0].as_ptr(),
            address: cluster[1].as_ptr(),
        }];
        Self {
            device: read_document(
                rfq_tuner_device_config_read,
                device,
                RfqFormat::RFQ_FORMAT_TOML,
            ),
            nodes: read_document(
                rfq_tuner_node_config_read,
                &read("node_config.toml"),
                RfqFormat::RFQ_FORMAT_TOML,
            ),
            hardware: read_document(
                rfq_tuner_hardware_config_read,
                &read("hardware.json"),
                RfqFormat::RFQ_FORMAT_JSON,
            ),
            qubit_pointers: qubits.iter().map(|qubit| qubit.as_ptr()).collect(),
            qubits,
            _cluster: cluster,
            clusters,
        }
    }

    /// The configuration as the library takes it, which borrows from `self`.
    pub fn get_config(&self) -> RfqTunerSessionConfig {
        RfqTunerSessionConfig {
            qubits: self.qubit_pointers.as_ptr(),
            qubit_count: self.qubits.len(),
            couplers: ptr::null(),
            coupler_count: 0,
            device_config: self.device,
            node_config: self.nodes,
            hardware_config: self.hardware,
            clusters: self.clusters.as_ptr(),
            cluster_count: self.clusters.len(),
            spi_config: ptr::null(),
            spi_port: ptr::null(),
            start: ptr::null(),
            output: ptr::null(),
            timeout_ms: 0,
            depends_on: ptr::null(),
            depends_on_count: 0,
        }
    }

    /// Opens a session with the configuration, and panics with the library's message if it cannot.
    pub fn open(&self) -> *mut RfqTunerSession {
        try_open(&self.get_config()).unwrap_or_else(|(_, message)| panic!("{message}"))
    }
}

impl Drop for Documents {
    /// Frees the documents' handles.
    fn drop(&mut self) {
        // SAFETY: each is a handle of its type, freed once.
        unsafe {
            rfq_tuner_device_config_free(self.device);
            rfq_tuner_node_config_free(self.nodes);
            rfq_tuner_hardware_config_free(self.hardware);
        }
    }
}

/// Opens a session, or gives the status and message of the failure.
pub fn try_open(
    config: &RfqTunerSessionConfig,
) -> Result<*mut RfqTunerSession, (RfqTunerStatus, String)> {
    let mut session = ptr::dangling_mut();
    // SAFETY: `config` points to live strings, arrays and handles, and `session` can be written to.
    let status = unsafe { rfq_tuner_open(config, &mut session) };
    if status == RfqTunerStatus::RFQ_TUNER_OK {
        Ok(session)
    } else {
        assert!(session.is_null());
        Err((status, get_message()))
    }
}

/// A run's fits by element, or each failure's status and message.
pub type Outcomes =
    BTreeMap<String, Result<BTreeMap<String, (f64, Option<f64>)>, (RfqTunerStatus, String)>>;

/// Reads a handle of fits.
pub fn get_fits(fits: *const RfqTunerFits) -> BTreeMap<String, (f64, Option<f64>)> {
    let mut count = 0;
    // SAFETY: `fits` is a live handle, and `count` can be written to.
    let status = unsafe { rfq_tuner_fits_get_count(fits, &mut count) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
    let mut read = BTreeMap::new();
    for index in 0..count {
        let mut fit = RfqTunerFit {
            name: ptr::null(),
            value: 0.0,
            error: 0.0,
            has_error: false,
        };
        // SAFETY: `fits` is a live handle, and `fit` can be written to.
        let status = unsafe { rfq_tuner_fits_get(fits, index, &mut fit) };
        assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
        let error = fit.has_error.then_some(fit.error);
        read.insert(borrow(fit.name), (fit.value, error));
    }
    read
}

/// Reads a run: its node, and each element's fits or failure.
pub fn get_run(run: *const RfqTunerRun) -> (String, Outcomes) {
    let mut node = ptr::null();
    let mut count = 0;
    // SAFETY: `run` is a live run, and the outputs can be written to.
    unsafe {
        assert_eq!(
            rfq_tuner_run_get_node(run, &mut node),
            RfqTunerStatus::RFQ_TUNER_OK
        );
        assert_eq!(
            rfq_tuner_run_get_count(run, &mut count),
            RfqTunerStatus::RFQ_TUNER_OK
        );
    }
    let mut outcomes = BTreeMap::new();
    for index in 0..count {
        let mut outcome = RfqTunerOutcome {
            element: ptr::null(),
            status: RfqTunerStatus::RFQ_TUNER_OK,
            message: ptr::null(),
            fits: ptr::null(),
        };
        // SAFETY: `run` is a live run, and `outcome` can be written to.
        let status = unsafe { rfq_tuner_run_get(run, index, &mut outcome) };
        assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
        let result = if outcome.status == RfqTunerStatus::RFQ_TUNER_OK {
            assert!(outcome.message.is_null());
            Ok(get_fits(outcome.fits))
        } else {
            assert!(outcome.fits.is_null());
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
pub fn get_dataset(dataset: *const RfqTunerDataset) -> DatasetValues {
    let (mut axis_count, mut variable_count, mut attributes) = (0, 0, ptr::null());
    // SAFETY: `dataset` is live, and the outputs can be written to.
    unsafe {
        assert_eq!(
            rfq_tuner_dataset_get_axis_count(dataset, &mut axis_count),
            RfqTunerStatus::RFQ_TUNER_OK
        );
        assert_eq!(
            rfq_tuner_dataset_get_variable_count(dataset, &mut variable_count),
            RfqTunerStatus::RFQ_TUNER_OK
        );
        assert_eq!(
            rfq_tuner_dataset_get_attributes(dataset, &mut attributes),
            RfqTunerStatus::RFQ_TUNER_OK
        );
    }
    let mut axes = BTreeMap::new();
    for index in 0..axis_count {
        let mut axis = RfqTunerAxis {
            name: ptr::null(),
            values: ptr::null(),
            length: 0,
            attributes: ptr::null(),
        };
        // SAFETY: `dataset` is live, and `axis` can be written to.
        let status = unsafe { rfq_tuner_dataset_get_axis(dataset, index, &mut axis) };
        assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
        axes.insert(borrow(axis.name), get_values(axis.values, axis.length));
    }
    let mut variables = BTreeMap::new();
    for index in 0..variable_count {
        let mut variable = RfqTunerVariable {
            name: ptr::null(),
            axes: ptr::null(),
            axis_count: 0,
            real: ptr::null(),
            imaginary: ptr::null(),
            length: 0,
            attributes: ptr::null(),
        };
        // SAFETY: `dataset` is live, and `variable` can be written to.
        let status = unsafe { rfq_tuner_dataset_get_variable(dataset, index, &mut variable) };
        assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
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
pub fn get_device_state(session: *const RfqTunerSession) -> Value {
    let mut state = ptr::dangling_mut();
    let mut text = ptr::null_mut();
    // SAFETY: the session is open, the outputs can be written to, and `state` is freed once.
    unsafe {
        assert_eq!(
            rfq_tuner_get_device_state(session, &mut state),
            RfqTunerStatus::RFQ_TUNER_OK,
            "{}",
            get_message()
        );
        assert_eq!(
            rfq_tuner_device_state_to_json(state, &mut text),
            RfqTunerStatus::RFQ_TUNER_OK
        );
        rfq_tuner_device_state_free(state);
    }
    serde_json::from_str(&take(text)).unwrap()
}

/// What a progress callback was told: each event's kind, node and elements, and a finished node's run.
pub type Events = Vec<(RfqTunerEventKind, String, Vec<String>, Option<Outcomes>)>;

/// A progress callback that keeps each event in the `Events` of `context`.
pub unsafe extern "C" fn record(event: *const RfqTunerEvent, context: *mut c_void) {
    // SAFETY: `context` is the `Events` the test passed, and `event` is valid during the call.
    let (events, event) = unsafe { (&mut *(context as *mut Events), &*event) };
    // SAFETY: `elements` points to `element_count` strings, valid during the call.
    let elements = unsafe { std::slice::from_raw_parts(event.elements, event.element_count) };
    let elements = elements.iter().map(|element| borrow(*element)).collect();
    let run = (!event.run.is_null()).then(|| get_run(event.run).1);
    events.push((event.kind, borrow(event.node), elements, run));
}
