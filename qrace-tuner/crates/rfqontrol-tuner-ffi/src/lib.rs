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
//! The C ABI of rfqontrol-tuner. Its rules are rfqontrol's: text and numbers cross, not structs; a
//! session is an opaque handle; every function returns a status, and the last error's message is read
//! apart; the library frees what it allocates; no panic crosses.

use std::cell::RefCell;
use std::ffi::{CStr, CString, c_char, c_void};
use std::ops::{Deref, DerefMut};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::ptr;
use std::sync::{Mutex, MutexGuard};
use std::thread::{self, ThreadId};

use rfqontrol_tuner::fit::dataset;
use rfqontrol_tuner::{
    Error, ErrorKind, Fits, NodeRun, Progress, Session, SessionConfig, Stopper, nodes,
};
use serde_json::{Value, json};

thread_local! {
    static LAST_ERROR_MESSAGE: RefCell<CString> = RefCell::new(CString::default());
}

/// What a function did: `RFQ_TUNER_OK`, or why it failed, which `rfq_tuner_last_error_message` says.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum RfqTunerStatus {
    RFQ_TUNER_OK = 0,
    /// An instrument could not be reached, or the connection broke.
    RFQ_TUNER_CONNECTION_ERROR = 1,
    /// An instrument did not answer in time.
    RFQ_TUNER_TIMEOUT = 2,
    /// An instrument answered with something its protocol does not allow.
    RFQ_TUNER_PROTOCOL_ERROR = 3,
    /// An instrument reported an error of its own.
    RFQ_TUNER_INSTRUMENT_ERROR = 4,
    /// An instrument, or something asked of it, is not supported.
    RFQ_TUNER_UNSUPPORTED = 5,
    /// The caller passed a value that cannot be used.
    RFQ_TUNER_INVALID_INPUT = 6,
    /// A fault in rfqontrol-tuner itself.
    RFQ_TUNER_INTERNAL_ERROR = 7,
    /// The caller stopped what was being done before it was done.
    RFQ_TUNER_STOPPED = 8,
    /// A file could not be read or written.
    RFQ_TUNER_IO_ERROR = 9,
    /// An analysis could not find what it looks for.
    RFQ_TUNER_ANALYSIS_FAILED = 10,
}

/// A calibration session: the device state, and the clusters it opened.
pub struct RfqTunerSession {
    session: Mutex<Session>,
    stopper: Stopper,
    /// The thread in a call on the session, so that a call it makes again, from a progress callback, is
    /// refused rather than waiting on itself.
    holder: Mutex<Option<ThreadId>>,
}

/// Told, with `context`, as each node of a tune starts and ends: `event` is JSON, valid during the call.
pub type RfqTunerProgress =
    Option<unsafe extern "C" fn(event: *const c_char, context: *mut c_void)>;

/// The reason the calling thread's last call failed. It is never null, and the library owns it: do not free
/// it. It is valid until the thread next calls the library, and a call that succeeds leaves it as it was.
#[unsafe(no_mangle)]
pub extern "C" fn rfq_tuner_last_error_message() -> *const c_char {
    LAST_ERROR_MESSAGE.with(|message| message.borrow().as_ptr())
}

/// Frees a string the library returned. Null is ignored.
///
/// # Safety
///
/// `text` is null, or a string an output of this library returned that is not yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_free_string(text: *mut c_char) {
    if text.is_null() {
        return;
    }
    // SAFETY: the caller guarantees `text` came from `CString::into_raw` in `set_text`.
    drop(unsafe { CString::from_raw(text) });
}

/// Opens a session from its JSON, connecting to each cluster: see `SessionConfig::from_json`. The session is
/// the caller's, to close with `rfq_tuner_close`.
///
/// # Safety
///
/// `session_json` is a zero-terminated string; `session` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_open(
    session_json: *const c_char,
    session: *mut *mut RfqTunerSession,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: the caller guarantees `session` is null or can be written to.
        unsafe { clear_output(session, "session") }?;
        // SAFETY: the caller guarantees `session_json` is null or a zero-terminated string.
        let config = SessionConfig::from_json(unsafe { get_text(session_json, "session_json") }?)?;
        let opened = Session::open(config)?;
        let stopper = opened.get_stopper();
        let handle = Box::new(RfqTunerSession {
            session: Mutex::new(opened),
            stopper,
            holder: Mutex::new(None),
        });
        // SAFETY: `session` is not null, and the caller guarantees it can be written to.
        unsafe { *session = Box::into_raw(handle) };
        Ok(())
    })
}

