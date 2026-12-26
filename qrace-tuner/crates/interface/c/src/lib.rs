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

//! The C ABI of rfqontrol-tuner. Its rules are rfqontrol's: a configuration is a handle, read from text and
//! checked once; what a session is opened with is a struct of handles, names and numbers; what a node found
//! and measured is a handle read in place; every function returns a status, and the last error's message
//! is read apart; the library frees what it allocates; no panic crosses.

// Rust for a reader new to it: `unsafe` marks what the compiler cannot check, here the C caller's pointers,
// and each use says in a `SAFETY:` comment why it holds. `#[repr(C)]` lays a type out as C does, and
// `#[unsafe(no_mangle)]` keeps a function's name, so that C finds it.

mod documents;
mod runs;
#[cfg(feature = "twin")]
mod twin;

pub use documents::*;
pub use runs::*;
#[cfg(feature = "twin")]
pub use twin::*;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::{CStr, CString, c_char, c_void};
use std::ops::{Deref, DerefMut};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::thread::{self, ThreadId};
use std::time::Duration;
use std::{ptr, slice};

use rfqontrol_tuner::{Error, ErrorKind, Progress, Session, SessionConfig, Stopper};

// Each thread has its own last message. `RefCell` lets it be replaced through a shared reference, checking
// as it runs that no one is reading it then.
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
    // `Mutex`: C may call from any thread, and this lets one at a time use the session.
    session: Mutex<Session>,
    stopper: Stopper,
    /// The thread in a call on the session, so that a call it makes again, from a progress callback, is
    /// refused rather than waiting on itself.
    holder: Mutex<Option<ThreadId>>,
}

/// A cluster of the hardware configuration, by its name there, and its address, `HOST` or `HOST:PORT`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RfqTunerCluster {
    pub name: *const c_char,
    pub address: *const c_char,
}

/// The nodes a node runs after, in place of those it runs after in the graph.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RfqTunerDependency {
    pub node: *const c_char,
    pub nodes: *const *const c_char,
    pub node_count: usize,
}

/// What a session is opened with. A null pointer, with a count of 0, or a timeout of 0 leaves a field out;
/// `qubits`, `device_config`, `hardware_config` and `clusters` are needed. The handles are copied: they may
/// be freed once `rfq_tuner_open` returns.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RfqTunerSessionConfig {
    /// The qubits to tune, numbered from 0 in this order in the device file.
    pub qubits: *const *const c_char,
    pub qubit_count: usize,
    /// The couplers to tune, each of two of the qubits; with couplers, `spi_config` and `spi_port` are
    /// needed.
    pub couplers: *const *const c_char,
    pub coupler_count: usize,
    pub device_config: *const RfqTunerDeviceConfig,
    pub node_config: *const RfqTunerNodeConfig,
    pub hardware_config: *const RfqTunerHardwareConfig,
    /// The address of each cluster of the hardware configuration.
    pub clusters: *const RfqTunerCluster,
    pub cluster_count: usize,
    pub spi_config: *const RfqTunerSpiConfig,
    /// The SPI rack's serial port, or `socket://HOST:PORT`; given with `spi_config`.
    pub spi_port: *const c_char,
    /// An earlier run's device state, laid over the device configuration.
    pub start: *const RfqTunerDeviceState,
    /// The run's folder; nothing is written without one.
    pub output: *const c_char,
    /// How long a cluster may take to answer, and to run a program beyond how long it plays: 60,000 if 0.
    pub timeout_ms: u64,
    pub depends_on: *const RfqTunerDependency,
    pub depends_on_count: usize,
}

/// Whether a node of a tune is starting or has ended.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RfqTunerEventKind {
    RFQ_TUNER_STARTED = 0,
    RFQ_TUNER_FINISHED = 1,
}

/// A node of a tune starting, for its elements, or ending, with its run. Its pointers are valid during the
/// call it is passed to.
#[repr(C)]
#[derive(Debug)]
pub struct RfqTunerEvent {
    pub kind: RfqTunerEventKind,
    pub node: *const c_char,
    /// The qubits or couplers the node runs for, or ran for.
    pub elements: *const *const c_char,
    pub element_count: usize,
    /// What the node found and measured, once it has ended; null as it starts.
    pub run: *const RfqTunerRun,
}

/// Told, with `context`, as each node of a tune starts and ends.
pub type RfqTunerProgress =
    Option<unsafe extern "C" fn(event: *const RfqTunerEvent, context: *mut c_void)>;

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

