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

// Stops what an instrument does once R is interrupted, as by Ctrl+C.
//
// R heeds an interrupt between two calls of C and not within one, and a run or a ramp is one call. So a thread of
// its own looks for the interrupt meanwhile, and stops the instrument, which ends the call.

#include <pthread.h>
#include <signal.h>
#include <stdatomic.h>
#include <stdbool.h>
#include <time.h>

#include <Rinternals.h>
// It has `R_interrupts_pending`, which says whether an interrupt is waiting.
#include <R_ext/GraphicsEngine.h>

#include "interrupts.h"
#include "qrace_control.h"

static const struct timespec LOOK_INTERVAL = {.tv_nsec = 50 * 1000 * 1000};

// R does one call at a time, so there is one watch at most.
static pthread_t watcher;
static atomic_bool is_watching;
static void (*stop_instrument)(void);
static QraceControlRunControl *run_control;
static QraceControlRampControl *ramp_control;

static void stop_run(void) {
    qrace_control_run_control_stop(run_control);
}

static void stop_ramp(void) {
    qrace_control_ramp_control_stop(ramp_control);
}

static void *watch(void *unused) {
    (void)unused;
    while (is_watching) {
        if (R_interrupts_pending) {
            stop_instrument();
        }
        nanosleep(&LOOK_INTERVAL, NULL);
    }
    return NULL;
}

static void start_watcher(void (*stop)(void)) {
    stop_instrument = stop;
    // Signals are for the thread of R: the new thread is made with all of them blocked.
    sigset_t every_signal, signals_before;
    sigfillset(&every_signal);
    pthread_sigmask(SIG_SETMASK, &every_signal, &signals_before);
    is_watching = true;
    int failure = pthread_create(&watcher, NULL, watch, NULL);
    pthread_sigmask(SIG_SETMASK, &signals_before, NULL);
    if (failure != 0) {
        is_watching = false;
        Rf_error("no thread could be started to look for an interrupt");
    }
}

// Stops the run of a cluster once R is interrupted, until `C_end_watch`.
SEXP C_watch_run(SEXP control) {
    run_control = R_ExternalPtrAddr(control);
    start_watcher(stop_run);
    return R_NilValue;
}

// Stops the ramp of a rack once R is interrupted, until `C_end_watch`.
SEXP C_watch_ramp(SEXP control) {
    ramp_control = R_ExternalPtrAddr(control);
    start_watcher(stop_ramp);
    return R_NilValue;
}

// Ends the watch. An interrupt that came meanwhile is raised here. A second time does nothing.
SEXP C_end_watch(void) {
    if (is_watching) {
        is_watching = false;
        pthread_join(watcher, NULL);
        R_CheckUserInterrupt();
    }
    return R_NilValue;
}
