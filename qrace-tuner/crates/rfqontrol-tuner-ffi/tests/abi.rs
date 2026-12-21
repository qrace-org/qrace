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

/// The twin of the two-transmon test chip, and a session's JSON for its qubits.
fn start_chip(qubits: &[&str]) -> (Emulators, String) {
    let folder = get_chip_folder();
    let read = |file: &str| fs::read_to_string(folder.join(file)).unwrap();
    let options = Options {
        cluster: CLUSTER.into(),
        ..Options::default()
    };
    let twin = Twin::start_from_text(&read("chip.toml"), &read("wiring.toml"), &options).unwrap();
    let (address, _) = twin.get_addresses();
    let hardware: Value = serde_json::from_str(&read("hardware.json")).unwrap();
    let session = json!({
        "qubits": qubits,
        "device_config": read("device_config.toml"),
        "node_config": read("node_config.toml"),
        "hardware_config": hardware,
        "clusters": {CLUSTER: address},
    });
    (twin, session.to_string())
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

fn open(session_json: &str) -> *mut RfqTunerSession {
    let text = CString::new(session_json).unwrap();
    let mut session = ptr::null_mut();
    // SAFETY: `text` is a zero-terminated string, and `session` can be written to.
    let status = unsafe { rfq_tuner_open(text.as_ptr(), &mut session) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    session
}

unsafe extern "C" fn record(event: *const c_char, context: *mut c_void) {
    // SAFETY: `context` is the `Vec<Value>` the test passed, and `event` a zero-terminated string.
    let (events, event) = unsafe { (&mut *(context as *mut Vec<Value>), CStr::from_ptr(event)) };
    events.push(serde_json::from_str(event.to_str().unwrap()).unwrap());
}

#[test]
fn a_tune_tells_each_node_as_it_starts_and_ends_and_gives_the_results_and_the_device_file() {
    let (_twin, session_json) = start_chip(&["q06", "q07"]);
    let session = open(&session_json);
    let target = CString::new("rabi_oscillations").unwrap();
    let mut events: Vec<Value> = Vec::new();

    // SAFETY: the session is open, `target` a string, and `events` outlives the call.
    let status = unsafe {
        rfq_tuner_tune(
            session,
            target.as_ptr(),
            Some(record),
            &mut events as *mut Vec<Value> as *mut c_void,
        )
    };

    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    let names: Vec<(&str, &str)> = (events.iter())
        .map(|event| {
            (
                event["event"].as_str().unwrap(),
                event["node"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        names,
        [
            ("started", "resonator_spectroscopy"),
            ("finished", "resonator_spectroscopy"),
            ("started", "qubit_01_spectroscopy"),
            ("finished", "qubit_01_spectroscopy"),
            ("started", "rabi_oscillations"),
            ("finished", "rabi_oscillations"),
        ]
    );
    assert_eq!(events[0]["elements"], json!(["q06", "q07"]));
    assert!(
        events[5]["fits"]["q07"]["fits"]["amp180"]["value"].is_number(),
        "{}",
        events[5]
    );
    let mut text = ptr::null_mut();
    // SAFETY: the session is open, and `text` can be written to.
    let status = unsafe { rfq_tuner_get_results(session, &mut text) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
    let results: Value = serde_json::from_str(&take(text)).unwrap();
    assert_eq!(
        results["cs"]["q06"]["rabi_oscillations"],
        json!("calibrated")
    );
    // SAFETY: as above.
    let status = unsafe { rfq_tuner_get_device_file(session, &mut text) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
    assert!(take(text).contains("defcal x $1"));
    // SAFETY: the session is open and not in use.
    unsafe { rfq_tuner_close(session) };
}

/// `rfq_tuner_run_nodes` runs the nodes named, in their order, telling each as `rfq_tuner_tune` does; names
/// that are not a JSON array of strings, or not nodes, are `InvalidInput`.
#[test]
fn run_nodes_runs_the_nodes_named_in_their_order() {
    let (_twin, session_json) = start_chip(&["q06"]);
    let session = open(&session_json);
    let nodes = CString::new(r#"["qubit_01_spectroscopy", "resonator_spectroscopy"]"#).unwrap();
    let mut events: Vec<Value> = Vec::new();

    // SAFETY: the session is open, `nodes` a string, and `events` outlives the call.
    let status = unsafe {
        rfq_tuner_run_nodes(
            session,
            nodes.as_ptr(),
            Some(record),
            &mut events as *mut Vec<Value> as *mut c_void,
        )
    };

    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    let started: Vec<&str> = (events.iter())
        .filter(|event| event["event"] == "started")
        .map(|event| event["node"].as_str().unwrap())
        .collect();
    assert_eq!(started, ["qubit_01_spectroscopy", "resonator_spectroscopy"]);
    for nodes in [
        r#""resonator_spectroscopy""#,
        r#"["no_such_node"]"#,
        "[",
        "[]",
    ] {
        let nodes = CString::new(nodes).unwrap();
        // SAFETY: the session is open, `nodes` a string, and no progress is asked for.
        let status = unsafe { rfq_tuner_run_nodes(session, nodes.as_ptr(), None, ptr::null_mut()) };
        assert_eq!(status, RfqTunerStatus::RFQ_TUNER_INVALID_INPUT, "{nodes:?}");
    }
    // SAFETY: the session is open and not in use.
    unsafe { rfq_tuner_close(session) };
}

#[test]
fn a_stop_while_no_tune_runs_does_nothing() {
    let (_twin, session_json) = start_chip(&["q06"]);
    let session = open(&session_json);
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

/// Asks for the results and a stop from within a tune's progress.
unsafe extern "C" fn call_back(_event: *const c_char, context: *mut c_void) {
    // SAFETY: `context` is the `Reentry` the test passed.
    let reentry = unsafe { &mut *(context as *mut Reentry) };
    let mut text = ptr::null_mut();
    // SAFETY: the session is open, and `text` can be written to.
    let status = unsafe { rfq_tuner_get_results(reentry.session, &mut text) };
    reentry.statuses.push(status);
    assert!(text.is_null());
    // SAFETY: the session is open; a stop may be asked for from a progress callback.
    unsafe { rfq_tuner_stop(reentry.session) };
}

#[test]
fn a_progress_callback_that_calls_its_session_is_refused_and_may_stop_it() {
    let (_twin, session_json) = start_chip(&["q06"]);
    let session = open(&session_json);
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
    let mut text = ptr::null_mut();
    // SAFETY: the session is open and the tune has returned.
    let status = unsafe { rfq_tuner_get_results(session, &mut text) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
    take(text);
    // SAFETY: the session is open and not in use.
    unsafe { rfq_tuner_close(session) };
}

#[test]
fn an_output_is_null_after_a_call_that_fails() {
    let bad = CString::new("{}").unwrap();
    let mut session = ptr::dangling_mut::<RfqTunerSession>();
    let mut text = ptr::dangling_mut::<c_char>();
    let [node, path, element] =
        ["t1", "/nonexistent", "q06"].map(|text| CString::new(text).unwrap());

    // SAFETY: the outputs can be written to; the library sets them before reading anything else.
    let statuses = unsafe {
        [
            rfq_tuner_open(bad.as_ptr(), &mut session),
            rfq_tuner_analyse(node.as_ptr(), path.as_ptr(), element.as_ptr(), &mut text),
        ]
    };

    assert!(
        statuses
            .iter()
            .all(|status| *status != RfqTunerStatus::RFQ_TUNER_OK)
    );
    assert!(session.is_null() && text.is_null());
}

/// What a tune's progress and another thread tell each other.
struct Handshake {
    started: mpsc::Sender<()>,
    stopped: mpsc::Receiver<()>,
}

/// Tells the other thread the first node started, and waits until it has asked for a stop.
unsafe extern "C" fn wait_for_stop(event: *const c_char, context: *mut c_void) {
    // SAFETY: `context` is the `Handshake` the test passed, and `event` a zero-terminated string.
    let (handshake, event) = unsafe { (&*(context as *const Handshake), CStr::from_ptr(event)) };
    if event.to_str().unwrap().contains("\"started\"") {
        handshake.started.send(()).unwrap();
        handshake.stopped.recv().unwrap();
    }
}

#[test]
fn a_stop_from_another_thread_ends_a_tune_after_the_node_in_hand() {
    let (_twin, session_json) = start_chip(&["q06"]);
    // A pointer is not `Send`; its address is.
    let session = open(&session_json) as usize;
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
    let mut text = ptr::null_mut();
    // SAFETY: the session is open, and `text` can be written to.
    let status = unsafe { rfq_tuner_get_results(session as *const RfqTunerSession, &mut text) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
    let results: Value = serde_json::from_str(&take(text)).unwrap();
    assert_eq!(
        results["cs"]["q06"],
        json!({"resonator_spectroscopy": "calibrated"})
    );
    // SAFETY: the session is open and not in use.
    unsafe { rfq_tuner_close(session as *mut RfqTunerSession) };
}

#[test]
fn a_run_node_gives_each_qubits_fits_or_its_failure() {
    let (_twin, session_json) = start_chip(&["q06", "q07"]);
    let mut session_value: Value = serde_json::from_str(&session_json).unwrap();
    let device = session_value["device_config"].as_str().unwrap().replace(
        "q06 = { VNA_frequency = 6.5006e9 }",
        "q06 = { VNA_frequency = 6.52e9 }",
    );
    session_value["device_config"] = json!(device);
    let session = open(&session_value.to_string());
    let node = CString::new("resonator_spectroscopy").unwrap();
    let mut text = ptr::null_mut();

    // SAFETY: the session is open, `node` a string, and `text` can be written to.
    let status = unsafe { rfq_tuner_run_node(session, node.as_ptr(), &mut text) };

    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    let fits: Value = serde_json::from_str(&take(text)).unwrap();
    assert_eq!(
        fits["q06"]["error"]["kind"],
        json!("AnalysisFailed"),
        "{fits}"
    );
    assert!(
        fits["q07"]["fits"]["frequency"]["value"].is_number(),
        "{fits}"
    );

    let mut text = ptr::null_mut();
    // SAFETY: the session is open, `node` a string, and `text` can be written to.
    let status = unsafe { rfq_tuner_get_dataset(session, node.as_ptr(), &mut text) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    let dataset: Value = serde_json::from_str(&take(text)).unwrap();
    let variable = &dataset["variables"]["yq07"];
    let axis = variable["axes"][0].as_str().unwrap();
    let points = dataset["axes"][axis]["values"].as_array().unwrap().len();
    assert!(points > 1, "{dataset}");
    assert_eq!(variable["real"].as_array().unwrap().len(), points);
    assert_eq!(variable["imag"].as_array().unwrap().len(), points);

    let other = CString::new("t1").unwrap();
    let mut text = ptr::null_mut();
    // SAFETY: the session is open, `other` a string, and `text` can be written to.
    let status = unsafe { rfq_tuner_get_dataset(session, other.as_ptr(), &mut text) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_INVALID_INPUT);
    assert!(text.is_null());
    assert!(
        get_message().contains("t1 has not run"),
        "{}",
        get_message()
    );
    // SAFETY: the session is open and not in use.
    unsafe { rfq_tuner_close(session) };
}

#[test]
fn a_recorded_dataset_is_read_as_json() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../rfqontrol-tuner/tests/data/resonator_spectroscopy/20240904-151511-375");
    let path = CString::new(folder.to_str().unwrap()).unwrap();
    let mut text = ptr::null_mut();

    // SAFETY: `path` is a zero-terminated string, and `text` can be written to.
    let status = unsafe { rfq_tuner_read_dataset(path.as_ptr(), &mut text) };

    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    let dataset: Value = serde_json::from_str(&take(text)).unwrap();
    let variables = dataset["variables"].as_object().unwrap();
    assert!(!variables.is_empty(), "{dataset}");
    for variable in variables.values() {
        let points: usize = (variable["axes"].as_array().unwrap().iter())
            .map(|axis| {
                dataset["axes"][axis.as_str().unwrap()]["values"]
                    .as_array()
                    .unwrap()
                    .len()
            })
            .product();
        assert_eq!(variable["real"].as_array().unwrap().len(), points);
    }
}

#[test]
fn a_number_that_is_not_finite_crosses_as_a_string() {
    use rfqontrol_tuner::fit::{Axis, Dataset, Values, Variable, dataset};
    let folder = tempfile::tempdir().unwrap();
    let values = vec![f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.5];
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
                values: Values::Real(values),
                attributes: Default::default(),
            },
        )]
        .into(),
        ..Dataset::default()
    };
    dataset::write(&recorded, folder.path()).unwrap();
    let path = CString::new(folder.path().to_str().unwrap()).unwrap();
    let mut text = ptr::null_mut();

    // SAFETY: `path` is a zero-terminated string, and `text` can be written to.
    let status = unsafe { rfq_tuner_read_dataset(path.as_ptr(), &mut text) };

    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    let dataset: Value = serde_json::from_str(&take(text)).unwrap();
    assert_eq!(
        dataset["variables"]["yq06"]["real"],
        json!(["NaN", "Infinity", "-Infinity", 1.5])
    );
    assert!(dataset["variables"]["yq06"].get("imag").is_none());
}

#[cfg(feature = "twin")]
#[test]
fn a_twin_started_through_the_abi_is_tuned() {
    let folder = get_chip_folder();
    let read = |file: &str| CString::new(fs::read_to_string(folder.join(file)).unwrap()).unwrap();
    let options = CString::new(json!({"cluster": CLUSTER}).to_string()).unwrap();
    let mut twin = ptr::null_mut();
    // SAFETY: each is a zero-terminated string, and `twin` can be written to.
    let status = unsafe {
        rfq_tuner_twin_start(
            read("chip.toml").as_ptr(),
            read("wiring.toml").as_ptr(),
            options.as_ptr(),
            &mut twin,
        )
    };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    let mut text = ptr::null_mut();
    // SAFETY: the twin runs, and `text` can be written to.
    let status = unsafe { rfq_tuner_twin_get_addresses(twin, &mut text) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    let addresses: Value = serde_json::from_str(&take(text)).unwrap();
    let hardware: Value =
        serde_json::from_str(&fs::read_to_string(folder.join("hardware.json")).unwrap()).unwrap();
    let session_json = json!({
        "qubits": ["q06"],
        "device_config": fs::read_to_string(folder.join("device_config.toml")).unwrap(),
        "node_config": fs::read_to_string(folder.join("node_config.toml")).unwrap(),
        "hardware_config": hardware,
        "clusters": {CLUSTER: addresses["cluster"]},
    });
    let session = open(&session_json.to_string());
    let node = CString::new("resonator_spectroscopy").unwrap();
    let mut text = ptr::null_mut();
    // SAFETY: the session is open, `node` a string, and `text` can be written to.
    let status = unsafe { rfq_tuner_run_node(session, node.as_ptr(), &mut text) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    let fits: Value = serde_json::from_str(&take(text)).unwrap();
    assert!(
        fits["q06"]["fits"]["frequency"]["value"].is_number(),
        "{fits}"
    );
    // SAFETY: each is open or running, not in use, and not used again.
    unsafe {
        rfq_tuner_close(session);
        rfq_tuner_twin_stop(twin);
    }
    // SAFETY: null is ignored.
    unsafe { rfq_tuner_twin_stop(ptr::null_mut()) };
}

#[test]
fn a_recorded_dataset_is_analysed_with_no_instrument() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../rfqontrol-tuner/tests/data/resonator_spectroscopy/20240904-151511-375");
    let [node, path, element] = ["resonator_spectroscopy", folder.to_str().unwrap(), "q06"]
        .map(|text| CString::new(text).unwrap());
    let mut text = ptr::null_mut();

    // SAFETY: each is a zero-terminated string, and `text` can be written to.
    let status =
        unsafe { rfq_tuner_analyse(node.as_ptr(), path.as_ptr(), element.as_ptr(), &mut text) };

    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK, "{}", get_message());
    let fits: Value = serde_json::from_str(&take(text)).unwrap();
    assert!(fits["frequency"]["value"].as_f64().unwrap() > 6e9, "{fits}");
}

#[test]
fn null_and_text_that_cannot_be_used_are_invalid_input() {
    let mut session = ptr::null_mut();
    let bad = CString::new("{\"qubits\": []}").unwrap();
    // SAFETY: null and zero-terminated strings are what the functions take.
    let statuses = unsafe {
        [
            rfq_tuner_open(ptr::null(), &mut session),
            rfq_tuner_open(bad.as_ptr(), ptr::null_mut()),
            rfq_tuner_open(bad.as_ptr(), &mut session),
            rfq_tuner_tune(ptr::null(), bad.as_ptr(), None, ptr::null_mut()),
            rfq_tuner_get_results(ptr::null(), ptr::null_mut()),
        ]
    };

    for status in statuses {
        assert_eq!(status, RfqTunerStatus::RFQ_TUNER_INVALID_INPUT);
    }
    assert!(session.is_null());
    // SAFETY: null is ignored.
    unsafe {
        rfq_tuner_close(ptr::null_mut());
        rfq_tuner_stop(ptr::null());
        rfq_tuner_free_string(ptr::null_mut());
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
    let (_twin, session_json) = start_chip(&["q06"]);
    let scratch = tempfile::tempdir().unwrap();
    let session_path = scratch.path().join("session.json");
    fs::write(&session_path, session_json).unwrap();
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
        .arg(&session_path)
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
        stdout.contains("\"rabi_oscillations\": \"calibrated\""),
        "{stdout}"
    );
    assert!(stdout.contains("defcal x $0"), "{stdout}");
}