/// Opens a session, connecting to each cluster, and to the SPI rack with couplers. The session is the
/// caller's, to close with `rfq_tuner_close`.
///
/// # Safety
///
/// `config` points to a configuration whose strings are null or zero-terminated, whose arrays hold as many
/// items as their counts say, and whose handles are null or live handles of their types; `session` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_open(
    config: *const RfqTunerSessionConfig,
    session: *mut *mut RfqTunerSession,
) -> RfqTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(session, "session", || {
            let config = get_session_config(get(config, "config")?)?;
            let opened = Session::open(config)?;
            Ok(RfqTunerSession {
                stopper: opened.get_stopper(),
                session: Mutex::new(opened),
                holder: Mutex::new(None),
            })
        })
    }
}

/// Closes a session and frees it. Null is ignored.
///
/// # Safety
///
/// `session` is null, or a session `rfq_tuner_open` gave that is not yet closed and is not in use.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_close(session: *mut RfqTunerSession) {
    // SAFETY: as the caller guarantees.
    unsafe { free(session) }
}

/// Runs `target` and the nodes it depends on, for each element not yet calibrated for them. `on_progress`,
/// if not null, is told with `context` as each node starts and ends, on the calling thread.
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
        let handle = unsafe { get(session, "session") }?;
        // SAFETY: the caller guarantees `target` is null or a zero-terminated string.
        let target = unsafe { get_text(target, "target") }?;
        let mut session = lock(handle)?;
        session.tune_with(target, |progress| {
            // SAFETY: the caller guarantees `on_progress` may be called with `context` during this call.
            unsafe { report(progress, on_progress, context) }
        })?;
        Ok(())
    })
}

/// Runs `node_count` nodes, in the order given, each for every qubit or coupler, calibrated or not, whatever
/// they depend on; one that fails a node is not run for the nodes after it. `on_progress` is as
/// `rfq_tuner_tune`'s.
///
/// # Safety
///
/// `session` is an open session; `nodes` points to `node_count` zero-terminated strings; `on_progress` is
/// null or a function that may be called with `context` while this call lasts.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_run_nodes(
    session: *const RfqTunerSession,
    nodes: *const *const c_char,
    node_count: usize,
    on_progress: RfqTunerProgress,
    context: *mut c_void,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: the caller guarantees `session` is null or an open session.
        let handle = unsafe { get(session, "session") }?;
        // SAFETY: the caller guarantees `nodes` points to `node_count` strings.
        let nodes = unsafe { get_texts(nodes, node_count, "nodes") }?;
        let nodes: Vec<&str> = nodes.iter().map(String::as_str).collect();
        let mut session = lock(handle)?;
        session.run_nodes_with(&nodes, |progress| {
            // SAFETY: the caller guarantees `on_progress` may be called with `context` during this call.
            unsafe { report(progress, on_progress, context) }
        })?;
        Ok(())
    })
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
            let handle = get(session, "session")?;
            let node = get_text(node, "node")?;
            let ran = lock(handle)?.run_node(node)?;
            RfqTunerRun::new(node, &ran)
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
            let handle = get(session, "session")?;
            Ok(RfqTunerDeviceState(lock(handle)?.get_state().clone()))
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
        let handle = unsafe { get(session, "session") }?;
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
    if let Ok(handle) = unsafe { get(session, "session") } {
        handle.stopper.stop();
    }
}

/// The session's configuration of the C ABI's, its handles' documents copied.
///
/// # Safety
///
/// As `rfq_tuner_open` requires of `config`.
unsafe fn get_session_config(config: &RfqTunerSessionConfig) -> Result<SessionConfig, Error> {
    // SAFETY: the caller guarantees each array holds as many items as its count says, each string is null
    // or zero-terminated, and each handle null or live.
    unsafe {
        let device = get(config.device_config, "device_config")?;
        let hardware = get(config.hardware_config, "hardware_config")?;
        let nodes = config.node_config.as_ref();
        let spi = config.spi_config.as_ref();
        let start = config.start.as_ref();
        let output = get_optional_text(config.output, "output")?;
        Ok(SessionConfig {
            qubits: get_texts(config.qubits, config.qubit_count, "qubits")?,
            couplers: get_texts(config.couplers, config.coupler_count, "couplers")?,
            spi: spi.map(|spi| spi.0.clone()),
            spi_port: get_optional_text(config.spi_port, "spi_port")?.map(str::to_owned),
            device: device.0.clone(),
            nodes: nodes.map(|nodes| nodes.0.clone()).unwrap_or_default(),
            hardware: hardware.0.clone(),
            clusters: get_clusters(config.clusters, config.cluster_count)?,
            start: start.map(|start| start.0.clone()),
            output: output.map(PathBuf::from),
            timeout: match config.timeout_ms {
                0 => SessionConfig::DEFAULT_TIMEOUT,
                milliseconds => Duration::from_millis(milliseconds),
            },
            depends_on: get_dependencies(config.depends_on, config.depends_on_count)?,
        })
    }
}

