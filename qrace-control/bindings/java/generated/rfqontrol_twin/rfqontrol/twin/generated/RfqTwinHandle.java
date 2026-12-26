// This code is part of rfqontrol.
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
//
// Generated from the abi.json of rfqontrol_twin by rfqontrol-bindgen. Do not edit.

package rfqontrol.twin.generated;

import java.lang.foreign.MemorySegment;
import java.lang.ref.Cleaner;
import java.util.concurrent.atomic.AtomicLong;
import java.util.concurrent.locks.ReentrantLock;

/**
 * Something the library keeps and this side points to. It is freed when it is closed, or
 * when nothing holds it any more; closing it twice is safe, and one that is closed cannot be
 * passed to a function. One call uses it at a time: a call on another thread waits its turn.
 */
public abstract class RfqTwinHandle implements AutoCloseable {
    private static final Cleaner CLEANER = Cleaner.create();
    private static final AtomicLong LAST_NUMBER = new AtomicLong();

    private final State state;
    private final Cleaner.Cleanable cleanable;
    /** Held by the thread whose call is using the handle, which the library lets one do. */
    private final ReentrantLock turn = new ReentrantLock();

    /**
     * What a call that takes several handles orders them by to wait for its turn with each: see
     * `Memory.Uses`. No two handles have one number, and it never changes.
     */
    final long number = LAST_NUMBER.incrementAndGet();

    /** What frees the handle a pointer is to. */
    interface Free {
        void free(MemorySegment pointer);
    }

    RfqTwinHandle(MemorySegment pointer, Free free) {
        state = new State(pointer, free);
        cleanable = CLEANER.register(this, state);
    }

    public final boolean isClosed() {
        synchronized (state) {
            return state.isClosed;
        }
    }

    /** Frees the handle now, or when the calls that are using it have returned. */
    @Override
    public final void close() {
        synchronized (state) {
            state.isClosed = true;
            if (state.uses > 0) {
                return;
            }
        }
        cleanable.clean();
    }

    /** Waits for the turn of one call to use the handle. Every `acquire` is followed by a `release`. */
    final void acquire() {
        turn.lock();
        synchronized (state) {
            if (!state.isClosed) {
                state.uses++;
                return;
            }
        }
        turn.unlock();
        throw new IllegalStateException(getClass().getSimpleName() + " is closed");
    }

    /** The pointer, for a call between its `acquire` and its `release`. */
    final MemorySegment getPointer() {
        return state.pointer;
    }

    final void release() {
        turn.unlock();
        synchronized (state) {
            state.uses--;
            if (!state.isClosed || state.uses > 0) {
                return;
            }
        }
        cleanable.clean();
    }

    /**
     * What is left of a handle once nothing holds it. The cleaner keeps this and not the
     * handle, or the handle would never be let go of.
     */
    private static final class State implements Runnable {
        private final MemorySegment pointer;
        private final Free free;
        private boolean isClosed;
        private int uses;

        State(MemorySegment pointer, Free free) {
            this.pointer = pointer;
            this.free = free;
        }

        /** Run once at most: by `close`, or by the cleaner. */
        @Override
        public void run() {
            free.free(pointer);
        }
    }
}
