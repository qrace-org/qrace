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

package tuner

/*
#include "rfqontrol_tuner.h"
*/
import "C"

import (
	"runtime/cgo"
	"unsafe"
)

// Event is whether a node of a tune is starting or has ended.
type Event int

// The events of a tune.
const (
	Started Event = iota
	Finished
)

// String names the event, as in "started".
func (e Event) String() string {
	if e == Started {
		return "started"
	}
	return "finished"
}

// Progress is a node of a tune starting (Started) for its elements, or ending (Finished), when Run
// holds its fits, failures and dataset.
type Progress struct {
	Event    Event
	Node     string
	Elements []string
	Run      *Run
}

// tuning is what a tune's progress callback works on.
type tuning struct {
	session    *Session
	onProgress func(Progress)
	runs       []*Run
	err        error
	panicked   any
}

// rfqTunerGoProgress is the progress callback a tune gives the library: context holds the
// handle of its tuning. A file that exports to C may only declare in its preamble, so the C that
// passes this function to the library is in session.go.
//
//export rfqTunerGoProgress
func rfqTunerGoProgress(event *C.RfqTunerEvent, context unsafe.Pointer) {
	state := (*(*cgo.Handle)(context)).Value().(*tuning)
	state.report(event)
}

// report reads an event while the library holds it, and tells onProgress. After a failure or a
// panic, it does nothing more.
func (t *tuning) report(event *C.RfqTunerEvent) {
	if t.panicked != nil || t.err != nil {
		return
	}
	progress, err := t.readEvent(event)
	if err != nil {
		t.err = err
		t.session.Stop()
		return
	}
	t.tell(progress)
}

// readEvent copies an event out of the library, and keeps the run of a node that ended.
func (t *tuning) readEvent(event *C.RfqTunerEvent) (Progress, error) {
	progress := Progress{Node: C.GoString(event.node), Elements: toStrings(event.elements, event.element_count)}
	if event.kind == C.RFQ_TUNER_STARTED {
		progress.Event = Started
		return progress, nil
	}
	run, err := toRun(progress.Node, event.run)
	if err != nil {
		return Progress{}, err
	}
	t.runs = append(t.runs, run)
	progress.Event, progress.Run = Finished, run
	return progress, nil
}

// tell calls onProgress, if there is one, and stops the tune if it panics.
func (t *tuning) tell(progress Progress) {
	if t.onProgress == nil {
		return
	}
	// A panic must not unwind through the library: it is kept, and goes on after the tune.
	defer func() {
		if recovered := recover(); recovered != nil {
			t.panicked = recovered
			t.session.Stop()
		}
	}()
	t.onProgress(progress)
}