/// The address of each cluster, by its name.
///
/// # Safety
///
/// `clusters` is null or points to `count` clusters whose strings are null or zero-terminated.
unsafe fn get_clusters(
    clusters: *const RfqTunerCluster,
    count: usize,
) -> Result<BTreeMap<String, String>, Error> {
    // SAFETY: as the caller guarantees.
    let clusters = unsafe { get_slice(clusters, count, "clusters") }?;
    let mut addresses = BTreeMap::new();
    for cluster in clusters {
        // SAFETY: as the caller guarantees.
        let (name, address) = unsafe {
            (
                get_text(cluster.name, "a cluster's name")?,
                get_text(cluster.address, "a cluster's address")?,
            )
        };
        if addresses
            .insert(name.to_owned(), address.to_owned())
            .is_some()
        {
            return Err(Error::invalid_input(format!(
                "the cluster {name} is given twice"
            )));
        }
    }
    Ok(addresses)
}

/// What each node named runs after.
///
/// # Safety
///
/// `dependencies` is null or points to `count` dependencies whose strings are null or zero-terminated, and
/// whose arrays hold as many as their counts say.
unsafe fn get_dependencies(
    dependencies: *const RfqTunerDependency,
    count: usize,
) -> Result<BTreeMap<String, Vec<String>>, Error> {
    // SAFETY: as the caller guarantees.
    let dependencies = unsafe { get_slice(dependencies, count, "depends_on") }?;
    let mut depends_on = BTreeMap::new();
    for dependency in dependencies {
        // SAFETY: as the caller guarantees.
        let (node, nodes) = unsafe {
            (
                get_text(dependency.node, "a node of depends_on")?,
                get_texts(dependency.nodes, dependency.node_count, "depends_on")?,
            )
        };
        if depends_on.insert(node.to_owned(), nodes).is_some() {
            return Err(Error::invalid_input(format!(
                "depends_on gives {node} twice"
            )));
        }
    }
    Ok(depends_on)
}

/// Tells `on_progress`, if not null, of `progress`.
///
/// # Safety
///
/// `on_progress` is null or a function that may be called with `context`.
unsafe fn report(progress: Progress<'_>, on_progress: RfqTunerProgress, context: *mut c_void) {
    let Some(on_progress) = on_progress else {
        return;
    };
    let parts = get_event_parts(progress);
    // A name that holds a zero byte cannot be told: no session takes one.
    let (Ok(node), Ok(elements)) = (CString::new(parts.node), get_c_strings(&parts.elements))
    else {
        return;
    };
    let pointers: Vec<*const c_char> = elements.iter().map(|element| element.as_ptr()).collect();
    let run = match parts.run {
        Some(Ok(run)) => Some(run),
        Some(Err(_)) => return,
        None => None,
    };
    let event = RfqTunerEvent {
        kind: parts.kind,
        node: node.as_ptr(),
        elements: get_start(&pointers),
        element_count: pointers.len(),
        run: match &run {
            Some(run) => run as *const RfqTunerRun,
            None => ptr::null(),
        },
    };
    // SAFETY: the caller guarantees `on_progress` may be called with `context`; `event` outlives the call.
    unsafe { on_progress(&event, context) };
}

/// What an event tells of: its kind, node, elements and, once the node has ended, its run.
// `'a`: the node's name is borrowed from the progress, not copied.
struct EventParts<'a> {
    kind: RfqTunerEventKind,
    node: &'a str,
    elements: Vec<String>,
    run: Option<Result<RfqTunerRun, Error>>,
}