/// Closes a session and frees it. Null is ignored.
///
/// # Safety
///
/// `session` is null, or a session `rfq_tuner_open` gave that is not yet closed and is not in use.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_close(session: *mut RfqTunerSession) {
    if session.is_null() {
        return;
    }
    // SAFETY: the caller guarantees `session` came from `Box::into_raw` in `rfq_tuner_open`.
    let _ = catch_unwind(AssertUnwindSafe(|| drop(unsafe { Box::from_raw(session) })));
}

/// Runs `target` and the nodes it depends on, for each element not yet calibrated for them. `on_progress`,
/// if not null, is told with `context` as each node starts, `{"event": "started", "node", "elements"}`,
/// and ends, `{"event": "finished", "node", "fits"}`, on the calling thread.
///
/// # Safety
///
/// `session` is an open session; `target` is a zero-terminated string; `on_progress` is null or a
/// function that may be called with `context` while this call lasts.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_tune(
    session: *const RfqTunerSession,
    target: *const c_char,
    on_progress: RfqTunerProgress,
    context: *mut c_void,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: the caller guarantees `session` is null or an open session.
        let handle = unsafe { get_session(session) }?;
        // SAFETY: the caller guarantees `target` is null or a zero-terminated string.
        let target = unsafe { get_text(target, "target") }?;
        let mut session = lock(handle)?;
        session.tune_with(target, |progress| {
            let Some(on_progress) = on_progress else {
                return;
            };
            let event = match progress {
                Progress::Started { node, elements } => {
                    json!({"event": "started", "node": node, "elements": elements})
                }
                Progress::Finished { node, run } => {
                    json!({"event": "finished", "node": node, "fits": get_fits_json(run)})
                }
            };
            if let Ok(event) = CString::new(event.to_string()) {
                // SAFETY: the caller guarantees `on_progress` may be called with `context` during this call.
                unsafe { on_progress(event.as_ptr(), context) };
            }
        })?;
        Ok(())
    })
}

/// Runs one node for every qubit, or every coupler, calibrated or not, and gives each one's fits as JSON:
/// `{"q06": {"fits": {"frequency": {"value": 6.5e9, "error": null}}}}`, or `{"q06": {"error":
/// {"kind": "AnalysisFailed", "message": "..."}}}` for one that failed. A list is a fit `name[]`, its
/// length, and a fit `name[i]` of each item. The text is the caller's, to free with `rfq_tuner_free_string`.
///
/// # Safety
///
/// `session` is an open session; `node` is a zero-terminated string; `fits_json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_run_node(
    session: *const RfqTunerSession,
    node: *const c_char,
    fits_json: *mut *mut c_char,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: the caller guarantees `fits_json` is null or can be written to.
        unsafe { clear_output(fits_json, "fits_json") }?;
        // SAFETY: the caller guarantees `session` is null or an open session.
        let handle = unsafe { get_session(session) }?;
        // SAFETY: the caller guarantees `node` is null or a zero-terminated string.
        let node = unsafe { get_text(node, "node") }?;
        let run = lock(handle)?.run_node(node)?;
        // SAFETY: the caller guarantees `fits_json` is null or can be written to.
        unsafe { set_text(fits_json, "fits_json", &get_fits_json(&run).to_string()) }
    })
}

