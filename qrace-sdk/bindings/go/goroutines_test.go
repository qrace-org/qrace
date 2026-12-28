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
	"sync"
	"testing"
	"time"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
	. "github.com/chalmersnextlabs/alqontrol/bindings/go/internal/testutils"
)

func TestGoroutinesShareACircuitAStateATargetAndAnObservable(t *testing.T) {
	circuit := MakeBellPair()
	state := Must(alqontrol.GetStatevector(t.Context(), Must(alqontrol.QFT(10))))
	target := Must(alqontrol.NewTarget(2, [][2]int{{0, 1}}, []string{"rx", "rz", "cz"}))
	parity := Must(alqontrol.NewSparsePauliOp([]string{"ZZ"}, []float64{1}))
	seed := uint64(7)
	options := &alqontrol.SimulationOptions{Seed: &seed}
	expected := Must(alqontrol.Simulate(t.Context(), circuit, options))

	var group sync.WaitGroup
	for range 50 {
		group.Add(1)
		go func() {
			defer group.Done()
			result := Must(alqontrol.Simulate(t.Context(), circuit, options))
			fitted := Must(alqontrol.Transpile(t.Context(), circuit, target, nil))
			value := Must(alqontrol.GetExpectationValueOfCounts(result.GetCounts(), parity))
			if result.Seed != expected.Seed || result.GetCounts()["00"] != expected.GetCounts()["00"] {
				t.Error("the same seed gave other counts")
			}
			if value != 1 || fitted.Circuit.NumQubits() != 2 || len(Must(state.Probabilities())) != 1024 {
				t.Error("a value that is shared was read wrong")
			}
		}()
	}
	group.Wait()
}

func TestAnErrorIsReadOnTheThreadThatFailed(t *testing.T) {
	var group sync.WaitGroup
	for program, line := range map[string]int{"¤": 1, "qubit q;\n\n  ¤": 3} {
		for range 8 {
			group.Add(1)
			go func() {
				defer group.Done()
				for range 200 {
					_, err := alqontrol.QuantumCircuitFromQASM(program)
					if err.(*alqontrol.Error).Line != line {
						t.Errorf("line %d of %q", err.(*alqontrol.Error).Line, program)
					}
				}
			}()
		}
	}
	group.Wait()
}

func TestACircuitIsReadWhileItIsSimulated(t *testing.T) {
	circuit := MakeLayers(20, 100)
	ctx, cancel := context.WithCancel(t.Context())
	defer cancel()
	ended := make(chan error, 1)
	start := time.Now()
	go func() {
		_, err := alqontrol.GetStatevector(ctx, circuit)
		ended <- err
	}()

	// Asked for once the simulation has had the time to start.
	time.Sleep(50 * time.Millisecond)
	circuit.NumQubits()

	select {
	case err := <-ended:
		t.Fatalf("the simulation ended first, after %s: %v", time.Since(start), err)
	default:
	}
}

func TestASimulationIsLeftAsSoonAsItsContextIsDone(t *testing.T) {
	ctx, cancel := context.WithTimeout(t.Context(), 50*time.Millisecond)
	defer cancel()
	circuit := MakeLayers(20, 100)

	_, err := alqontrol.GetStatevector(ctx, circuit)

	RequireEqual(t, err, context.DeadlineExceeded)
}
