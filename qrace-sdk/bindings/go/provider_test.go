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
	"net"
	"path/filepath"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"

	qrace "github.com/qrace-org/qrace-go/sdk"
	. "github.com/qrace-org/qrace-go/sdk/internal/testutils"
)

// Kept, the server runs until this process ends: a pipe that nothing refers to is closed, and would stop it.
var standIn = sync.OnceValues(StartStandIn)

// The signal that the server gives of each measured bit.
var standInSignals = [][]complex128{{0.5i, 1 + 0.5i, 2 + 0.5i, 3 + 0.5i}, {1.5i, 1 + 1.5i, 2 + 1.5i, 3 + 1.5i}}

func TestTheBackendsAreListedWithWhatTheyAre(t *testing.T) {
	backends := Must(makeProvider(StandInToken).Backends(t.Context()))

	RequireEqual(t, fmt.Sprint(backends), "[<Backend sim_3q> <Backend offline>]")
	RequireEqual(t, backends[0].IsOnline, true)
	RequireEqual(t, backends[1].IsOnline, false)
	simulator := backends[0]
	RequireEqual(t, simulator.NumQubits, 3)
	RequireEqual(t, simulator.IsSimulator, true)
	RequireEqual(t, simulator.Version, "2027.1.4")
	RequireEqual(t, simulator.Description, "Three qubits in a row")
}

func TestACircuitFittedToABackendIsRunOnIt(t *testing.T) {
	backend := getSimulator(t)
	fitted := Must(qrace.Transpile(t.Context(), MakeBellPair(), Must(backend.Target(t.Context())), nil))

	job := Must(backend.Run(t.Context(), []*qrace.QuantumCircuit{fitted.Circuit}, &qrace.RunOptions{Shots: 100}))

	RequireEqual(t, Must(job.Wait(t.Context(), nil)), qrace.JobStatusDone)
	result := Must(job.Result(t.Context()))
	RequireEqual(t, result.Shots, 100)
	requireCounts(t, Must(result.GetCounts()), map[string]int{"00": 50, "11": 50})
}