/// Analyses a recorded dataset, the folder at `dataset_path`, for one element, with no instrument, and
/// gives its fits as JSON: `{"frequency": {"value": 6.5e9, "error": null}}`. The text is the caller's, to
/// free with `rfq_tuner_free_string`.
///
/// # Safety
///
/// `node`, `dataset_path` and `element` are zero-terminated strings; `fits_json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_analyse(
    node: *const c_char,
    dataset_path: *const c_char,
    element: *const c_char,
    fits_json: *mut *mut c_char,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: the caller guarantees `fits_json` is null or can be written to.
        unsafe { clear_output(fits_json, "fits_json") }?;
        // SAFETY: the caller guarantees each is null or a zero-terminated string.
        let [node, path, element] = unsafe {
            [
                get_text(node, "node")?,
                get_text(dataset_path, "dataset_path")?,
                get_text(element, "element")?,
            ]
        };
        let fits = nodes::analyse(node, &dataset::read(Path::new(path))?, element)?;
        // SAFETY: the caller guarantees `fits_json` is null or can be written to.
        unsafe {
            set_text(
                fits_json,
                "fits_json",
                &serde_json::to_string(&fits).unwrap_or_default(),
            )
        }
    })
}

/// The device state as tergite-tuner's `results.json`. The text is the caller's, to free with
/// `rfq_tuner_free_string`.
///
/// # Safety
///
/// `session` is an open session; `json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_get_results(
    session: *const RfqTunerSession,
    json: *mut *mut c_char,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: the caller guarantees `json` is null or can be written to.
        unsafe { clear_output(json, "json") }?;
        // SAFETY: the caller guarantees `session` is null or an open session.
        let handle = unsafe { get_session(session) }?;
        let results = lock(handle)?.get_state().to_json();
        // SAFETY: the caller guarantees `json` is null or can be written to.
        unsafe { set_text(json, "json", &results) }
    })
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
        let handle = unsafe { get_session(session) }?;
        let text = lock(handle)?.get_device_file()?;
        // SAFETY: the caller guarantees `openpulse` is null or can be written to.
        unsafe { set_text(openpulse, "openpulse", &text) }
    })
}

/// Asks the session's tune to stop before its next node, and a coupler node, of a tune or of
/// `rfq_tuner_run_node`, before its next current: the call then returns `RFQ_TUNER_STOPPED`, and the
/// couplers' currents are put back. It may be called from any thread, and from a progress callback. While
/// neither runs, it does nothing. Null is ignored.
///
/// # Safety
///
/// `session` is null or an open session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_stop(session: *const RfqTunerSession) {
    // SAFETY: the caller guarantees `session` is null or an open session.
    if let Ok(handle) = unsafe { get_session(session) } {
        handle.stopper.stop();
    }
}

fn run(action: impl FnOnce() -> Result<(), Error>) -> RfqTunerStatus {
    match catch_unwind(AssertUnwindSafe(action)) {
        Ok(Ok(())) => RfqTunerStatus::RFQ_TUNER_OK,
        Ok(Err(error)) => {
            set_last_error_message(&error.to_string());
            get_status(error.kind)
        }
        Err(_) => {
            set_last_error_message("internal error: rfqontrol-tuner panicked; please report this");
            RfqTunerStatus::RFQ_TUNER_INTERNAL_ERROR
        }
    }
}

fn get_status(kind: ErrorKind) -> RfqTunerStatus {
    match kind {
        ErrorKind::Connection => RfqTunerStatus::RFQ_TUNER_CONNECTION_ERROR,
        ErrorKind::Timeout => RfqTunerStatus::RFQ_TUNER_TIMEOUT,
        ErrorKind::Protocol => RfqTunerStatus::RFQ_TUNER_PROTOCOL_ERROR,
        ErrorKind::Instrument => RfqTunerStatus::RFQ_TUNER_INSTRUMENT_ERROR,
        ErrorKind::Unsupported => RfqTunerStatus::RFQ_TUNER_UNSUPPORTED,
        ErrorKind::InvalidInput => RfqTunerStatus::RFQ_TUNER_INVALID_INPUT,
        ErrorKind::Stopped => RfqTunerStatus::RFQ_TUNER_STOPPED,
        ErrorKind::Io => RfqTunerStatus::RFQ_TUNER_IO_ERROR,
        ErrorKind::AnalysisFailed => RfqTunerStatus::RFQ_TUNER_ANALYSIS_FAILED,
        _ => RfqTunerStatus::RFQ_TUNER_INTERNAL_ERROR,
    }
}

