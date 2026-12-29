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

//! Nodes run one after another, with an event as each starts and ends. The caller asks for the events one by one,
//! so that no function of another language is ever called from here.
//!
//! The nodes run on a thread of their own, which waits at each event until the next is asked for.

use std::ffi::{CString, c_char};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use qrace_tuner::{Error, ErrorKind, NodeRun, Progress, Session};

use crate::runs::QraceTunerRun;
use crate::session::{QraceTunerSession, SharedSession};
use crate::text::{Texts, get_c_string};
use crate::{QraceTunerStatus, free, get, get_null_error, get_text, get_texts, put, run, write};

/// A tune of a session, or nodes of it run in order, as it goes from event to event. It is used by one thread at a
/// time.
pub struct QraceTunerTune {
    session: Arc<SharedSession>,
    /// The thread of the nodes waits for word from this at each event. Dropped with the tune, it tells the thread to
    /// stop.
    go_on: Sender<()>,
    steps: Receiver<Step>,
    /// The first step, which starting the tune waited for, until it is taken.
    first_step: Option<Step>,
    event: Option<Event>,
    is_over: bool,
}

/// Whether a node of a tune is starting or has ended.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum QraceTunerEventKind {
    QRACE_TUNER_STARTED = 0,
    QRACE_TUNER_FINISHED = 1,
}

/// A node of a tune starting, for its elements, or ending. Its pointers are valid until the tune's next event is
/// asked for.
#[repr(C)]
#[derive(Debug)]
pub struct QraceTunerEvent {
    pub kind: QraceTunerEventKind,
    pub node: *const c_char,
    /// The qubits or couplers the node runs for, or ran for.
    pub elements: *const *const c_char,
    pub element_count: usize,
}

/// What the thread of the nodes is asked to run.
enum Work {
    Tune(String),
    Nodes(Vec<String>),
}

/// How the nodes go, as their thread tells the caller's.
enum Step {
    Started { node: String, elements: Vec<String> },
    Finished { node: String, run: NodeRun },
    Ended(Result<(), Error>),
}

/// The event a tune is at, with what C is given pointers into.
struct Event {
    kind: QraceTunerEventKind,
    node: CString,
    elements: Texts,
    /// What the node found and measured, once it has ended.
    run: Option<QraceTunerRun>,
}

/// Starts running `target` and the nodes it depends on, for each element not yet calibrated for them. Go through it
/// with `qrace_tuner_tune_advance`: a node runs only as it is called again after the node's start. Until the tune is at
/// its end or is freed, the session refuses other calls but `qrace_tuner_stop`. The tune is the
/// caller's, to free with `qrace_tuner_tune_free`.
///
/// # Safety
///
/// `session` is an open session; `target` is a zero-terminated string; `tune` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_start_tune(
    session: *const QraceTunerSession,
    target: *const c_char,
    tune: *mut *mut QraceTunerTune,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(tune, "tune", || {
            let work = Work::Tune(get_text(target, "target")?.to_owned());
            start(&get(session, "session")?.0, work)
        })
    }
}

/// Starts running these nodes, in the order given, each for every qubit or coupler, calibrated or not, whatever they
/// depend on; one that fails a node is not run for the nodes after it. The tune is as `qrace_tuner_start_tune`'s.
///
/// # Safety
///
/// `session` is an open session; `nodes` points to `node_count` zero-terminated strings; `tune` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_start_nodes(
    session: *const QraceTunerSession,
    nodes: *const *const c_char,
    node_count: usize,
    tune: *mut *mut QraceTunerTune,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(tune, "tune", || {
            let work = Work::Nodes(get_texts(nodes, node_count, "nodes")?);
            start(&get(session, "session")?.0, work)
        })
    }
}