/// Takes `progress` apart into what an event tells of.
fn get_event_parts(progress: Progress<'_>) -> EventParts<'_> {
    match progress {
        Progress::Started { node, elements } => EventParts {
            kind: RfqTunerEventKind::RFQ_TUNER_STARTED,
            node,
            elements: elements.to_vec(),
            run: None,
        },
        Progress::Finished { node, run } => EventParts {
            kind: RfqTunerEventKind::RFQ_TUNER_FINISHED,
            node,
            elements: run.fits.keys().cloned().collect(),
            run: Some(RfqTunerRun::new(node, run)),
        },
    }
}

/// Makes a value, and writes it boxed to `*output`, or null if it cannot be made.
///
/// # Safety
///
/// `output` is null or can be written to.
// `T` is any handle's type. `Box` puts the value on the heap, and `into_raw` hands C the pointer to it: C
// owns it until a `_free` function takes it back.
pub(crate) unsafe fn put<T>(
    output: *mut *mut T,
    name: &str,
    make: impl FnOnce() -> Result<T, Error>,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: the caller guarantees `output` is null or can be written to.
        unsafe { clear_output(output, name) }?;
        let value = Box::into_raw(Box::new(make()?));
        // SAFETY: `output` is not null, and the caller guarantees it can be written to.
        unsafe { *output = value };
        Ok(())
    })
}

/// Runs `action`, and turns what came of it into a status.
// `impl FnOnce` is any closure that is run once. A Rust panic may not unwind into C, so it is caught here;
// `AssertUnwindSafe` says that what it may have left part-way is safe to use after.
pub(crate) fn run(action: impl FnOnce() -> Result<(), Error>) -> RfqTunerStatus {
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

/// The status that stands for an error of `kind`.
pub(crate) fn get_status(kind: ErrorKind) -> RfqTunerStatus {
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

/// Keeps `message` for `rfq_tuner_last_error_message` on this thread.
fn set_last_error_message(message: &str) {
    // C strings end at the first zero byte, so a message cannot hold one.
    let message = CString::new(message.replace('\0', " ")).unwrap_or_default();
    LAST_ERROR_MESSAGE.with(|last| *last.borrow_mut() = message);
}

/// The error of a null pointer passed as `name`.
pub(crate) fn get_null_error(name: &str) -> Error {
    Error::invalid_input(format!("'{name}' is null"))
}

/// Borrows what a handle holds.
///
/// # Safety
///
/// `handle` is null or a live handle that outlives `'a`.
// `'a`: how long the borrow lasts is the caller's to choose, as a raw pointer says nothing of it; `H` is any
// handle's type.
pub(crate) unsafe fn get<'a, H>(handle: *const H, name: &str) -> Result<&'a H, Error> {
    // SAFETY: as the caller guarantees.
    unsafe { handle.as_ref() }.ok_or_else(|| get_null_error(name))
}

/// Frees a handle the library boxed. Null is ignored.
///
/// # Safety
///
/// `handle` is null or a handle that was boxed by this library and not freed before.
pub(crate) unsafe fn free<H>(handle: *mut H) {
    if handle.is_null() {
        return;
    }
    // SAFETY: as the caller guarantees.
    // `from_raw` takes back what `into_raw` gave, so that dropping it frees it.
    let handle = unsafe { Box::from_raw(handle) };
    // A session closes its connections as it drops, and nothing may unwind into the caller.
    let _ = catch_unwind(AssertUnwindSafe(move || drop(handle)));
}

/// Writes a value to `*output`.
///
/// # Safety
///
/// `output` is null or can be written to.
pub(crate) unsafe fn write<T>(output: *mut T, name: &str, value: T) -> Result<(), Error> {
    if output.is_null() {
        return Err(get_null_error(name));
    }
    // SAFETY: `output` is not null, and the caller guarantees it can be written to.
    unsafe { output.write(value) };
    Ok(())
}

/// A string the caller passes.
///
/// # Safety
///
/// `text` is null or a zero-terminated string that outlives `'a`.
// `'a`: the text is not copied, so it lasts no longer than the caller's string.
pub(crate) unsafe fn get_text<'a>(text: *const c_char, name: &str) -> Result<&'a str, Error> {
    // SAFETY: as the caller guarantees.
    unsafe { get_optional_text(text, name) }?.ok_or_else(|| get_null_error(name))
}

/// A string the caller may pass, or not, as null.
///
/// # Safety
///
/// `text` is null or a zero-terminated string that outlives `'a`.
// `'a`: as `get_text`'s.
pub(crate) unsafe fn get_optional_text<'a>(
    text: *const c_char,
    name: &str,
) -> Result<Option<&'a str>, Error> {
    if text.is_null() {
        return Ok(None);
    }
    // SAFETY: `text` is not null, and the caller guarantees it is a zero-terminated string.
    let text = unsafe { CStr::from_ptr(text) };
    match text.to_str() {
        Ok(text) => Ok(Some(text)),
        Err(_) => Err(Error::invalid_input(format!("'{name}' is not UTF-8 text"))),
    }
}

