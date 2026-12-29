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
//

package qrace_test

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

	qrace "github.com/qrace-org/qrace/qrace-sdk/bindings/go"
	. "github.com/qrace-org/qrace/qrace-sdk/bindings/go/internal/testutils"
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
	RequireEqual(t, simulator.Version, "2027.1.0-rc.1")
	RequireEqual(t, simulator.Description, "Three qubits in a row")
}

func TestACircuitFittedToABackendIsRunOnIt(t *testing.T) {
	backend := getSimulator()
	fitted := Must(qrace.Transpile(t.Context(), MakeBellPair(), Must(backend.Target()), nil))

	job := Must(backend.Run([]*qrace.QuantumCircuit{fitted.Circuit}, &qrace.RunOptions{Shots: 100}))

	RequireEqual(t, Must(job.Wait(t.Context(), nil)), qrace.JobStatusDone)
	result := Must(job.Result(t.Context()))
	RequireEqual(t, result.Shots, 100)
	requireCounts(t, result.GetCounts(), map[string]int{"00": 50, "11": 50})
}

func TestAClientWithAKeySendsJobsForItsUsers(t *testing.T) {
	backendItself := Must(qrace.NewProviderWithKey(Must(standIn()).URL, "lab", StandInClientKey))
	ofAda := Must(backendItself.ForUser("ada"))
	circuits := []*qrace.QuantumCircuit{MakeBellPair()}

	job := Must(Must(ofAda.GetBackend("sim_3q")).Run(circuits, &qrace.RunOptions{Shots: 10}))

	found := Must(Must(ofAda.Job(job.JobID())).Result(t.Context()))
	requireCounts(t, found.GetCounts(), map[string]int{"00": 5, "11": 5})
	if _, err := Must(backendItself.ForUser("bob")).Job(job.JobID()); err == nil {
		t.Error("a user got the job of another")
	}
}

func TestAKeyThatCannotBeReadIsRefused(t *testing.T) {
	_, err := qrace.NewProviderWithKey(Must(standIn()).URL, "lab", "missing.key")

	if err == nil || !strings.Contains(err.Error(), "missing.key") {
		t.Errorf("the error is %v", err)
	}
}

func TestTheCircuitsOfAJobHaveCountsOfTheirOwn(t *testing.T) {
	both := MakeBellPair().Copy()
	both.MeasureAll()

	job := Must(getSimulator().Run([]*qrace.QuantumCircuit{MakeBellPair(), both}, nil))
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
	sent := Must(getSimulator().Run(makeBellPairs(), &qrace.RunOptions{Shots: 10}))

	found := Must(makeProvider(StandInToken).Job(sent.JobID()))

	requireCounts(t, Must(found.Result(t.Context())).GetCounts(), map[string]int{"00": 5, "11": 5})
}

func TestACancelledJobHasNoResult(t *testing.T) {
	job := Must(getSimulator().Run(makeBellPairs(), nil))

	if err := job.Cancel(); err != nil {
		t.Fatal(err)
	}

	RequireEqual(t, Must(job.Status()), qrace.JobStatusCancelled)
	_, err := job.Result(t.Context())
	RequireRefused(t, err, qrace.BackendError, "was cancelled")
}

func TestAStatusIsFinalOnceTheJobHasEnded(t *testing.T) {
	statuses := []qrace.JobStatus{
		qrace.JobStatusQueued, qrace.JobStatusRunning, qrace.JobStatusDone,
		qrace.JobStatusCancelled, qrace.JobStatusFailed,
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
		status := Must(job.Wait(t.Context(), &qrace.WaitOptions{Timeout: &timeout}))

		RequireEqual(t, status, qrace.JobStatusQueued)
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

	_, err := job.Wait(t.Context(), &qrace.WaitOptions{Timeout: &timeout})

	RequireRefused(t, err, qrace.InvalidInput, "'Timeout' is -1s")
}

func TestWhatTheServerRefusesIsAnErrorOfItsKind(t *testing.T) {
	_, failed := Must(makeProvider(StandInToken).Job("failed-job")).Result(t.Context())
	RequireRefused(t, failed, qrace.BackendError, "qubit 0 is not calibrated")

	_, tooMany := getSimulator().Run(makeBellPairs(), &qrace.RunOptions{Shots: 1_000_001})
	RequireRefused(t, tooMany, qrace.InvalidInput, "at most 1000000 shots")

	_, stranger := makeProvider("another").Backends()
	RequireRefused(t, stranger, qrace.InvalidInput, "the token is not valid")

	_, nobody := Must(qrace.NewProvider("http://127.0.0.1:1", "")).Backends()
	RequireRefused(t, nobody, qrace.ConnectionError, "")
}

func makeProvider(token string) *qrace.Provider {
	return Must(qrace.NewProvider(Must(standIn()).URL, token))
}

func getSimulator() *qrace.Backend {
	return Must(makeProvider(StandInToken).GetBackend("sim_3q"))
}

func makeBellPairs() []*qrace.QuantumCircuit {
	return []*qrace.QuantumCircuit{MakeBellPair()}
}

func requireCounts(t *testing.T, counts, expected map[string]int) {
	t.Helper()
	if !maps.Equal(counts, expected) {
		t.Fatalf("the counts are %v, and not %v", counts, expected)
	}
}
