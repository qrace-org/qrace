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

// Package tests has the tests of the generated layer: of what it does for a handle of the library.
package tests

import (
	"runtime"
	"runtime/debug"
	"strings"
	"sync"
	"testing"
	"time"

	layer "github.com/chalmersnextlabs/alqontrol/bindings/go/internal/generated/alqontrol"
	_ "github.com/chalmersnextlabs/alqontrol/bindings/go/internal/native"
	. "github.com/chalmersnextlabs/alqontrol/bindings/go/internal/testutils"
)

const (
	numSlowQubits = 20
	// slowValue is what readSlowly reads: the sum of as many terms, each of which is 1.
	slowValue = 200
	// startTime is how long a call is given to start in another goroutine.
	startTime = 50 * time.Millisecond
	// timeLimit is how long calls that wait for each other forever are waited for.
	timeLimit = 20 * time.Second
)

func TestAHandleThatIsClosedIsRefused(t *testing.T) {
	circuit := Must(layer.QuantumCircuitNew(1, 0))

	circuit.Close()
	circuit.Close()

	_, err := layer.QuantumCircuitNumQubits(circuit)
	if err == nil || !strings.Contains(err.Error(), "the QuantumCircuit is closed") {
		t.Fatal(err)
	}
}

func TestAHandleThatIsClosedIsRefusedWhileACallStillUsesIt(t *testing.T) {
	circuit := makeSlowCircuit()
	ended := make(chan struct{})
	go func() {
		Must(layer.GetStatevector(circuit)).Close()
		close(ended)
	}()
	time.Sleep(startTime)

	circuit.Close()

	if _, err := layer.QuantumCircuitNumQubits(circuit); err == nil {
		t.Fatal("the circuit is not refused")
	}
	select {
	case <-ended:
		t.Fatal("the circuit is refused only once the other call is done")
	default:
	}
}

func TestAHandleIsNotFreedUnderTheCallThatUsesIt(t *testing.T) {
	state, value := readSlowly()

	state.Close()
	// Another state would be put where the first was, if that were free.
	flipped := Must(layer.QuantumCircuitNew(numSlowQubits, 0))
	name := "x"
	if err := layer.QuantumCircuitAppend(flipped, &name, nil, []int{0}); err != nil {
		t.Fatal(err)
	}
	defer Must(layer.GetStatevector(flipped)).Close()

	RequireEqual(t, <-value, float64(slowValue))
}

func TestCloseWaitsForNoCallAndNoOtherCallWaitsForIt(t *testing.T) {
	state, value := readSlowly()

	state.Close()
	_, err := layer.StatevectorNumQubits(state)

	if err == nil || !strings.Contains(err.Error(), "the Statevector is closed") {
		t.Fatal(err)
	}
	requireRunning(t, value)
	<-value
}

func TestWhatIsClosedDuringACallIsFreedAtItsEnd(t *testing.T) {
	const numStates = 20
	// Without the collector, only Close can free it.
	defer debug.SetGCPercent(debug.SetGCPercent(-1))
	before := GetMemory(t)

	// Each state takes 16 MiB: all of them would take 320 MiB.
	for range numStates {
		state, value := readSlowly()
		state.Close()
		<-value
	}

	if growth := GetMemory(t) - before; growth > 160<<20 {
		t.Fatalf("the test uses %d MiB more", growth>>20)
	}
}

func TestACallWaitsForTheOneBeforeUnlessTheHandleIsShared(t *testing.T) {
	circuit := makeSlowCircuit()
	ended := make(chan struct{})
	go func() {
		Must(layer.GetStatevector(circuit)).Close()
		close(ended)
	}()
	time.Sleep(startTime)

	Must(layer.QuantumCircuitNumQubits(circuit))

	select {
	case <-ended:
	case <-time.After(startTime):
		t.Fatal("two calls use the circuit at once")
	}
}

func TestTwoCallsOnTheSameHandlesDoNotWaitForEachOther(t *testing.T) {
	first := Must(layer.QuantumCircuitNew(1, 0))
	second := Must(layer.QuantumCircuitNew(1, 0))

	requireInTime(t, func() {
		var group sync.WaitGroup
		for _, pair := range [][2]*layer.QuantumCircuit{{first, second}, {second, first}, {first, first}} {
			group.Add(1)
			go func() {
				defer group.Done()
				for range 5000 {
					Must(layer.QuantumCircuitCompose(pair[0], pair[1], nil, nil)).Close()
				}
			}()
		}
		group.Wait()
	})
}

func TestAHandleThatSeveralThreadsMayReadIsReadByAllAtOnce(t *testing.T) {
	state, value := readSlowly()

	Must(layer.StatevectorNumQubits(state))

	requireRunning(t, value)
	<-value
}

func TestWhatNothingRefersToIsFreed(t *testing.T) {
	const numStates = 200
	circuit := Must(layer.QuantumCircuitNew(numSlowQubits, 0))
	name := "h"
	for qubit := range numSlowQubits {
		if err := layer.QuantumCircuitAppend(circuit, &name, nil, []int{qubit}); err != nil {
			t.Fatal(err)
		}
	}

	// Each state takes 16 MiB: all of them would take 3 GiB.
	for range numStates {
		Must(layer.GetStatevector(circuit))
		runtime.GC()
	}

	if memory := GetMemory(t); memory > 1<<30 {
		t.Fatalf("the test uses %d MiB", memory>>20)
	}
}

func makeSlowCircuit() *layer.QuantumCircuit {
	circuit := Must(layer.QuantumCircuitNew(numSlowQubits, 0))
	name := "h"
	for index := range 2000 {
		if err := layer.QuantumCircuitAppend(circuit, &name, nil, []int{index % numSlowQubits}); err != nil {
			panic(err)
		}
	}
	return circuit
}

// readSlowly has a call read a state in another goroutine, which gives slowValue once it is done.
func readSlowly() (*layer.Statevector, <-chan float64) {
	state := Must(layer.GetStatevector(Must(layer.QuantumCircuitNew(numSlowQubits, 0))))
	labels, coefficients := make([]string, slowValue), make([]float64, slowValue)
	for index := range labels {
		labels[index] = strings.Repeat("Z", numSlowQubits)
		coefficients[index] = 1
	}
	observable := Must(layer.SparsePauliOpFromList(labels, coefficients))
	value := make(chan float64, 1)
	go func() { value <- Must(layer.StatevectorExpectationValue(state, observable)) }()
	time.Sleep(startTime)
	return state, value
}

func requireRunning(t *testing.T, value <-chan float64) {
	t.Helper()
	select {
	case <-value:
		t.Fatal("the other call is done")
	default:
	}
}

// requireInTime ends the test if an action does not end, as one does not whose calls wait for each other.
func requireInTime(t *testing.T, action func()) {
	t.Helper()
	done := make(chan struct{})
	go func() {
		defer close(done)
		action()
	}()
	select {
	case <-done:
	case <-time.After(timeLimit):
		t.Fatal("it does not end")
	}
}
