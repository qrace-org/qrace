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

//! Stopping a tune from another thread.

use std::sync::{Arc, Mutex, MutexGuard};

use rfqontrol::spirack::{RampControl, SpiRack};

use super::Session;

/// Stops a session's tune before its next node, and a tune's or `run_node`'s coupler node before its next
/// current. It may be cloned and sent to another thread.
#[derive(Clone)]
pub struct Stopper {
    // The session's own `Tuning`, shared: `Arc` keeps it alive while either holds it, and `Mutex` lets one
    // thread at a time read or change it.
    tuning: Arc<Mutex<Tuning>>,
    ramps: Option<RampControl>,
}

impl std::fmt::Debug for Stopper {
    /// Writes the type's name alone: what it shares with the session is not for reading.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Stopper").finish_non_exhaustive()
    }
}

impl Stopper {
    /// Asks the tune or `run_node` in hand to stop before its next node, or a coupler node's next current; a
    /// current ramping stops where it is, and is put back. A stop does not interrupt the currents being put
    /// back, so that a coupler is never left biased. While neither runs, it does nothing.
    pub fn stop(&self) {
        let mut tuning = lock(&self.tuning);
        tuning.is_stopped = tuning.is_running;
        if tuning.is_stopped
            && !tuning.is_putting_back
            && let Some(ramps) = &self.ramps
        {
            ramps.stop();
        }
    }
}

/// Whether a tune runs, and whether it was asked to stop: one lock for both, so that a stop is never
/// kept for a tune that has ended.
#[derive(Debug, Default)]
pub(super) struct Tuning {
    pub(super) is_running: bool,
    pub(super) is_stopped: bool,
    /// Whether a coupler node is putting its currents back, which a stop does not interrupt.
    pub(super) is_putting_back: bool,
}

impl Session {
    /// What stops a tune from another thread.
    pub fn get_stopper(&self) -> Stopper {
        Stopper {
            tuning: Arc::clone(&self.tuning),
            ramps: self.rack.as_ref().map(SpiRack::get_ramp_control),
        }
    }
}

/// The lock's value: a panic while it was held leaves nothing half done in it.
// The guard holds the lock until it is dropped; `'_` says it cannot outlive the `Mutex` it locks.
pub(super) fn lock(tuning: &Mutex<Tuning>) -> MutexGuard<'_, Tuning> {
    tuning
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
