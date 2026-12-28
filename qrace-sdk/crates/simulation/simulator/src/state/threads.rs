// This code is part of alqontrol.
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

//! Work on the pieces of a large state, shared out among threads.

use std::sync::{LazyLock, Mutex, PoisonError};
use std::thread;

/// Fewer pieces than this are done before threads have started.
const MIN_PIECES: usize = 4;

/// How many threads run at one time on this machine, or in the part of it the program may use.
static NUM_THREADS: LazyLock<usize> =
    LazyLock::new(|| thread::available_parallelism().map_or(1, usize::from));

/// Does some work on each piece, on as many threads as the machine runs at one time.
///
/// `Send` says that the pieces may go to another thread, and `Sync` that several may use `work`.
pub(super) fn share_out<Pieces>(pieces: Pieces, work: impl Fn(Pieces::Item) + Sync)
where
    Pieces: ExactSizeIterator + Send,
{
    if pieces.len() < MIN_PIECES {
        pieces.for_each(work);
        return;
    }
    let num_helpers = (*NUM_THREADS).min(pieces.len()) - 1;
    // The lock lets one thread at a time take the next piece.
    let queue = Mutex::new(pieces);
    let work_until_done = || {
        while let Some(piece) = take_next(&queue) {
            work(piece);
        }
    };
    // A scope ends when all its threads have, so they may borrow what is outside it.
    thread::scope(|scope| {
        for _ in 0..num_helpers {
            // Without a thread the others do its part, this one at the least.
            let _ = thread::Builder::new().spawn_scoped(scope, work_until_done);
        }
        work_until_done();
    });
}

/// A function of its own, so that the lock is let go before the piece is worked on.
fn take_next<Pieces: Iterator>(queue: &Mutex<Pieces>) -> Option<Pieces::Item> {
    let mut pieces = queue.lock().unwrap_or_else(PoisonError::into_inner);
    pieces.next()
}