fn set_last_error_message(message: &str) {
    // C strings end at the first zero byte, so a message cannot hold one.
    let message = CString::new(message.replace('\0', " ")).unwrap_or_default();
    LAST_ERROR_MESSAGE.with(|last| *last.borrow_mut() = message);
}

fn get_null_error(name: &str) -> Error {
    Error::invalid_input(format!("'{name}' is null"))
}

/// # Safety
///
/// `text` is null or a zero-terminated string that outlives `'a`.
unsafe fn get_text<'a>(text: *const c_char, name: &str) -> Result<&'a str, Error> {
    if text.is_null() {
        return Err(get_null_error(name));
    }
    // SAFETY: `text` is not null, and the caller guarantees it is a zero-terminated string.
    unsafe { CStr::from_ptr(text) }
        .to_str()
        .map_err(|_| Error::invalid_input(format!("'{name}' is not UTF-8 text")))
}

/// Sets `output` to null, so that it is null if the call fails.
///
/// # Safety
///
/// `output` is null or can be written to.
unsafe fn clear_output<T>(output: *mut *mut T, name: &str) -> Result<(), Error> {
    if output.is_null() {
        return Err(get_null_error(name));
    }
    // SAFETY: `output` is not null, and the caller guarantees it can be written to.
    unsafe { *output = ptr::null_mut() };
    Ok(())
}

/// # Safety
///
/// `output` is null or can be written to.
unsafe fn set_text(output: *mut *mut c_char, name: &str, text: &str) -> Result<(), Error> {
    if output.is_null() {
        return Err(get_null_error(name));
    }
    let text = CString::new(text)
        .map_err(|_| Error::new(ErrorKind::Protocol, "the result holds a zero byte"))?;
    // SAFETY: `output` is not null, and the caller guarantees it can be written to.
    unsafe { *output = text.into_raw() };
    Ok(())
}

/// # Safety
///
/// `session` is null or an open session that outlives `'a`.
unsafe fn get_session<'a>(session: *const RfqTunerSession) -> Result<&'a RfqTunerSession, Error> {
    // SAFETY: the caller guarantees `session` is null or an open session.
    unsafe { session.as_ref() }.ok_or_else(|| get_null_error("session"))
}

/// The session, for one call at a time: a call from another thread waits, and one from the thread in a
/// call, as from a progress callback, is refused. A session a panic left part-way is still used, as its
/// state is changed only once a node's run is whole.
fn lock(handle: &RfqTunerSession) -> Result<Held<'_>, Error> {
    let thread = thread::current().id();
    if *get_holder(handle) == Some(thread) {
        return Err(Error::invalid_input(
            "the session is in a call on this thread, such as a tune whose progress called back: \
             call it after the call returns",
        ));
    }
    let session = (handle.session.lock()).unwrap_or_else(|poisoned| poisoned.into_inner());
    *get_holder(handle) = Some(thread);
    Ok(Held { session, handle })
}

fn get_holder(handle: &RfqTunerSession) -> MutexGuard<'_, Option<ThreadId>> {
    (handle.holder.lock()).unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A session in a call, freed for the next when dropped.
struct Held<'a> {
    session: MutexGuard<'a, Session>,
    handle: &'a RfqTunerSession,
}

impl Deref for Held<'_> {
    type Target = Session;

    fn deref(&self) -> &Session {
        &self.session
    }
}

impl DerefMut for Held<'_> {
    fn deref_mut(&mut self) -> &mut Session {
        &mut self.session
    }
}

impl Drop for Held<'_> {
    fn drop(&mut self) {
        *get_holder(self.handle) = None;
    }
}

fn get_fits_json(run: &NodeRun) -> Value {
    let get = |fits: &Result<Fits, Error>| match fits {
        Ok(fits) => json!({"fits": fits}),
        Err(error) => {
            json!({"error": {"kind": format!("{:?}", error.kind), "message": error.message}})
        }
    };
    Value::Object(
        run.fits
            .iter()
            .map(|(qubit, fits)| (qubit.clone(), get(fits)))
            .collect(),
    )
}