/// Goes on to the next event of a tune, and waits for it: until a node starts, or until it has run. `*has_event` is
/// false once every node has run. What ends a tune early, such as `qrace_tuner_stop` or a lost connection, is the
/// status of the call that would have given the event after it.
///
/// # Safety
///
/// `tune` is a live tune that no other thread uses, and `has_event` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_tune_advance(
    tune: *mut QraceTunerTune,
    has_event: *mut bool,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { write(has_event, "has_event", false) }?;
        // SAFETY: as the caller guarantees.
        let tune = unsafe { tune.as_mut() }.ok_or_else(|| get_null_error("tune"))?;
        tune.advance()?;
        // SAFETY: as the caller guarantees.
        unsafe { write(has_event, "has_event", tune.event.is_some()) }
    })
}

/// Writes to `*event` the event a tune is at. A tune is at none before `qrace_tuner_tune_advance` gives the first and
/// after the last, which is `QRACE_TUNER_INVALID_INPUT`.
///
/// # Safety
///
/// `tune` is a live tune that no other thread uses, and `event` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_tune_get_event(
    tune: *const QraceTunerTune,
    event: *mut QraceTunerEvent,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let current = unsafe { get(tune, "tune") }?.get_event()?;
        let written = QraceTunerEvent {
            kind: current.kind,
            node: current.node.as_ptr(),
            elements: current.elements.as_ptr(),
            element_count: current.elements.len(),
        };
        // SAFETY: as the caller guarantees.
        unsafe { write(event, "event", written) }
    })
}

/// What the node found and measured whose end a tune is at. At the start of one it is `QRACE_TUNER_INVALID_INPUT`. The
/// run is the caller's, to free with `qrace_tuner_run_free`, and may outlive the tune.
///
/// # Safety
///
/// `tune` is a live tune that no other thread uses, and `run` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_tune_get_run(
    tune: *const QraceTunerTune,
    run: *mut *mut QraceTunerRun,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(run, "run", || {
            let run = get(tune, "tune")?.get_event()?.run.clone();
            run.ok_or_else(|| Error::invalid_input("the node has only started: it has no run yet"))
        })
    }
}

/// Ends a tune before its last event: stops it, as `qrace_tuner_stop` does, and waits until the node in hand has run.
/// The tune is then at no event, and the session takes other calls. A tune at its end is left as it is.
///
/// # Safety
///
/// `tune` is a live tune that no other thread uses.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_tune_end(tune: *mut QraceTunerTune) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let tune = unsafe { tune.as_mut() }.ok_or_else(|| get_null_error("tune"))?;
        tune.end();
        Ok(())
    })
}

/// Frees a tune. Null is ignored. One that is not at its end is stopped, as `qrace_tuner_stop` does, and is not waited
/// for: the node in hand runs on, and the session's next call waits for it. `qrace_tuner_tune_end` waits.
///
/// # Safety
///
/// `tune` is null, or a tune of this library that was not freed before and is not in use.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_tune_free(tune: *mut QraceTunerTune) {
    // SAFETY: as the caller guarantees.
    unsafe { free(tune) }
}

/// Starts the thread of the nodes, and waits for its first step, so that a stop always finds the nodes running.
fn start(session: &Arc<SharedSession>, work: Work) -> Result<QraceTunerTune, Error> {
    session.start_tune()?;
    // From here on, dropping the tune lets the session go.
    let (go_on, word) = mpsc::channel();
    let (tell, steps) = mpsc::channel();
    let mut tune = QraceTunerTune {
        session: Arc::clone(session),
        go_on,
        steps,
        first_step: None,
        event: None,
        is_over: false,
    };
    let shared = Arc::clone(session);
    (thread::Builder::new().name("qrace-tuner".to_owned()))
        .spawn(move || run_nodes(shared, &work, &tell, &word))
        .map_err(|error| Error::new(ErrorKind::Io, format!("no thread to tune on: {error}")))?;
    match tune.receive() {
        Step::Ended(Err(error)) => Err(error),
        step => {
            tune.first_step = Some(step);
            Ok(tune)
        }
    }
}

