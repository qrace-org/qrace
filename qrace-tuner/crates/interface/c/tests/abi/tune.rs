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

//! Tuning a session, and what its progress is told.

use std::ffi::{CString, c_void};
use std::ptr;

use crate::utils::{Documents, Events, get_device_state, get_message, record, start_twin, take};
use rfqontrol_tuner_ffi::*;
use serde_json::json;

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
