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

//! Tuning a session, and what its events tell.

use std::ffi::{CString, c_char};
use std::ptr;

use crate::utils::{
    Documents, advance, finish, get_device_state, get_message, start_tune, start_twin, take,
};
use qrace_tuner_ffi::*;
use serde_json::json;

#[test]
fn a_tune_tells_each_node_as_it_starts_and_ends_and_gives_the_state_and_the_device_file() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06", "q07"], &address);
    let session = documents.open();

    let (events, ended) = finish(start_tune(session, "rabi_oscillations"));

    assert_eq!(ended, Ok(()), "{}", get_message());
    use QraceTunerEventKind::{QRACE_TUNER_FINISHED, QRACE_TUNER_STARTED};
    let names: Vec<(QraceTunerEventKind, &str)> = events
        .iter()
        .map(|(kind, node, ..)| (*kind, node.as_str()))
        .collect();
    assert_eq!(
        names,
        [
            (QRACE_TUNER_STARTED, "resonator_spectroscopy"),
            (QRACE_TUNER_FINISHED, "resonator_spectroscopy"),
            (QRACE_TUNER_STARTED, "qubit_01_spectroscopy"),
            (QRACE_TUNER_FINISHED, "qubit_01_spectroscopy"),
            (QRACE_TUNER_STARTED, "rabi_oscillations"),
            (QRACE_TUNER_FINISHED, "rabi_oscillations"),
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
    let status = unsafe { qrace_tuner_get_device_file(session, &mut text) };
    assert_eq!(status, QraceTunerStatus::QRACE_TUNER_OK);
    assert!(take(text).contains("defcal x $1"));
    // SAFETY: the session is open and not in use.
    unsafe { qrace_tuner_close(session) };
}

#[test]
fn nodes_started_by_name_run_in_their_order() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let session = documents.open();
    let names =
        ["qubit_01_spectroscopy", "resonator_spectroscopy"].map(|name| CString::new(name).unwrap());
    let nodes = names.each_ref().map(|name| name.as_ptr());
    let mut tune = ptr::dangling_mut();

    // SAFETY: the session is open, `nodes` two strings, and `tune` can be written to.
    let status =
        unsafe { qrace_tuner_start_nodes(session, nodes.as_ptr(), nodes.len(), &mut tune) };

    assert_eq!(
        status,
        QraceTunerStatus::QRACE_TUNER_OK,
        "{}",
        get_message()
    );
    let (events, ended) = finish(tune);
    assert_eq!(ended, Ok(()), "{}", get_message());
    let started: Vec<&str> = (events.iter())
        .filter(|(kind, ..)| *kind == QraceTunerEventKind::QRACE_TUNER_STARTED)
        .map(|(_, node, ..)| node.as_str())
        .collect();
    assert_eq!(started, ["qubit_01_spectroscopy", "resonator_spectroscopy"]);
    // SAFETY: the session is open and not in use.
    unsafe { qrace_tuner_close(session) };
}

#[test]
fn nodes_that_cannot_be_run_are_refused_as_they_are_started() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let session = documents.open();
    let missing = CString::new("no_such_node").unwrap();
    let null: *const c_char = ptr::null();
    let node_lists: [(*const *const c_char, usize); 4] = [
        (&missing.as_ptr(), 1),
        (ptr::null(), 0),
        (ptr::null(), 1),
        (&null, 1),
    ];

    for (nodes, count) in node_lists {
        let mut tune = ptr::dangling_mut();
        // SAFETY: the session is open, `nodes` is null or holds `count` strings or nulls, and `tune` can be
        // written to.
        let status = unsafe { qrace_tuner_start_nodes(session, nodes, count, &mut tune) };
        assert_eq!(status, QraceTunerStatus::QRACE_TUNER_INVALID_INPUT);
        assert!(tune.is_null());
    }

    // A tune that was refused does not hold the session.
    get_device_state(session);
    // SAFETY: the session is open and not in use.
    unsafe { qrace_tuner_close(session) };
}

#[test]
fn a_tune_past_its_last_event_has_none_and_lets_the_session_go() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let session = documents.open();
    let tune = start_tune(session, "resonator_spectroscopy");

    let steps: Vec<_> = (0..4).map(|_| advance(tune)).collect();

    assert_eq!(steps, [Ok(true), Ok(true), Ok(false), Ok(false)]);
    get_device_state(session);
    let mut run = ptr::dangling_mut();
    // SAFETY: `tune` is live, and `run` can be written to.
    let status = unsafe { qrace_tuner_tune_get_run(tune, &mut run) };
    assert_eq!(status, QraceTunerStatus::QRACE_TUNER_INVALID_INPUT);
    assert!(run.is_null());
    // SAFETY: each is live, not in use, and freed once.
    unsafe {
        qrace_tuner_tune_free(tune);
        qrace_tuner_close(session);
    }
}
