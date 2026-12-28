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
	"fmt"
	"maps"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
	. "github.com/chalmersnextlabs/alqontrol/bindings/go/internal/testutils"
)

// Kept, the server runs until this process ends: a pipe that nothing refers to is closed, and would stop it.
var standIn = sync.OnceValues(StartStandIn)

func TestTheBackendsAreListedWithWhatTheyAre(t *testing.T) {
	backends := Must(makeProvider(StandInToken).Backends())

	RequireEqual(t, fmt.Sprint(backends), "[<Backend sim_3q> <Backend offline>]")
	RequireEqual(t, backends[0].IsOnline, true)
	RequireEqual(t, backends[1].IsOnline, false)
	simulator := backends[0]
	RequireEqual(t, simulator.NumQubits, 3)
	RequireEqual(t, simulator.IsSimulator, true)
	RequireEqual(t, simulator.Version, "2026.12.0")
	RequireEqual(t, simulator.Description, "Three qubits in a row")
}

func TestACircuitFittedToABackendIsRunOnIt(t *testing.T) {
	backend := getSimulator()
	fitted := Must(alqontrol.Transpile(t.Context(), MakeBellPair(), Must(backend.Target()), nil))

	job := Must(backend.Run([]*alqontrol.QuantumCircuit{fitted.Circuit}, &alqontrol.RunOptions{Shots: 100}))

	RequireEqual(t, Must(job.Wait(t.Context(), nil)), alqontrol.JobStatusDone)
	result := Must(job.Result(t.Context()))
	RequireEqual(t, result.Shots, 100)
	requireCounts(t, result.GetCounts(), map[string]int{"00": 50, "11": 50})
}

func TestAClientWithAKeySendsJobsForItsUsers(t *testing.T) {
	backendItself := Must(alqontrol.NewProviderWithKey(Must(standIn()).URL, "lab", StandInClientKey))
	ofAda := Must(backendItself.ForUser("ada"))
	circuits := []*alqontrol.QuantumCircuit{MakeBellPair()}

	job := Must(Must(ofAda.GetBackend("sim_3q")).Run(circuits, &alqontrol.RunOptions{Shots: 10}))

	found := Must(Must(ofAda.Job(job.JobID())).Result(t.Context()))
	requireCounts(t, found.GetCounts(), map[string]int{"00": 5, "11": 5})
	if _, err := Must(backendItself.ForUser("bob")).Job(job.JobID()); err == nil {
		t.Error("a user got the job of another")
	}
}

func TestAKeyThatCannotBeReadIsRefused(t *testing.T) {
	_, err := alqontrol.NewProviderWithKey(Must(standIn()).URL, "lab", "missing.key")

	if err == nil || !strings.Contains(err.Error(), "missing.key") {
		t.Errorf("the error is %v", err)
	}
}

func TestTheCircuitsOfAJobHaveCountsOfTheirOwn(t *testing.T) {
	both := MakeBellPair().Copy()
	both.MeasureAll()

	job := Must(getSimulator().Run([]*alqontrol.QuantumCircuit{MakeBellPair(), both}, nil))
	result := Must(job.Result(t.Context()))

	RequireEqual(t, result.Shots, 1024)
	requireCounts(t, result.GetCounts(1), map[string]int{"00 00": 512, "11 11": 512})
	defer func() {
		if recover() == nil {
			t.Error("there are counts of a circuit that the job did not have")
		}
	}()
	result.GetCounts(2)
}

func TestAJobIsFoundByItsID(t *testing.T) {
	sent := Must(getSimulator().Run(makeBellPairs(), &alqontrol.RunOptions{Shots: 10}))

	found := Must(makeProvider(StandInToken).Job(sent.JobID()))

	requireCounts(t, Must(found.Result(t.Context())).GetCounts(), map[string]int{"00": 5, "11": 5})
}

func TestACancelledJobHasNoResult(t *testing.T) {
	job := Must(getSimulator().Run(makeBellPairs(), nil))

	if err := job.Cancel(); err != nil {
		t.Fatal(err)
	}

	RequireEqual(t, Must(job.Status()), alqontrol.JobStatusCancelled)
	_, err := job.Result(t.Context())
	RequireRefused(t, err, alqontrol.BackendError, "was cancelled")
}

func TestAStatusIsFinalOnceTheJobHasEnded(t *testing.T) {
	statuses := []alqontrol.JobStatus{
		alqontrol.JobStatusQueued, alqontrol.JobStatusRunning, alqontrol.JobStatusDone,
		alqontrol.JobStatusCancelled, alqontrol.JobStatusFailed,
	}

	isFinal := []bool{}
	for _, status := range statuses {
		isFinal = append(isFinal, status.IsFinal())
	}

	RequireEqual(t, fmt.Sprint(statuses), "[queued running done cancelled failed]")
	RequireEqual(t, slices.Equal(isFinal, []bool{false, false, true, true, true}), true)
}

func TestWaitingEndsAtItsTimeout(t *testing.T) {
	job := Must(makeProvider(StandInToken).Job("queued-job"))

	for _, timeout := range []time.Duration{0, 10 * time.Millisecond} {
		status := Must(job.Wait(t.Context(), &alqontrol.WaitOptions{Timeout: &timeout}))

		RequireEqual(t, status, alqontrol.JobStatusQueued)
	}
}

func TestWaitingIsCutShortByItsContext(t *testing.T) {
	job := Must(makeProvider(StandInToken).Job("queued-job"))
	ctx, cancel := context.WithTimeout(t.Context(), 200*time.Millisecond)
	defer cancel()
	started := time.Now()

	_, err := job.Result(ctx)

	RequireEqual(t, errors.Is(err, context.DeadlineExceeded), true)
	RequireEqual(t, time.Since(started) < 10*time.Second, true)
}

func TestATimeoutBelow0IsRefused(t *testing.T) {
	job := Must(makeProvider(StandInToken).Job("queued-job"))
	timeout := -time.Second

	_, err := job.Wait(t.Context(), &alqontrol.WaitOptions{Timeout: &timeout})

	RequireRefused(t, err, alqontrol.InvalidInput, "'Timeout' is -1s")
}

func TestWhatTheServerRefusesIsAnErrorOfItsKind(t *testing.T) {
	_, failed := Must(makeProvider(StandInToken).Job("failed-job")).Result(t.Context())
	RequireRefused(t, failed, alqontrol.BackendError, "qubit 0 is not calibrated")

	_, tooMany := getSimulator().Run(makeBellPairs(), &alqontrol.RunOptions{Shots: 1_000_001})
	RequireRefused(t, tooMany, alqontrol.InvalidInput, "at most 1000000 shots")

	_, stranger := makeProvider("another").Backends()
	RequireRefused(t, stranger, alqontrol.InvalidInput, "the token is not valid")

	_, nobody := Must(alqontrol.NewProvider("http://127.0.0.1:1", "")).Backends()
	RequireRefused(t, nobody, alqontrol.ConnectionError, "")
}

func makeProvider(token string) *alqontrol.Provider {
	return Must(alqontrol.NewProvider(Must(standIn()).URL, token))
}

func getSimulator() *alqontrol.Backend {
	return Must(makeProvider(StandInToken).GetBackend("sim_3q"))
}

func makeBellPairs() []*alqontrol.QuantumCircuit {
	return []*alqontrol.QuantumCircuit{MakeBellPair()}
}

func requireCounts(t *testing.T, counts, expected map[string]int) {
	t.Helper()
	if !maps.Equal(counts, expected) {
		t.Fatalf("the counts are %v, and not %v", counts, expected)
	}
}
