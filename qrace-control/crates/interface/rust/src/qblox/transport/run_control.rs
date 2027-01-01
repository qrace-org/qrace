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

//! Stopping a run while another thread waits for it.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Stops the run of a cluster from any thread: one that waits for the run holds the cluster
/// itself until the run is done. Clones are of the same cluster.
#[derive(Clone, Default)]
pub struct RunControl {
    /// `Arc` gives the flag several owners, the cluster and every clone.
    is_stopping: Arc<AtomicBool>,
}

impl RunControl {
    /// Stops the run that was armed last: what waits for it stops every sequencer of the
    /// cluster and fails with `Stopped`, and so does what waits for it later.
    ///
    /// The next run is not stopped.
    pub fn stop(&self) {
        self.is_stopping.store(true, Ordering::Relaxed);
    }

    /// Forgets a stop: it was of the run before.
    pub(crate) fn reset(&self) {
        self.is_stopping.store(false, Ordering::Relaxed);
    }

    pub(crate) fn is_stopping(&self) -> bool {
        self.is_stopping.load(Ordering::Relaxed)
    }
}
