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

//! Stopping a tune, and calls a session refuses while one is in it.

use std::ffi::{CString, c_void};
use std::sync::mpsc;
use std::{ptr, thread};

use crate::utils::{Documents, get_device_state, get_message, start_twin};
use rfqontrol_tuner_ffi::*;
use serde_json::json;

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
