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
//

package alqontrol_test

import (
	"context"
	"errors"
	"runtime/debug"
	"sync"
	"sync/atomic"
	"testing"
	"time"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
	. "github.com/chalmersnextlabs/alqontrol/bindings/go/internal/testutils"
)

func TestNoMoreLongCallsRunAtOnceThanThereAreTurns(t *testing.T) {
	circuit := MakeBellPair()
	var running atomic.Int32
	var group sync.WaitGroup

	for range 10 * alqontrol.NumTurns {
		group.Add(1)
		go func() {
			defer group.Done()
			err := alqontrol.RunLong(t.Context(), circuit, func(func() string) error {
				if count := running.Add(1); int(count) > alqontrol.NumTurns {
					t.Errorf("%d calls run at once", count)
				}
				time.Sleep(time.Millisecond)
				running.Add(-1)
				return nil
			})
			if err != nil {
				t.Error(err)
			}
		}()
	}
	group.Wait()
}

func TestACallThatFailsGivesItsTurnBack(t *testing.T) {
	failure := errors.New("failure")

	for range 2 * alqontrol.NumTurns {
		err := alqontrol.RunLong(t.Context(), MakeBellPair(), func(func() string) error { return failure })
		RequireEqual(t, err, failure)
	}
}

func TestACallWithNothingWhereAnArgumentShouldBePanicsWhereItCanBeRecovered(t *testing.T) {
	circuit := MakeBellPair()
	for name, call := range map[string]func() error{
		"circuit that was not made": func() error {
			return getError(alqontrol.Simulate(t.Context(), &alqontrol.QuantumCircuit{}, nil))
		},
		"no target": func() error { return getError(alqontrol.Transpile(t.Context(), circuit, nil, nil)) },
		"target that was not made": func() error {
			return getError(alqontrol.Transpile(t.Context(), circuit, &alqontrol.Target{}, nil))
		},
		"no observable": func() error { return getError(alqontrol.GetExpectationValue(t.Context(), circuit, nil)) },
		"no observable of a gradient": func() error {
			return getError(alqontrol.GetGradient(t.Context(), circuit, nil, nil))
		},
	} {
		t.Run(name, func(t *testing.T) {
			// More often than there are turns, as each has to be given back.
			for range alqontrol.NumTurns + 1 {
				if !isRefusedOrPanics(call) {
					t.Fatal("the call did not fail")
				}
			}
		})
	}
}

func TestACallIsNotStartedOnceItsContextIsDone(t *testing.T) {
	ctx, cancel := context.WithCancel(t.Context())
	cancel()

	// More than once, as Go chooses at random between a turn that is free and a context that is done.
	for range 50 {
		requireNotStarted(t, ctx, context.Canceled)
	}
}

func TestACallThatWaitsForItsTurnIsLeftOnceItsContextIsDone(t *testing.T) {
	release := takeEveryTurn(t)
	defer release()
	ctx, cancel := context.WithTimeout(t.Context(), 10*time.Millisecond)
	defer cancel()

	requireNotStarted(t, ctx, context.DeadlineExceeded)
}

func TestACallThatIsLeftGoesOnWithTheCircuitItWasGiven(t *testing.T) {
	circuit := MakeBellPair()
	program := Must(circuit.ToQASM())
	ctx, cancel := context.WithCancel(t.Context())
	release := make(chan struct{})
	read := make(chan string)

	err := alqontrol.RunLong(ctx, circuit, func(toQASM func() string) error {
		cancel()
		<-release
		read <- toQASM()
		return nil
	})
	circuit.X(0)
	close(release)

	RequireEqual(t, err, context.Canceled)
	RequireEqual(t, <-read, program)
}

func TestWhatACallMakesOnceItIsLeftIsFreed(t *testing.T) {
	const numQubits = 22
	circuit := Must(alqontrol.NewQuantumCircuit(numQubits, 0))
	for index := range 10 * numQubits {
		circuit.H(index % numQubits)
		circuit.CX(index%numQubits, (index+1)%numQubits)
	}
	// Without the collector, only the call can free it.
	defer debug.SetGCPercent(debug.SetGCPercent(-1))
	before := GetMemory(t)

	// Each state takes 64 MiB: all of them would take 640 MiB.
	for range 10 {
		ctx, cancel := context.WithTimeout(t.Context(), 5*time.Millisecond)
		_, err := alqontrol.GetStatevector(ctx, circuit)
		cancel()
		RequireEqual(t, err, context.DeadlineExceeded)
		waitForEveryCall(t)
	}

	if growth := GetMemory(t) - before; growth > 160<<20 {
		t.Fatalf("the test uses %d MiB more", growth>>20)
	}
}

func isRefusedOrPanics(call func() error) (hasFailed bool) {
	defer func() {
		if recover() != nil {
			hasFailed = true
		}
	}()
	return call() != nil
}

func requireNotStarted(t *testing.T, ctx context.Context, expected error) {
	t.Helper()
	err := alqontrol.RunLong(ctx, MakeBellPair(), func(func() string) error {
		t.Error("the call was started")
		return nil
	})
	RequireEqual(t, err, expected)
}

// waitForEveryCall waits until no call runs, not even one that was left.
func waitForEveryCall(t *testing.T) {
	takeEveryTurn(t)()
}

// takeEveryTurn has calls run that do not end until the function that it gives is called.
func takeEveryTurn(t *testing.T) (release func()) {
	circuit := MakeBellPair()
	held := make(chan struct{})
	var started, ended sync.WaitGroup
	for range alqontrol.NumTurns {
		started.Add(1)
		ended.Add(1)
		go func() {
			defer ended.Done()
			err := alqontrol.RunLong(t.Context(), circuit, func(func() string) error {
				started.Done()
				<-held
				return nil
			})
			if err != nil {
				t.Error(err)
			}
		}()
	}
	started.Wait()
	return func() {
		close(held)
		ended.Wait()
	}
}