/// The items of an array the caller passes: none if it is null with a count of 0.
///
/// # Safety
///
/// `items` is null or points to `count` items that outlive `'a`.
// `'a`: the items are the caller's array, borrowed, not copied.
pub(crate) unsafe fn get_slice<'a, T>(
    items: *const T,
    count: usize,
    name: &str,
) -> Result<&'a [T], Error> {
    match (items.is_null(), count) {
        (_, 0) => Ok(&[]),
        (true, _) => Err(get_null_error(name)),
        // SAFETY: as the caller guarantees.
        (false, _) => Ok(unsafe { slice::from_raw_parts(items, count) }),
    }
}

/// The strings of an array the caller passes.
///
/// # Safety
///
/// `texts` is null or points to `count` pointers, each null or a zero-terminated string.
pub(crate) unsafe fn get_texts(
    texts: *const *const c_char,
    count: usize,
    name: &str,
) -> Result<Vec<String>, Error> {
    // SAFETY: as the caller guarantees.
    let texts = unsafe { get_slice(texts, count, name) }?;
    (texts.iter())
        // SAFETY: as the caller guarantees.
        .map(|text| unsafe { get_text(*text, name) }.map(str::to_owned))
        .collect()
}

/// Sets `output` to null, so that it is null if the call fails.
///
/// # Safety
///
/// `output` is null or can be written to.
pub(crate) unsafe fn clear_output<T>(output: *mut *mut T, name: &str) -> Result<(), Error> {
    // SAFETY: as the caller guarantees.
    unsafe { write(output, name, ptr::null_mut()) }
}

/// Writes `text` to `*output` as a C string the caller owns.
///
/// # Safety
///
/// `output` is null or can be written to.
pub(crate) unsafe fn set_text(
    output: *mut *mut c_char,
    name: &str,
    text: &str,
) -> Result<(), Error> {
    let text = get_c_string(text)?;
    // SAFETY: as the caller guarantees.
    unsafe { write(output, name, text.into_raw()) }
}

/// Text for C, which ends at a zero byte, so cannot hold one.
pub(crate) fn get_c_string(text: &str) -> Result<CString, Error> {
    CString::new(text).map_err(|_| Error::invalid_input(format!("{text:?} holds a zero byte")))
}

/// Each of `texts` as `get_c_string` gives it.
pub(crate) fn get_c_strings(texts: &[String]) -> Result<Vec<CString>, Error> {
    texts.iter().map(|text| get_c_string(text)).collect()
}

/// A pointer to the start of an array, or null if it is empty.
pub(crate) fn get_start<T>(values: &[T]) -> *const T {
    if values.is_empty() {
        ptr::null()
    } else {
        values.as_ptr()
    }
}

/// The session, for one call at a time: a call from another thread waits, and one from the thread in a
/// call, as from a progress callback, is refused. A session a panic left part-way is still used, as its
/// state is changed only once a node's run is whole.
// `Held<'_>` borrows from `handle`, so it cannot outlive the session.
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

/// The thread in a call on the session, locked while it is read or set.
// A `MutexGuard` holds the lock until it is dropped; `'_` ties it to `handle`.
fn get_holder(handle: &RfqTunerSession) -> MutexGuard<'_, Option<ThreadId>> {
    (handle.holder.lock()).unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A session in a call, freed for the next when dropped.
// `'a`: a lock on the handle's session, so it lives no longer than the handle. `Deref` and `DerefMut` below
// let it be used as the `Session` itself.
struct Held<'a> {
    session: MutexGuard<'a, Session>,
    handle: &'a RfqTunerSession,
}

impl Deref for Held<'_> {
    type Target = Session;

    /// Lets `Held` be read as the [`Session`] it has locked.
    fn deref(&self) -> &Session {
        &self.session
    }
}

impl DerefMut for Held<'_> {
    /// Lets `Held` be changed as the [`Session`] it has locked.
    fn deref_mut(&mut self) -> &mut Session {
        &mut self.session
    }
}

impl Drop for Held<'_> {
    /// Lets the next call have the session.
    fn drop(&mut self) {
        *get_holder(self.handle) = None;
    }
}
