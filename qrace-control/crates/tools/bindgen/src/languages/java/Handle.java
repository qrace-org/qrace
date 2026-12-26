package __PACKAGE__;

import java.lang.foreign.MemorySegment;
import java.lang.ref.Cleaner;

/**
 * Something the library keeps and this side points to. It is freed when it is closed, or
 * when nothing holds it any more; closing it twice is safe, and one that is closed cannot be
 * passed to a function.
 */
public abstract class __PREFIX__Handle implements AutoCloseable {
    private static final Cleaner CLEANER = Cleaner.create();

    private final State state;
    private final Cleaner.Cleanable cleanable;

    /** What frees the handle a pointer is to. */
    interface Free {
        void free(MemorySegment pointer);
    }

    __PREFIX__Handle(MemorySegment pointer, Free free) {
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

    /** The pointer, for one call. Every `acquire` is followed by a `release`. */
    final MemorySegment acquire() {
        synchronized (state) {
            if (state.isClosed) {
                throw new IllegalStateException(getClass().getSimpleName() + " is closed");
            }
            state.uses++;
            return state.pointer;
        }
    }

    final void release() {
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
