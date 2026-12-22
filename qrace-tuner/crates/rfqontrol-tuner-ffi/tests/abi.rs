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

//! The C ABI, called as C calls it, on rfqontrol's twin.

use std::collections::BTreeMap;
use std::ffi::{CStr, CString, c_char, c_void};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr;
use std::sync::mpsc;
use std::thread;

use rfqontrol_tuner_ffi::*;
use rfqontrol_twin::{Emulators, Options, Twin};
use serde_json::{Value, json};

const CLUSTER: &str = "cluster0";

fn get_chip_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../rfqontrol-tuner/tests/chips/two_transmons")
}

fn get_recorded_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../rfqontrol-tuner/tests/data/resonator_spectroscopy/20240904-151511-375")
}

fn read(file: &str) -> String {
    fs::read_to_string(get_chip_folder().join(file)).unwrap()
}

/// The twin of the two-transmon test chip, and its cluster's address.
fn start_twin() -> (Emulators, String) {
    let options = Options {
        cluster: CLUSTER.into(),
        ..Options::default()
    };
    let twin = Twin::start_from_text(&read("chip.toml"), &read("wiring.toml"), &options).unwrap();
    let (address, _) = twin.get_addresses();
    (twin, address)
}

fn get_message() -> String {
    // SAFETY: the library returns a zero-terminated string it owns, valid until this thread calls it again.
    unsafe { CStr::from_ptr(rfq_tuner_last_error_message()) }
        .to_string_lossy()
        .into_owned()
}

/// Takes a string the library returned, and frees it.
fn take(text: *mut c_char) -> String {
    // SAFETY: `text` is a string the library returned and has not freed.
    let owned = unsafe { CStr::from_ptr(text) }
        .to_string_lossy()
        .into_owned();
    // SAFETY: `text` is the library's, and is freed once.
    unsafe { rfq_tuner_free_string(text) };
    owned
}

/// Borrows a string the library owns.
fn borrow(text: *const c_char) -> String {
    // SAFETY: `text` is a zero-terminated string the library owns and has not freed.
    unsafe { CStr::from_ptr(text) }
        .to_string_lossy()
        .into_owned()
}

type Reader<T> = unsafe extern "C" fn(*const c_char, RfqFormat, *mut *mut T) -> RfqTunerStatus;

