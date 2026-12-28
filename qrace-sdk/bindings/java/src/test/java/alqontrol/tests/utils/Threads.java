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

package alqontrol.tests.utils;

import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.concurrent.CompletableFuture;

/** Checks of calls on more than one thread. */
public final class Threads {
    private Threads() {
    }

    /**
     * Checks that one thread can use what a call on another thread is given, without a wait until the call is
     * done. The call has to take long enough for a wait to show: some tenths of a second.
     */
    public static void assertUsableDuring(Runnable call, Runnable use) throws InterruptedException {
        long start = System.nanoTime();
        call.run();
        long timeOfCall = System.nanoTime() - start;

        CompletableFuture<Void> work = CompletableFuture.runAsync(call);
        long longestWait = 0;
        // Used until the call is done, so that it does not matter when the other thread begins.
        while (!work.isDone()) {
            long asked = System.nanoTime();
            use.run();
            longestWait = Math.max(longestWait, System.nanoTime() - asked);
            Thread.sleep(1);
        }

        work.join();
        String times = "waited " + longestWait / 1_000_000 + " ms for a call of " + timeOfCall / 1_000_000 + " ms";
        assertTrue(longestWait < timeOfCall / 2, times);
    }
}
