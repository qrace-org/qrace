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

//! A session: opened, asked what it knows, and closed. `tune.rs` has what runs its nodes one after another.

use std::ffi::c_char;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use rfqontrol_tuner::{Error, Session, Stopper};

use crate::config::RfqTunerSessionConfig;
use crate::documents::RfqTunerDeviceState;
use crate::runs::RfqTunerRun;
use crate::{RfqTunerStatus, clear_output, free, get, get_text, put, run, set_text};

/// A calibration session: the device state, and the clusters it opened.
// `Arc`: a tune in hand holds it too, on a thread of its own.
pub struct RfqTunerSession(pub(crate) Arc<SharedSession>);

/// A session as its handle and the thread of its tune share it.
pub(crate) struct SharedSession {
    // `Mutex`: C may call from any thread, and this lets one at a time use the session.
    session: Mutex<Session>,
    pub(crate) stopper: Stopper,
    /// Whether a tune holds the session until its last event is taken, or it is freed.
    is_in_tune: AtomicBool,
}

impl SharedSession {
    /// The session, once no other call uses it. One a panic left part-way is still used, as its state is changed
    /// only once a node's run is whole.
    pub(crate) fn wait_for_session(&self) -> MutexGuard<'_, Session> {
        (self.session.lock()).unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Takes the session for a tune, or refuses if one has it.
    pub(crate) fn start_tune(&self) -> Result<(), Error> {
        if self.is_in_tune.swap(true, Ordering::SeqCst) {
            return Err(get_in_tune_error());
        }
        Ok(())
    }

    /// Lets calls have the session again.
    pub(crate) fn end_tune(&self) {
        self.is_in_tune.store(false, Ordering::SeqCst);
    }

    /// The session, for a call that is no tune's: one from another thread is waited for, and a tune in hand is
    /// not, as it goes on only when its next event is asked for.
    fn lock(&self) -> Result<MutexGuard<'_, Session>, Error> {
        if self.is_in_tune.load(Ordering::SeqCst) {
            return Err(get_in_tune_error());
        }
        Ok(self.wait_for_session())
    }
}

/// Opens a session, connecting to each cluster, and to the SPI rack with couplers. The configuration is copied.
/// The session is the caller's, to close with `rfq_tuner_close`.
///
/// # Safety
///
/// `config` is a live configuration, and `session` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_open(
    config: *const RfqTunerSessionConfig,
    session: *mut *mut RfqTunerSession,
) -> RfqTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(session, "session", || {
            let opened = Session::open(get(config, "config")?.0.clone())?;
            Ok(RfqTunerSession(Arc::new(SharedSession {
                stopper: opened.get_stopper(),
                session: Mutex::new(opened),
                is_in_tune: AtomicBool::new(false),
            })))
        })
    }
}

/// Closes a session and frees it. Null is ignored. A tune of it is stopped, as by `rfq_tuner_stop`, and its
/// connections last until the node in hand has run and the tune is freed.
///
/// # Safety
///
/// `session` is null, or a session `rfq_tuner_open` gave that is not yet closed and is not in use.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_close(session: *mut RfqTunerSession) {
    // SAFETY: as the caller guarantees.
    if let Some(session) = unsafe { session.as_ref() } {
        session.0.stopper.stop();
    }
    // SAFETY: as the caller guarantees.
    unsafe { free(session) }
}

/// Runs one node for every qubit, or every coupler, calibrated or not, and gives its run: each element's
/// fits or failure, and its dataset. The run is the caller's, to free with `rfq_tuner_run_free`.
///
/// # Safety
///
/// `session` is an open session; `node` is a zero-terminated string; `run` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_run_node(
    session: *const RfqTunerSession,
    node: *const c_char,
    run: *mut *mut RfqTunerRun,
) -> RfqTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(run, "run", || {
            let session = get(session, "session")?;
            let node = get_text(node, "node")?;
            let ran = session.0.lock()?.run_node(node)?;
            RfqTunerRun::new(node, ran)
        })
    }
}

/// The device state: each element's values, and its status per node, which a later session may start from.
/// It is the caller's, to free with `rfq_tuner_device_state_free`.
///
/// # Safety
///
/// `session` is an open session; `state` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_get_device_state(
    session: *const RfqTunerSession,
    state: *mut *mut RfqTunerDeviceState,
) -> RfqTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(state, "state", || {
            let session = get(session, "session")?;
            Ok(RfqTunerDeviceState(session.0.lock()?.get_state().clone()))
        })
    }
}

/// The device file of the device as calibrated: OpenPulse that a program includes as `device.inc` to
/// run the calibrated gates through rfqontrol. The text is the caller's, to free with
/// `rfq_tuner_free_string`.
///
/// # Safety
///
/// `session` is an open session; `openpulse` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_get_device_file(
    session: *const RfqTunerSession,
    openpulse: *mut *mut c_char,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: the caller guarantees `openpulse` is null or can be written to.
        unsafe { clear_output(openpulse, "openpulse") }?;
        // SAFETY: the caller guarantees `session` is null or an open session.
        let session = unsafe { get(session, "session") }?;
        let text = session.0.lock()?.get_device_file()?;
        // SAFETY: the caller guarantees `openpulse` is null or can be written to.
        unsafe { set_text(openpulse, "openpulse", &text) }
    })
}

/// Asks the session's tune to stop before its next node, and a coupler node, of a tune or of
/// `rfq_tuner_run_node`, before its next current: the call that runs it then returns `RFQ_TUNER_STOPPED`, and the
/// couplers' currents are put back. It may be called from any thread. While neither runs, it does nothing. Null is
/// ignored.
///
/// # Safety
///
/// `session` is null or an open session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_stop(session: *const RfqTunerSession) {
    // SAFETY: the caller guarantees `session` is null or an open session.
    if let Ok(session) = unsafe { get(session, "session") } {
        session.0.stopper.stop();
    }
}

fn get_in_tune_error() -> Error {
    Error::invalid_input(
        "the session is in a tune: take the tune's events to the last, or free it, before another call",
    )
}