/// Has the library read a document, and gives its handle, or its status and message.
fn try_read<T>(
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

fn read_document<T>(reader: Reader<T>, text: &str, format: RfqFormat) -> *mut T {
    try_read(reader, text, format).unwrap_or_else(|(_, message)| panic!("{message}"))
}

/// What a session is opened with, as a C caller holds it: the documents' handles, and the strings and arrays
/// the configuration points to.
struct Documents {
    device: *mut RfqTunerDeviceConfig,
    nodes: *mut RfqTunerNodeConfig,
    hardware: *mut RfqTunerHardwareConfig,
    qubits: Vec<CString>,
    qubit_pointers: Vec<*const c_char>,
    _cluster: [CString; 2],
    clusters: Vec<RfqTunerCluster>,
}

impl Documents {
    fn new(qubits: &[&str], address: &str) -> Self {
        Self::with_device(qubits, address, &read("device_config.toml"))
    }

    fn with_device(qubits: &[&str], address: &str, device: &str) -> Self {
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

    fn get_config(&self) -> RfqTunerSessionConfig {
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

    fn open(&self) -> *mut RfqTunerSession {
        try_open(&self.get_config()).unwrap_or_else(|(_, message)| panic!("{message}"))
    }
}

impl Drop for Documents {
    fn drop(&mut self) {
        // SAFETY: each is a handle of its type, freed once.
        unsafe {
            rfq_tuner_device_config_free(self.device);
            rfq_tuner_node_config_free(self.nodes);
            rfq_tuner_hardware_config_free(self.hardware);
        }
    }
}

fn try_open(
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
type Outcomes =
    BTreeMap<String, Result<BTreeMap<String, (f64, Option<f64>)>, (RfqTunerStatus, String)>>;

/// Reads a handle of fits.
fn get_fits(fits: *const RfqTunerFits) -> BTreeMap<String, (f64, Option<f64>)> {
    let mut count = 0;
    // SAFETY: `fits` is a live handle, and `count` can be written to.
    let status = unsafe { rfq_tuner_fits_get_count(fits, &mut count) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
    (0..count)
        .map(|index| {
            let mut fit = RfqTunerFit {
                name: ptr::null(),
                value: 0.0,
                error: 0.0,
                has_error: false,
            };
            // SAFETY: `fits` is a live handle, and `fit` can be written to.
            let status = unsafe { rfq_tuner_fits_get(fits, index, &mut fit) };
            assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
            (
                borrow(fit.name),
                (fit.value, fit.has_error.then_some(fit.error)),
            )
        })
        .collect()
}

/// Reads a run: its node, and each element's fits or failure.
fn get_run(run: *const RfqTunerRun) -> (String, Outcomes) {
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
    let outcomes = (0..count)
        .map(|index| {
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
            (borrow(outcome.element), result)
        })
        .collect();
    (borrow(node), outcomes)
}

/// A variable's axes, and its real and imaginary values.
type VariableValues = (Vec<String>, Vec<f64>, Option<Vec<f64>>);

/// A dataset's axes, and its variables.
struct DatasetValues {
    axes: BTreeMap<String, Vec<f64>>,
    variables: BTreeMap<String, VariableValues>,
    attributes: Value,
}

fn get_dataset(dataset: *const RfqTunerDataset) -> DatasetValues {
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
    let axes = (0..axis_count)
        .map(|index| {
            let mut axis = RfqTunerAxis {
                name: ptr::null(),
                values: ptr::null(),
                length: 0,
                attributes: ptr::null(),
            };
            // SAFETY: `dataset` is live, and `axis` can be written to.
            let status = unsafe { rfq_tuner_dataset_get_axis(dataset, index, &mut axis) };
            assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
            (borrow(axis.name), get_values(axis.values, axis.length))
        })
        .collect();
    let variables = (0..variable_count)
        .map(|index| {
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
            (borrow(variable.name), (names, real, imaginary))
        })
        .collect();
    DatasetValues {
        axes,
        variables,
        attributes: serde_json::from_str(&borrow(attributes)).unwrap(),
    }
}

fn get_values(values: *const f64, length: usize) -> Vec<f64> {
    if length == 0 {
        return Vec::new();
    }
    // SAFETY: `values` points to `length` numbers the dataset owns.
    unsafe { std::slice::from_raw_parts(values, length) }.to_vec()
}

fn get_device_state(session: *const RfqTunerSession) -> Value {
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
type Events = Vec<(RfqTunerEventKind, String, Vec<String>, Option<Outcomes>)>;

unsafe extern "C" fn record(event: *const RfqTunerEvent, context: *mut c_void) {
    // SAFETY: `context` is the `Events` the test passed, and `event` is valid during the call.
    let (events, event) = unsafe { (&mut *(context as *mut Events), &*event) };
    // SAFETY: `elements` points to `element_count` strings, valid during the call.
    let elements = unsafe { std::slice::from_raw_parts(event.elements, event.element_count) };
    let elements = elements.iter().map(|element| borrow(*element)).collect();
    let run = (!event.run.is_null()).then(|| get_run(event.run).1);
    events.push((event.kind, borrow(event.node), elements, run));
}

#[test]
fn a_tune_tells_each_node_as_it_starts_and_ends_and_gives_the_state_and_the_device_file() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06", "q07"], &address);
    let session = documents.open();
    let target = CString::new("rabi_oscillations").unwrap();
    let mut events = Events::new();

    // SAFETY: the session is open, `target` a string, and `events` outlives the call.
    let status = unsafe {
        rfq_tuner_tune(
            session,
            target.as_ptr(),
            Some(record),
            &mut events as *mut Events as *mut c_void,
        )
    };

    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    use RfqTunerEventKind::{RFQ_TUNER_FINISHED, RFQ_TUNER_STARTED};
    let names: Vec<(RfqTunerEventKind, &str)> = events
        .iter()
        .map(|(kind, node, ..)| (*kind, node.as_str()))
        .collect();
    assert_eq!(
        names,
        [
            (RFQ_TUNER_STARTED, "resonator_spectroscopy"),
            (RFQ_TUNER_FINISHED, "resonator_spectroscopy"),
            (RFQ_TUNER_STARTED, "qubit_01_spectroscopy"),
            (RFQ_TUNER_FINISHED, "qubit_01_spectroscopy"),
            (RFQ_TUNER_STARTED, "rabi_oscillations"),
            (RFQ_TUNER_FINISHED, "rabi_oscillations"),
        ]
    );
    assert_eq!(events[0].2, ["q06", "q07"]);
    assert!(events[0].3.is_none());
    let run = events[5].3.as_ref().unwrap();
    assert!(run["q07"].as_ref().unwrap()["amp180"].0 > 0.0, "{run:?}");
    let state = get_device_state(session);
    assert_eq!(state["cs"]["q06"]["rabi_oscillations"], json!("calibrated"));
    let mut text = ptr::null_mut();
    // SAFETY: the session is open, and `text` can be written to.
    let status = unsafe { rfq_tuner_get_device_file(session, &mut text) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
    assert!(take(text).contains("defcal x $1"));
    // SAFETY: the session is open and not in use.
    unsafe { rfq_tuner_close(session) };
}

/// `rfq_tuner_run_nodes` runs the nodes named, in their order, telling each as `rfq_tuner_tune` does; none,
/// or names that are not nodes, are `InvalidInput`.
#[test]
fn run_nodes_runs_the_nodes_named_in_their_order() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let session = documents.open();
    let names =
        ["qubit_01_spectroscopy", "resonator_spectroscopy"].map(|name| CString::new(name).unwrap());
    let nodes = names.each_ref().map(|name| name.as_ptr());
    let mut events = Events::new();

    // SAFETY: the session is open, `nodes` two strings, and `events` outlives the call.
    let status = unsafe {
        rfq_tuner_run_nodes(
            session,
            nodes.as_ptr(),
            nodes.len(),
            Some(record),
            &mut events as *mut Events as *mut c_void,
        )
    };

    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    let started: Vec<&str> = (events.iter())
        .filter(|(kind, ..)| *kind == RfqTunerEventKind::RFQ_TUNER_STARTED)
        .map(|(_, node, ..)| node.as_str())
        .collect();
    assert_eq!(started, ["qubit_01_spectroscopy", "resonator_spectroscopy"]);
    let missing = CString::new("no_such_node").unwrap();
    // SAFETY: the session is open, and each array holds as many strings as its count; none is asked of null.
    let statuses = unsafe {
        [
            rfq_tuner_run_nodes(
                session,
                [missing.as_ptr()].as_ptr(),
                1,
                None,
                ptr::null_mut(),
            ),
            rfq_tuner_run_nodes(session, ptr::null(), 0, None, ptr::null_mut()),
            rfq_tuner_run_nodes(session, ptr::null(), 1, None, ptr::null_mut()),
            rfq_tuner_run_nodes(session, [ptr::null()].as_ptr(), 1, None, ptr::null_mut()),
        ]
    };
    for status in statuses {
        assert_eq!(status, RfqTunerStatus::RFQ_TUNER_INVALID_INPUT);
    }
    // SAFETY: the session is open and not in use.
    unsafe { rfq_tuner_close(session) };
}

#[test]
fn a_stop_while_no_tune_runs_does_nothing() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let session = documents.open();
    let target = CString::new("resonator_spectroscopy").unwrap();

    // SAFETY: the session is open; a stop may be asked for at any time.
    unsafe { rfq_tuner_stop(session) };
    // SAFETY: the session is open, `target` a string, and no progress is asked for.
    let status = unsafe { rfq_tuner_tune(session, target.as_ptr(), None, ptr::null_mut()) };

    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    // SAFETY: the session is open and not in use.
    unsafe { rfq_tuner_close(session) };
}

/// What a progress callback that calls back into its session got: the status of each call.
struct Reentry {
    session: *const RfqTunerSession,
    statuses: Vec<RfqTunerStatus>,
}

/// Asks for the device state and a stop from within a tune's progress.
unsafe extern "C" fn call_back(_event: *const RfqTunerEvent, context: *mut c_void) {
    // SAFETY: `context` is the `Reentry` the test passed.
    let reentry = unsafe { &mut *(context as *mut Reentry) };
    let mut state = ptr::dangling_mut();
    // SAFETY: the session is open, and `state` can be written to.
    let status = unsafe { rfq_tuner_get_device_state(reentry.session, &mut state) };
    reentry.statuses.push(status);
    assert!(state.is_null());
    // SAFETY: the session is open; a stop may be asked for from a progress callback.
    unsafe { rfq_tuner_stop(reentry.session) };
}

#[test]
fn a_progress_callback_that_calls_its_session_is_refused_and_may_stop_it() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let session = documents.open();
    let target = CString::new("rabi_oscillations").unwrap();
    let mut reentry = Reentry {
        session,
        statuses: Vec::new(),
    };

    // SAFETY: the session is open, and `reentry` outlives the call.
    let status = unsafe {
        rfq_tuner_tune(
            session,
            target.as_ptr(),
            Some(call_back),
            &mut reentry as *mut Reentry as *mut c_void,
        )
    };

    assert_eq!(
        status,
        RfqTunerStatus::RFQ_TUNER_STOPPED,
        "{}",
        get_message()
    );
    assert_eq!(
        reentry.statuses,
        [RfqTunerStatus::RFQ_TUNER_INVALID_INPUT; 2]
    );
    get_device_state(session);
    // SAFETY: the session is open and not in use.
    unsafe { rfq_tuner_close(session) };
}

/// What a tune's progress and another thread tell each other.
struct Handshake {
    started: mpsc::Sender<()>,
    stopped: mpsc::Receiver<()>,
}

/// Tells the other thread the first node started, and waits until it has asked for a stop.
unsafe extern "C" fn wait_for_stop(event: *const RfqTunerEvent, context: *mut c_void) {
    // SAFETY: `context` is the `Handshake` the test passed, and `event` is valid during the call.
    let (handshake, event) = unsafe { (&*(context as *const Handshake), &*event) };
    if event.kind == RfqTunerEventKind::RFQ_TUNER_STARTED {
        handshake.started.send(()).unwrap();
        handshake.stopped.recv().unwrap();
    }
}

#[test]
fn a_stop_from_another_thread_ends_a_tune_after_the_node_in_hand() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    // A pointer is not `Send`; its address is.
    let session = documents.open() as usize;
    let (started, on_started) = mpsc::channel();
    let (stop, stopped) = mpsc::channel();

    let tune = thread::spawn(move || {
        let handshake = Handshake { started, stopped };
        let target = CString::new("rabi_oscillations").unwrap();
        let context = &handshake as *const Handshake as *mut c_void;
        // SAFETY: the session is open, and `handshake` outlives the call.
        let status = unsafe {
            rfq_tuner_tune(
                session as *const RfqTunerSession,
                target.as_ptr(),
                Some(wait_for_stop),
                context,
            )
        };
        (status, get_message())
    });
    on_started.recv().unwrap();
    // SAFETY: the session is open; a stop may be asked for from any thread while a tune runs.
    unsafe { rfq_tuner_stop(session as *const RfqTunerSession) };
    stop.send(()).unwrap();
    let (status, message) = tune.join().unwrap();

    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_STOPPED, "{message}");
    assert!(
        message.contains("before qubit_01_spectroscopy"),
        "{message}"
    );
    let state = get_device_state(session as *const RfqTunerSession);
    assert_eq!(
        state["cs"]["q06"],
        json!({"resonator_spectroscopy": "calibrated"})
    );
    // SAFETY: the session is open and not in use.
    unsafe { rfq_tuner_close(session as *mut RfqTunerSession) };
}

#[test]
fn a_run_node_gives_each_qubits_fits_or_its_failure_and_its_dataset() {
    let (_twin, address) = start_twin();
    let device = read("device_config.toml").replace(
        "q06 = { VNA_frequency = 6.5006e9 }",
        "q06 = { VNA_frequency = 6.52e9 }",
    );
    let documents = Documents::with_device(&["q06", "q07"], &address, &device);
    let session = documents.open();
    let node = CString::new("resonator_spectroscopy").unwrap();
    let mut run = ptr::dangling_mut();

    // SAFETY: the session is open, `node` a string, and `run` can be written to.
    let status = unsafe { rfq_tuner_run_node(session, node.as_ptr(), &mut run) };

    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    let (name, outcomes) = get_run(run);
    assert_eq!(name, "resonator_spectroscopy");
    let (status, message) = outcomes["q06"].as_ref().unwrap_err();
    assert_eq!(
        *status,
        RfqTunerStatus::RFQ_TUNER_ANALYSIS_FAILED,
        "{message}"
    );
    assert!(
        outcomes["q07"].as_ref().unwrap()["frequency"].0 > 6e9,
        "{outcomes:?}"
    );
    let mut dataset = ptr::null();
    // SAFETY: `run` is live, and `dataset` can be written to.
    let status = unsafe { rfq_tuner_run_get_dataset(run, &mut dataset) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
    let dataset = get_dataset(dataset);
    let (axes, real, imaginary) = &dataset.variables["yq07"];
    let points = dataset.axes[&axes[0]].len();
    assert!(points > 1);
    assert_eq!(
        (real.len(), imaginary.as_ref().unwrap().len()),
        (points, points)
    );
    let mut outcome = RfqTunerOutcome {
        element: ptr::null(),
        status: RfqTunerStatus::RFQ_TUNER_OK,
        message: ptr::null(),
        fits: ptr::null(),
    };
    // SAFETY: `run` is live, and `outcome` can be written to.
    let status = unsafe { rfq_tuner_run_get(run, 2, &mut outcome) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_INVALID_INPUT);
    // SAFETY: each is live, not in use, and freed once.
    unsafe {
        rfq_tuner_run_free(run);
        rfq_tuner_close(session);
    }
}

#[test]
fn a_recorded_dataset_is_read_as_arrays_and_analysed_with_no_instrument() {
    let path = CString::new(get_recorded_folder().to_str().unwrap()).unwrap();
    let mut dataset = ptr::dangling_mut();

    // SAFETY: `path` is a zero-terminated string, and `dataset` can be written to.
    let status = unsafe { rfq_tuner_dataset_read(path.as_ptr(), &mut dataset) };

    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    let values = get_dataset(dataset);
    assert!(!values.variables.is_empty());
    assert!(values.attributes.is_object());
    for (axes, real, _) in values.variables.values() {
        let points: usize = axes.iter().map(|axis| values.axes[axis].len()).product();
        assert_eq!(real.len(), points);
    }
    let [node, element] = ["resonator_spectroscopy", "q06"].map(|text| CString::new(text).unwrap());
    let mut fits = ptr::dangling_mut();
    // SAFETY: each is a zero-terminated string or a live dataset, and `fits` can be written to.
    let status = unsafe { rfq_tuner_analyse(node.as_ptr(), dataset, element.as_ptr(), &mut fits) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    assert!(get_fits(fits)["frequency"].0 > 6e9);
    // SAFETY: each is live and freed once.
    unsafe {
        rfq_tuner_fits_free(fits);
        rfq_tuner_dataset_free(dataset);
    }
}

#[test]
fn a_number_that_is_not_finite_crosses_as_it_is() {
    use rfqontrol_tuner::fit::{Axis, Dataset, Values, Variable, dataset};
    let folder = tempfile::tempdir().unwrap();
    let recorded = Dataset {
        axes: [(
            "points".to_string(),
            Axis {
                values: vec![0.0, 1.0, 2.0, 3.0],
                ..Axis::default()
            },
        )]
        .into(),
        variables: [(
            "yq06".to_string(),
            Variable {
                axes: vec!["points".into()],
                values: Values::Real(vec![f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.5]),
                attributes: Default::default(),
            },
        )]
        .into(),
        ..Dataset::default()
    };
    dataset::write(&recorded, folder.path()).unwrap();
    let path = CString::new(folder.path().to_str().unwrap()).unwrap();
    let mut dataset = ptr::dangling_mut();

    // SAFETY: `path` is a zero-terminated string, and `dataset` can be written to.
    let status = unsafe { rfq_tuner_dataset_read(path.as_ptr(), &mut dataset) };

    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    let (_, real, imaginary) = &get_dataset(dataset).variables["yq06"];
    assert!(real[0].is_nan());
    assert_eq!(real[1..], [f64::INFINITY, f64::NEG_INFINITY, 1.5]);
    assert!(imaginary.is_none());
    // SAFETY: `dataset` is live and freed once.
    unsafe { rfq_tuner_dataset_free(dataset) };
}

#[test]
fn a_document_is_checked_as_it_is_read_and_written_back_as_json() {
    let device = read_document(
        rfq_tuner_device_config_read,
        &read("device_config.toml"),
        RfqFormat::RFQ_FORMAT_TOML,
    );
    let mut text = ptr::null_mut();
    // SAFETY: `device` is live, and `text` can be written to.
    let status = unsafe { rfq_tuner_device_config_to_json(device, &mut text) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
    let json = take(text);
    let again = read_document(
        rfq_tuner_device_config_read,
        &json,
        RfqFormat::RFQ_FORMAT_JSON,
    );
    // SAFETY: each is live, and freed once.
    unsafe {
        rfq_tuner_device_config_free(device);
        rfq_tuner_device_config_free(again);
    }
    let spi = read_document(
        rfq_tuner_spi_config_read,
        &read("spi_config.toml"),
        RfqFormat::RFQ_FORMAT_TOML,
    );
    // SAFETY: `spi` is live, and `text` can be written to.
    let status = unsafe { rfq_tuner_spi_config_to_json(spi, &mut text) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
    let written: Value = serde_json::from_str(&take(text)).unwrap();
    assert_eq!(written["q06_q07"]["ramp_rate"], json!(10e-3), "{written}");
    // SAFETY: `spi` is live, and freed once.
    unsafe { rfq_tuner_spi_config_free(spi) };

    let refused = [
        try_read(
            rfq_tuner_device_config_read,
            "[device.resonators]",
            RfqFormat::RFQ_FORMAT_TOML,
        )
        .err(),
        try_read(
            rfq_tuner_device_config_read,
            "device: {}",
            RfqFormat::RFQ_FORMAT_YAML,
        )
        .err(),
        try_read(
            rfq_tuner_node_config_read,
            "t1 = 5",
            RfqFormat::RFQ_FORMAT_TOML,
        )
        .err(),
        try_read(
            rfq_tuner_spi_config_read,
            "[c]\nspi_module_number = 16\ndac_name = \"dac0\"",
            RfqFormat::RFQ_FORMAT_TOML,
        )
        .err(),
        try_read(
            rfq_tuner_hardware_config_read,
            "{}",
            RfqFormat::RFQ_FORMAT_TOML,
        )
        .err(),
        try_read(
            rfq_tuner_hardware_config_read,
            "{\"bad\": 1}",
            RfqFormat::RFQ_FORMAT_JSON,
        )
        .err(),
        try_read(
            rfq_tuner_device_state_read,
            "{\"cs\": {\"q0\": {\"t1\": \"done\"}}}",
            RfqFormat::RFQ_FORMAT_JSON,
        )
        .err(),
    ];
    for refused in refused {
        let (status, message) = refused.expect("the document is refused");
        assert_eq!(status, RfqTunerStatus::RFQ_TUNER_INVALID_INPUT, "{message}");
    }
}

#[test]
fn a_session_is_opened_with_each_field_of_its_configuration() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let folder = tempfile::tempdir().unwrap();
    let output = CString::new(folder.path().join("run").to_str().unwrap()).unwrap();
    let start = read_document(
        rfq_tuner_device_state_read,
        r#"{"transmons": {"q06": {"rxy": {"amp180": 0.25}}}}"#,
        RfqFormat::RFQ_FORMAT_JSON,
    );
    let names = ["t1", "rabi_oscillations"].map(|name| CString::new(name).unwrap());
    let after = [names[1].as_ptr()];
    let depends_on = [RfqTunerDependency {
        node: names[0].as_ptr(),
        nodes: after.as_ptr(),
        node_count: 1,
    }];
    let config = RfqTunerSessionConfig {
        start,
        output: output.as_ptr(),
        timeout_ms: 5_000,
        depends_on: depends_on.as_ptr(),
        depends_on_count: 1,
        ..documents.get_config()
    };

    let session = try_open(&config).unwrap_or_else(|(_, message)| panic!("{message}"));
    // SAFETY: `start` is live, and freed once: the session holds a copy.
    unsafe { rfq_tuner_device_state_free(start) };

    assert_eq!(
        get_device_state(session)["transmons"]["q06"]["rxy"]["amp180"],
        json!(0.25)
    );
    assert!(folder.path().join("run/results.json").exists());
    // SAFETY: the session is open and not in use.
    unsafe { rfq_tuner_close(session) };
}

#[test]
fn a_configuration_that_cannot_be_used_is_refused() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let empty = CString::new("").unwrap();
    let twice = [documents.clusters[0], documents.clusters[0]];
    let spi = read_document(
        rfq_tuner_spi_config_read,
        &read("spi_config.toml"),
        RfqFormat::RFQ_FORMAT_TOML,
    );
    let configs = [
        RfqTunerSessionConfig {
            device_config: ptr::null(),
            ..documents.get_config()
        },
        RfqTunerSessionConfig {
            hardware_config: ptr::null(),
            ..documents.get_config()
        },
        RfqTunerSessionConfig {
            qubit_count: 0,
            ..documents.get_config()
        },
        RfqTunerSessionConfig {
            qubits: ptr::null(),
            ..documents.get_config()
        },
        RfqTunerSessionConfig {
            cluster_count: 0,
            ..documents.get_config()
        },
        RfqTunerSessionConfig {
            clusters: twice.as_ptr(),
            cluster_count: 2,
            ..documents.get_config()
        },
        RfqTunerSessionConfig {
            output: empty.as_ptr(),
            ..documents.get_config()
        },
        RfqTunerSessionConfig {
            spi_config: spi,
            ..documents.get_config()
        },
    ];
    for config in configs {
        let (status, message) = try_open(&config).expect_err("the configuration is refused");
        assert_eq!(status, RfqTunerStatus::RFQ_TUNER_INVALID_INPUT, "{message}");
    }
    // SAFETY: `spi` is live and freed once.
    unsafe { rfq_tuner_spi_config_free(spi) };
}

#[cfg(feature = "twin")]
#[test]
fn a_twin_started_through_the_abi_is_tuned() {
    let chip = read_document(
        rfq_tuner_twin_chip_read,
        &read("chip.toml"),
        RfqFormat::RFQ_FORMAT_TOML,
    );
    let wiring = read_document(
        rfq_tuner_twin_wiring_read,
        &read("wiring.toml"),
        RfqFormat::RFQ_FORMAT_TOML,
    );
    let cluster = CString::new(CLUSTER).unwrap();
    let seed = 7u64;
    let options = RfqTunerTwinOptions {
        cluster: cluster.as_ptr(),
        port: 0,
        seed: &seed,
        modules: ptr::null(),
        module_count: 0,
        idn: ptr::null(),
    };
    let mut twin = ptr::dangling_mut();
    // SAFETY: each is a live handle or options, and `twin` can be written to.
    let status = unsafe { rfq_tuner_twin_start(chip, wiring, &options, &mut twin) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    // SAFETY: each is live and freed once: the twin holds copies.
    unsafe {
        rfq_tuner_twin_chip_free(chip);
        rfq_tuner_twin_wiring_free(wiring);
    }
    let (mut address, mut count) = (ptr::null(), 0);
    let mut rack = RfqTunerRack {
        name: ptr::null(),
        port: ptr::null(),
    };
    // SAFETY: the twin runs, and the outputs can be written to.
    unsafe {
        assert_eq!(
            rfq_tuner_twin_get_cluster_address(twin, &mut address),
            RfqTunerStatus::RFQ_TUNER_OK
        );
        assert_eq!(
            rfq_tuner_twin_get_rack_count(twin, &mut count),
            RfqTunerStatus::RFQ_TUNER_OK
        );
        assert_eq!(
            rfq_tuner_twin_get_rack(twin, 0, &mut rack),
            RfqTunerStatus::RFQ_TUNER_OK
        );
    }
    assert_eq!(count, 1);
    assert_eq!(borrow(rack.name), "spi");
    assert!(borrow(rack.port).starts_with("socket://"));
    let documents = Documents::new(&["q06"], &borrow(address));
    let session = documents.open();
    let node = CString::new("resonator_spectroscopy").unwrap();
    let mut run = ptr::dangling_mut();
    // SAFETY: the session is open, `node` a string, and `run` can be written to.
    let status = unsafe { rfq_tuner_run_node(session, node.as_ptr(), &mut run) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    assert!(get_run(run).1["q06"].is_ok());
    // SAFETY: each is open, running or live, not in use, and not used again.
    unsafe {
        rfq_tuner_run_free(run);
        rfq_tuner_close(session);
        rfq_tuner_twin_stop(twin);
        rfq_tuner_twin_stop(ptr::null_mut());
    }
}

#[cfg(feature = "twin")]
#[test]
fn a_twin_that_cannot_be_started_is_refused() {
    let chip = read_document(
        rfq_tuner_twin_chip_read,
        &read("chip.toml"),
        RfqFormat::RFQ_FORMAT_TOML,
    );
    let wiring = read_document(
        rfq_tuner_twin_wiring_read,
        &read("wiring.toml"),
        RfqFormat::RFQ_FORMAT_TOML,
    );
    let modules = [RfqTunerModule {
        slot: 2,
        module_type: RfqTunerModuleType::RFQ_TUNER_QTM,
    }; 2];
    let options = RfqTunerTwinOptions {
        cluster: ptr::null(),
        port: 0,
        seed: ptr::null(),
        modules: modules.as_ptr(),
        module_count: 2,
        idn: ptr::null(),
    };
    let mut twin = ptr::dangling_mut();
    // SAFETY: each is a live handle or options, and `twin` can be written to.
    let statuses = unsafe {
        [
            rfq_tuner_twin_start(chip, wiring, &options, &mut twin),
            rfq_tuner_twin_start(chip, ptr::null(), ptr::null(), &mut twin),
        ]
    };
    assert_eq!(statuses, [RfqTunerStatus::RFQ_TUNER_INVALID_INPUT; 2]);
    assert!(twin.is_null());
    assert!(
        try_read(
            rfq_tuner_twin_chip_read,
            "transmons = 5",
            RfqFormat::RFQ_FORMAT_TOML
        )
        .is_err()
    );
    // SAFETY: each is live and freed once.
    unsafe {
        rfq_tuner_twin_chip_free(chip);
        rfq_tuner_twin_wiring_free(wiring);
    }
}

#[test]
fn null_is_invalid_input_and_an_output_is_null_after_a_call_that_fails() {
    let mut session = ptr::dangling_mut();
    let mut dataset = ptr::dangling_mut();
    let mut fits = ptr::dangling_mut();
    let text = CString::new("t1").unwrap();
    let path = CString::new("/nonexistent").unwrap();
    // SAFETY: null and zero-terminated strings are what the functions take, and the outputs can be written to.
    let statuses = unsafe {
        [
            rfq_tuner_open(ptr::null(), &mut session),
            rfq_tuner_tune(ptr::null(), text.as_ptr(), None, ptr::null_mut()),
            rfq_tuner_get_device_state(ptr::null(), ptr::null_mut()),
            rfq_tuner_analyse(text.as_ptr(), ptr::null(), text.as_ptr(), &mut fits),
            rfq_tuner_run_get_count(ptr::null(), ptr::null_mut()),
        ]
    };

    for status in statuses {
        assert_eq!(status, RfqTunerStatus::RFQ_TUNER_INVALID_INPUT);
    }
    // SAFETY: `path` is a zero-terminated string, and `dataset` can be written to.
    let status = unsafe { rfq_tuner_dataset_read(path.as_ptr(), &mut dataset) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_IO_ERROR);
    assert!(session.is_null() && dataset.is_null() && fits.is_null());
    // SAFETY: null is ignored.
    unsafe {
        rfq_tuner_close(ptr::null_mut());
        rfq_tuner_stop(ptr::null());
        rfq_tuner_free_string(ptr::null_mut());
        rfq_tuner_run_free(ptr::null_mut());
        rfq_tuner_dataset_free(ptr::null_mut());
        rfq_tuner_device_config_free(ptr::null_mut());
    }
}

/// The shared library cargo built for this test: the newest of those it put in a folder the test's
/// executable is in, or in that folder's `build/rfqontrol-tuner-ffi/*/out`, where cargo builds a
/// package's libraries without copying them out.
fn get_library() -> PathBuf {
    let name = format!(
        "{}rfqontrol_tuner_ffi{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    );
    let executable = std::env::current_exe().unwrap();
    let mut candidates = Vec::new();
    for folder in executable.ancestors().skip(1) {
        candidates.push(folder.join(&name));
        if let Ok(builds) = fs::read_dir(folder.join("build/rfqontrol-tuner-ffi")) {
            candidates.extend(
                builds
                    .flatten()
                    .map(|build| build.path().join("out").join(&name)),
            );
        }
    }
    (candidates.into_iter())
        .filter_map(|path| Some((fs::metadata(&path).ok()?.modified().ok()?, path)))
        .max()
        .map(|(_, path)| path)
        .expect("cargo builds the shared library for the tests")
}

#[test]
fn a_c_program_tunes_a_qubit_on_the_twin() {
    let (_twin, address) = start_twin();
    let scratch = tempfile::tempdir().unwrap();
    let library = get_library();
    let libraries = library.parent().unwrap();
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let program = scratch.path().join("tune");

    let compiled = Command::new("cc")
        .arg(crate_dir.join("examples/tune.c"))
        .arg("-I")
        .arg(crate_dir.join("include"))
        .arg("-L")
        .arg(libraries)
        .arg("-lrfqontrol_tuner_ffi")
        .arg(format!("-Wl,-rpath,{}", libraries.display()))
        .arg("-o")
        .arg(&program)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let ran = Command::new(&program)
        .arg(get_chip_folder())
        .arg("q06")
        .arg(format!("{CLUSTER}={address}"))
        .arg("rabi_oscillations")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&ran.stdout);
    assert!(
        ran.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert!(stdout.contains("events 6"), "{stdout}");
    assert!(
        stdout.contains("rabi_oscillations q06 amp180 = "),
        "{stdout}"
    );
    assert!(
        stdout.contains("\"rabi_oscillations\":\"calibrated\""),
        "{stdout}"
    );
    assert!(stdout.contains("defcal x $0"), "{stdout}");
}
