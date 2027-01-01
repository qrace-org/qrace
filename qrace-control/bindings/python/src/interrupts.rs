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

//! Calls that wait for an instrument, which Ctrl-C stops.

use std::panic::resume_unwind;
use std::thread;
use std::time::Duration;

use pyo3::prelude::*;

/// How often a call that waits for an instrument looks for Ctrl-C.
pub(crate) const SIGNAL_INTERVAL: Duration = Duration::from_millis(50);

/// Runs `action`, and calls `stop` to end it if Python is interrupted meanwhile, as by Ctrl-C:
/// the interrupt is then what it fails with.
///
/// Python handles signals on its main thread, between calls into it. So the action runs on a
/// thread of its own, and this one looks for signals until it is done.
pub(crate) fn run_interruptibly<T: Send>(
    py: Python<'_>,
    stop: impl Fn(),
    action: impl FnOnce() -> T + Send,
) -> PyResult<T> {
    let waiting = thread::current();
    let mut interrupt = None;
    // A scope waits for its thread before it ends, so the action may borrow.
    let result = thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let result = action();
            waiting.unpark();
            result
        });
        while !worker.is_finished() {
            py.detach(|| thread::park_timeout(SIGNAL_INTERVAL));
            if interrupt.is_none() {
                interrupt = py.check_signals().err();
            }
            if interrupt.is_some() {
                // Again each time: what it stops may not have started when the first came.
                stop();
            }
        }
        worker.join()
    });
    match (result, interrupt) {
        (Err(panic), _) => resume_unwind(panic),
        (Ok(_), Some(interrupt)) => Err(interrupt),
        (Ok(result), None) => Ok(result),
    }
}