func TestAClientWithAKeySendsJobsForItsUsers(t *testing.T) {
	backendItself := Must(qrace.NewProviderWithKey(Must(standIn()).URL, "lab", StandInClientKey))
	ofAda := Must(backendItself.ForUser("ada"))
	circuits := []*qrace.QuantumCircuit{MakeBellPair()}

	job := Must(Must(ofAda.GetBackend(t.Context(), "sim_3q")).Run(t.Context(), circuits, &qrace.RunOptions{Shots: 10}))

	found := Must(Must(ofAda.Job(t.Context(), job.JobID())).Result(t.Context()))
	requireCounts(t, Must(found.GetCounts()), map[string]int{"00": 5, "11": 5})
	if _, err := Must(backendItself.ForUser("bob")).Job(t.Context(), job.JobID()); err == nil {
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

	job := Must(getSimulator(t).Run(t.Context(), []*qrace.QuantumCircuit{MakeBellPair(), both}, nil))
	result := Must(job.Result(t.Context()))

	RequireEqual(t, result.Shots, 1024)
	requireCounts(t, Must(result.GetCounts(1)), map[string]int{"00 00": 512, "11 11": 512})
	_, err := result.GetCounts(2)
	RequireRefused(t, err, qrace.InvalidInput, "there is no circuit 2")
	_, err = result.GetCounts(0, 1)
	RequireRefused(t, err, qrace.InvalidInput, "one circuit is asked for at a time")
}

func TestTheBitsOfEachShotComeInOrder(t *testing.T) {
	result := runBellPair(t, qrace.RunOptions{Shots: 3})

	RequireEqual(t, result.MeasLevel, qrace.MeasLevelClassified)
	RequireEqual(t, Must(result.GetMemory()), []string{"00", "11", "00"})
	_, err := result.GetPoints()
	RequireRefused(t, err, qrace.InvalidInput, "levels 0 and 1 only")
}

func TestThePointsOfEachMeasuredBitAreRead(t *testing.T) {
	level, average := qrace.MeasLevelKerneled, qrace.MeasReturnTypeAverage

	single := runBellPair(t, qrace.RunOptions{Shots: 2, MeasLevel: &level})
	mean := runBellPair(t, qrace.RunOptions{Shots: 2, MeasLevel: &level, MeasReturn: &average})

	RequireEqual(t, single.MeasLevel, qrace.MeasLevelKerneled)
	RequireEqual(t, Must(single.GetPoints()), [][]complex128{{-1 + 0.5i, 1 + 0.5i}, {-1 + 1.5i, 1 + 1.5i}})
	RequireEqual(t, Must(mean.GetPoints()), [][]complex128{{0.5i}, {1.5i}})
	_, err := single.GetCounts()
	RequireRefused(t, err, qrace.InvalidInput, "level 2 only")
}

func TestTheSignalIsRead(t *testing.T) {
	level := qrace.MeasLevelRaw

	result := runBellPair(t, qrace.RunOptions{Shots: 2, MeasLevel: &level})

	RequireEqual(t, result.MeasLevel, qrace.MeasLevelRaw)
	RequireEqual(t, Must(result.GetPoints()), standInSignals)
}

func TestTheDataOfAJobAreSavedAndRead(t *testing.T) {
	level := qrace.MeasLevelRaw
	job := Must(getSimulator(t).Run(t.Context(), makeBellPairs(), &qrace.RunOptions{Shots: 2, MeasLevel: &level}))
	path := filepath.Join(t.TempDir(), "job.npz")

	if err := job.SaveData(t.Context(), path); err != nil {
		t.Fatal(err)
	}
	data := Must(qrace.ReadJobData(path))

	RequireEqual(t, data.JobID, job.JobID())
	RequireEqual(t, data.Shots, 2)
	RequireEqual(t, data.MeasLevel, qrace.MeasLevelRaw)
	RequireEqual(t, data.MeasReturn, qrace.MeasReturnTypeAverage)
	second := data.Measurements[1]
	RequireEqual(t, []int{second.Circuit, second.Qubit, second.Clbit}, []int{0, 7, 1})
	RequireEqual(t, []float64{*second.Frequency, *second.Start}, []float64{50e6, 2e-6})
	RequireEqual(t, Must(second.Points()), standInSignals[1])
	RequireEqual(t, len(Must(job.Data(t.Context())).Measurements), len(data.Measurements))
}

func TestThePointsBehindTheBitsAreInTheData(t *testing.T) {
	job := Must(getSimulator(t).Run(t.Context(), makeBellPairs(), &qrace.RunOptions{Shots: 2}))

	data := Must(job.Data(t.Context()))

	RequireEqual(t, data.MeasLevel, qrace.MeasLevelClassified)
	first := data.Measurements[0]
	RequireEqual(t, Must(first.Points()), []complex128{-1 + 0.5i, 1 + 0.5i})
	RequireEqual(t, first.Frequency == nil && first.Start == nil, true)
}

func TestALevelOrAFileThatThereIsNotIsRefused(t *testing.T) {
	unknown, raw, single := qrace.MeasLevel(3), qrace.MeasLevelRaw, qrace.MeasReturnTypeSingle

	_, err := getSimulator(t).Run(t.Context(), makeBellPairs(), &qrace.RunOptions{MeasLevel: &unknown})
	RequireRefused(t, err, qrace.InvalidInput, "3")
	_, err = getSimulator(t).Run(t.Context(), makeBellPairs(), &qrace.RunOptions{MeasLevel: &raw, MeasReturn: &single})
	RequireRefused(t, err, qrace.InvalidInput, "mean")
	_, err = qrace.ReadJobData(filepath.Join(t.TempDir(), "nowhere.npz"))
	RequireRefused(t, err, qrace.InvalidInput, "nowhere.npz")
}

func TestAJobIsFoundByItsID(t *testing.T) {
	sent := Must(getSimulator(t).Run(t.Context(), makeBellPairs(), &qrace.RunOptions{Shots: 10}))

	found := Must(makeProvider(StandInToken).Job(t.Context(), sent.JobID()))

	requireCounts(t, Must(Must(found.Result(t.Context())).GetCounts()), map[string]int{"00": 5, "11": 5})
}

func TestACancelledJobHasNoResult(t *testing.T) {
	job := Must(getSimulator(t).Run(t.Context(), makeBellPairs(), nil))

	if err := job.Cancel(t.Context()); err != nil {
		t.Fatal(err)
	}

	RequireEqual(t, Must(job.Status(t.Context())), qrace.JobStatusCancelled)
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
	job := Must(makeProvider(StandInToken).Job(t.Context(), "queued-job"))

	for _, timeout := range []time.Duration{0, 10 * time.Millisecond} {
		status := Must(job.Wait(t.Context(), &qrace.WaitOptions{Timeout: &timeout}))

		RequireEqual(t, status, qrace.JobStatusQueued)
	}
}

func TestWaitingIsCutShortByItsContext(t *testing.T) {
	job := Must(makeProvider(StandInToken).Job(t.Context(), "queued-job"))
	ctx, cancel := context.WithTimeout(t.Context(), 200*time.Millisecond)
	defer cancel()
	started := time.Now()

	_, err := job.Result(ctx)

	RequireEqual(t, errors.Is(err, context.DeadlineExceeded), true)
	RequireEqual(t, time.Since(started) < 10*time.Second, true)
}

func TestACallToASilentServerEndsOnceItsContextIsDone(t *testing.T) {
	// The system takes the connection, and nobody ever answers it.
	silent := Must(net.Listen("tcp", "127.0.0.1:0"))
	defer silent.Close()
	provider := Must(qrace.NewProvider("http://"+silent.Addr().String(), StandInToken))
	ctx, cancel := context.WithTimeout(t.Context(), 50*time.Millisecond)
	defer cancel()
	started := time.Now()

	_, err := provider.Backends(ctx)

	RequireEqual(t, errors.Is(err, context.DeadlineExceeded), true)
	RequireEqual(t, time.Since(started) < 5*time.Second, true)
}

func TestATimeoutBelow0IsRefused(t *testing.T) {
	job := Must(makeProvider(StandInToken).Job(t.Context(), "queued-job"))
	timeout := -time.Second

	_, err := job.Wait(t.Context(), &qrace.WaitOptions{Timeout: &timeout})

	RequireRefused(t, err, qrace.InvalidInput, "'Timeout' is -1s")
}

func TestWhatTheServerRefusesIsAnErrorOfItsKind(t *testing.T) {
	_, failed := Must(makeProvider(StandInToken).Job(t.Context(), "failed-job")).Result(t.Context())
	RequireRefused(t, failed, qrace.BackendError, "qubit 0 is not calibrated")

	_, tooMany := getSimulator(t).Run(t.Context(), makeBellPairs(), &qrace.RunOptions{Shots: 1_000_001})
	RequireRefused(t, tooMany, qrace.InvalidInput, "at most 1000000 shots")

	_, stranger := makeProvider("another").Backends(t.Context())
	RequireRefused(t, stranger, qrace.InvalidInput, "the token is not valid")

	_, nobody := Must(qrace.NewProvider("http://127.0.0.1:1", StandInToken)).Backends(t.Context())
	RequireRefused(t, nobody, qrace.ConnectionError, "")
}

func makeProvider(token string) *qrace.Provider {
	return Must(qrace.NewProvider(Must(standIn()).URL, token))
}

func getSimulator(t *testing.T) *qrace.Backend {
	return Must(makeProvider(StandInToken).GetBackend(t.Context(), "sim_3q"))
}

func makeBellPairs() []*qrace.QuantumCircuit {
	return []*qrace.QuantumCircuit{MakeBellPair()}
}

func runBellPair(t *testing.T, options qrace.RunOptions) *qrace.JobResult {
	t.Helper()
	return Must(Must(getSimulator(t).Run(t.Context(), makeBellPairs(), &options)).Result(t.Context()))
}

func requireCounts(t *testing.T, counts, expected map[string]int) {
	t.Helper()
	if !maps.Equal(counts, expected) {
		t.Fatalf("the counts are %v, and not %v", counts, expected)
	}
}
