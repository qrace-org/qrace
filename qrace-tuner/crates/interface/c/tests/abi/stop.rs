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

//! Stopping a tune, and calls a session refuses while one is in it.

use std::ffi::CString;
use std::{ptr, thread};

use crate::utils::{
    Documents, advance, finish, get_device_state, get_message, start_tune, start_twin,
};
use qrace_tuner_ffi::*;
use serde_json::json;

#[test]
fn a_stop_while_no_tune_runs_does_nothing() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let session = documents.open();

    // SAFETY: the session is open; a stop may be asked for at any time.
    unsafe { qrace_tuner_stop(session) };
    let (events, ended) = finish(start_tune(session, "resonator_spectroscopy"));

    assert_eq!(ended, Ok(()), "{}", get_message());
    assert_eq!(events.len(), 2);
    // SAFETY: the session is open and not in use.
    unsafe { qrace_tuner_close(session) };
}

#[test]
fn other_calls_to_a_session_in_a_tune_are_refused_until_the_tune_is_freed() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let session = documents.open();
    let tune = start_tune(session, "rabi_oscillations");
    assert_eq!(advance(tune), Ok(true));
    let node = CString::new("t1").unwrap();
    let (mut state, mut run, mut second) = (
        ptr::dangling_mut(),
        ptr::dangling_mut(),
        ptr::dangling_mut(),
    );

    // SAFETY: the session is open, `node` a string, and the outputs can be written to.
    let statuses = unsafe {
        [
            qrace_tuner_get_device_state(session, &mut state),
            qrace_tuner_run_node(session, node.as_ptr(), &mut run),
            qrace_tuner_start_tune(session, node.as_ptr(), &mut second),
        ]
    };

    assert_eq!(statuses, [QraceTunerStatus::QRACE_TUNER_INVALID_INPUT; 3]);
    assert!(state.is_null() && run.is_null() && second.is_null());
    // SAFETY: `tune` is live and freed once.
    unsafe { qrace_tuner_tune_free(tune) };
    // The node in hand is run to its end, and none after it.
    assert_eq!(
        get_device_state(session)["cs"]["q06"],
        json!({"resonator_spectroscopy": "calibrated"})
    );
    // SAFETY: the session is open and not in use.
    unsafe { qrace_tuner_close(session) };
}

#[test]
fn a_tune_that_is_ended_has_run_its_node_in_hand_and_no_other() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let session = documents.open();
    let tune = start_tune(session, "rabi_oscillations");
    assert_eq!(advance(tune), Ok(true));

    // SAFETY: `tune` is live, and may be ended twice; null is refused.
    let statuses = unsafe {
        [
            qrace_tuner_tune_end(tune),
            qrace_tuner_tune_end(tune),
            qrace_tuner_tune_end(ptr::null_mut()),
        ]
    };

    assert_eq!(
        statuses,
        [
            QraceTunerStatus::QRACE_TUNER_OK,
            QraceTunerStatus::QRACE_TUNER_OK,
            QraceTunerStatus::QRACE_TUNER_INVALID_INPUT
        ]
    );
    // The session takes calls while the tune still lives, and the tune has no event left.
    assert_eq!(
        get_device_state(session)["cs"]["q06"],
        json!({"resonator_spectroscopy": "calibrated"})
    );
    assert_eq!(advance(tune), Ok(false));
    // SAFETY: both are live, not in use, and freed once.
    unsafe {
        qrace_tuner_tune_free(tune);
        qrace_tuner_close(session);
    }
}

#[test]
fn a_session_closed_in_a_tune_stops_the_tune() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let session = documents.open();
    let tune = start_tune(session, "rabi_oscillations");
    assert_eq!(advance(tune), Ok(true));

    // SAFETY: the session is open, and is not used again.
    unsafe { qrace_tuner_close(session) };

    let (events, ended) = finish(tune);
    assert_eq!(
        ended,
        Err(QraceTunerStatus::QRACE_TUNER_STOPPED),
        "{}",
        get_message()
    );
    assert_eq!(events.len(), 1);
}

#[test]
fn a_stop_from_another_thread_ends_a_tune_after_the_node_in_hand() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let session = documents.open();
    let tune = start_tune(session, "rabi_oscillations");
    assert_eq!(advance(tune), Ok(true));

    // A pointer is not `Send`; its address is.
    let address = session as usize;
    let stopping = thread::spawn(move || {
        // SAFETY: the session is open; a stop may be asked for from any thread while a tune runs.
        unsafe { qrace_tuner_stop(address as *const QraceTunerSession) }
    });
    stopping.join().unwrap();
    let (events, ended) = finish(tune);

    let message = get_message();
    assert_eq!(
        ended,
        Err(QraceTunerStatus::QRACE_TUNER_STOPPED),
        "{message}"
    );
    assert!(
        message.contains("before qubit_01_spectroscopy"),
        "{message}"
    );
    assert_eq!(events.len(), 1);
    let state = get_device_state(session);
    assert_eq!(
        state["cs"]["q06"],
        json!({"resonator_spectroscopy": "calibrated"})
    );
    // SAFETY: the session is open and not in use.
    unsafe { qrace_tuner_close(session) };
}