/// Runs the nodes, on a thread of their own, and tells each step, after which it waits for word to go on.
fn run_nodes(shared: Arc<SharedSession>, work: &Work, tell: &Sender<Step>, word: &Receiver<()>) {
    let report = |progress: Progress<'_>| {
        // Neither fails while the tune lives.
        let is_wanted = tell.send(copy_step(progress)).is_ok() && word.recv().is_ok();
        if !is_wanted {
            shared.stopper.stop();
        }
    };
    let ended = do_work(&mut shared.wait_for_session(), work, report);
    // The caller may close the session once it hears of the end, and its connections close with the last holder.
    drop(shared);
    // Nobody hears it if the tune was freed.
    let _ = tell.send(Step::Ended(ended));
}

/// Runs what is asked for, and tells `report` as each node starts and ends.
fn do_work(
    session: &mut Session,
    work: &Work,
    report: impl FnMut(Progress<'_>),
) -> Result<(), Error> {
    match work {
        Work::Tune(target) => session.tune_with(target, report)?,
        Work::Nodes(nodes) => {
            let nodes: Vec<&str> = nodes.iter().map(String::as_str).collect();
            session.run_nodes_with(&nodes, report)?
        }
    };
    Ok(())
}

/// The progress of a node as one that outlives the call it is told in.
fn copy_step(progress: Progress<'_>) -> Step {
    match progress {
        Progress::Started { node, elements } => Step::Started {
            node: node.to_owned(),
            elements: elements.to_vec(),
        },
        Progress::Finished { node, run } => Step::Finished {
            node: node.to_owned(),
            run: run.clone(),
        },
    }
}

impl QraceTunerTune {
    /// Goes on to the next event, or to none after the last.
    fn advance(&mut self) -> Result<(), Error> {
        self.event = None;
        if self.is_over {
            return Ok(());
        }
        match self.take_step() {
            Step::Started { node, elements } => {
                self.event = Some(Event::new_start(&node, &elements)?);
            }
            Step::Finished { node, run } => self.event = Some(Event::new_end(&node, run)?),
            Step::Ended(result) => {
                self.is_over = true;
                self.session.end_tune();
                result?;
            }
        }
        Ok(())
    }

    /// Stops the nodes, and goes on until they have.
    fn end(&mut self) {
        self.event = None;
        if self.is_over {
            return;
        }
        self.session.stopper.stop();
        while !matches!(self.take_step(), Step::Ended(_)) {}
        self.is_over = true;
        self.session.end_tune();
    }

    fn take_step(&mut self) -> Step {
        if let Some(step) = self.first_step.take() {
            return step;
        }
        // The thread has ended if nobody hears it, which `receive` then finds.
        let _ = self.go_on.send(());
        self.receive()
    }

    /// The next step. If the thread of the nodes panicked, this panics too, which is then the status of the call.
    fn receive(&self) -> Step {
        (self.steps.recv()).expect("the thread of the nodes should tell how they ended")
    }

    fn get_event(&self) -> Result<&Event, Error> {
        (self.event.as_ref()).ok_or_else(|| Error::invalid_input("the tune is at no event"))
    }
}

impl Drop for QraceTunerTune {
    /// Lets the session go, if the tune did not come to its end.
    fn drop(&mut self) {
        if !self.is_over {
            self.session.end_tune();
        }
    }
}

impl Event {
    fn new_start(node: &str, elements: &[String]) -> Result<Self, Error> {
        Ok(Self {
            kind: QraceTunerEventKind::QRACE_TUNER_STARTED,
            node: get_c_string(node)?,
            elements: Texts::new(elements)?,
            run: None,
        })
    }

    fn new_end(node: &str, run: NodeRun) -> Result<Self, Error> {
        let elements: Vec<String> = run.fits.keys().cloned().collect();
        Ok(Self {
            kind: QraceTunerEventKind::QRACE_TUNER_FINISHED,
            node: get_c_string(node)?,
            elements: Texts::new(&elements)?,
            run: Some(QraceTunerRun::new(node, run)?),
        })
    }
}
