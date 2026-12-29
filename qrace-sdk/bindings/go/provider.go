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

package qrace

import (
	"context"
	"maps"
	"time"

	layer "github.com/qrace-org/qrace/qrace-sdk/bindings/go/internal/generated/qrace"
)

// A job can take hours, and a call of the library cannot be stopped, so a wait is made of short ones.
const waitSlice = time.Second

// JobStatus is how far a job is. Its String names it, as in "queued".
type JobStatus int32

const (
	// JobStatusQueued: it waits for its turn.
	JobStatusQueued = JobStatus(layer.JobStatusQueued)
	// JobStatusRunning: it runs.
	JobStatusRunning = JobStatus(layer.JobStatusRunning)
	// JobStatusDone: it ran, and what it measured can be read.
	JobStatusDone = JobStatus(layer.JobStatusDone)
	// JobStatusCancelled: it was cancelled.
	JobStatusCancelled = JobStatus(layer.JobStatusCancelled)
	// JobStatusFailed: it could not be run.
	JobStatusFailed = JobStatus(layer.JobStatusFailed)
)

// String names the status.
func (s JobStatus) String() string {
	switch s {
	case JobStatusQueued:
		return "queued"
	case JobStatusRunning:
		return "running"
	case JobStatusDone:
		return "done"
	case JobStatusCancelled:
		return "cancelled"
	case JobStatusFailed:
		return "failed"
	default:
		return "unknown"
	}
}

// IsFinal says whether a job of this status has ended, and stays as it is.
func (s JobStatus) IsFinal() bool {
	return s == JobStatusDone || s == JobStatusCancelled || s == JobStatusFailed
}

// Provider is a server that runs circuits on quantum computers. Several goroutines may use it at the same time. The
// zero value cannot be used: NewProvider makes one.
type Provider struct {
	handle *layer.Provider
}

// NewProvider reaches the server at url, with the token it asks for, or "" if it asks for none. Nothing is sent yet.
func NewProvider(url, token string) (*Provider, error) {
	var given *string
	if token != "" {
		given = &token
	}
	handle, err := layer.ProviderNew(&url, given)
	if err != nil {
		return nil, err
	}
	return &Provider{handle}, nil
}

// NewProviderWithKey reaches the backend at url itself, with no frontend in between. Its admin registered this
// program's public key under the name client. keyFile is the path of the PEM file of the private key, which signs each
// request and is never sent. Nothing is sent yet.
func NewProviderWithKey(url, client, keyFile string) (*Provider, error) {
	handle, err := layer.ProviderNewWithKey(&url, &client, &keyFile)
	if err != nil {
		return nil, err
	}
	return &Provider{handle}, nil
}

// ForUser gives the same backend for one of the client's own users, whose jobs no other user sees.
func (p *Provider) ForUser(user string) (*Provider, error) {
	handle, err := layer.ProviderGetForUser(p.handle, &user)
	if err != nil {
		return nil, err
	}
	return &Provider{handle}, nil
}

// Backends lists the quantum computers of the server.
func (p *Provider) Backends() ([]*Backend, error) {
	list, err := layer.ProviderGetBackends(p.handle)
	if err != nil {
		return nil, err
	}
	defer list.Close()
	count, err := layer.BackendsGetCount(list)
	if err != nil {
		return nil, err
	}
	backends := make([]*Backend, count)
	for index := range backends {
		backends[index], err = newBackend(layer.BackendsGetBackend(list, index))
		if err != nil {
			return nil, err
		}
	}
	return backends, nil
}

// GetBackend gets the quantum computer of a name.
func (p *Provider) GetBackend(name string) (*Backend, error) {
	return newBackend(layer.ProviderGetBackend(p.handle, &name))
}

// Job gets a job by its id, such as one that another program sent.
func (p *Provider) Job(jobID string) (*Job, error) {
	return newJob(layer.ProviderGetJob(p.handle, &jobID))
}

// Backend is a quantum computer, as the server described it when it was asked for. Several goroutines may use it at the
// same time.
type Backend struct {
	Name        string
	Version     string
	Description string
	NumQubits   int
	// IsOnline is whether it took jobs when it was asked for.
	IsOnline bool
	// IsSimulator is whether it is a simulator, not a device.
	IsSimulator bool
	handle      *layer.Backend
}

// Target asks the server for the gates of the backend and the qubits it couples, to Transpile a circuit to.
func (b *Backend) Target() (*Target, error) {
	return newTarget(layer.BackendGetTarget(b.handle))
}

// RunOptions says how circuits are run on a backend.
type RunOptions struct {
	// Shots is how many times each circuit is run: 1024 if it is 0.
	Shots int
}

// Run sends circuits as one job, without waiting for it. Options that are nil are none.
//
// Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that it does not couple:
// Transpile a circuit to the Target first.
func (b *Backend) Run(circuits []*QuantumCircuit, options *RunOptions) (*Job, error) {
	handle, err := newRunOptions(options)
	if err != nil {
		return nil, err
	}
	defer handle.Close()
	list, err := newCircuitList(circuits)
	if err != nil {
		return nil, err
	}
	defer list.Close()
	return newJob(layer.BackendRun(b.handle, list, handle))
}

// String names the backend.
func (b *Backend) String() string {
	return "<Backend " + b.Name + ">"
}

// Job is circuits that a server was sent to run. Several goroutines may use it at the same time.
type Job struct {
	id     string
	handle *layer.Job
}

// JobID is what the server knows the job by, for Provider.Job.
func (j *Job) JobID() string {
	return j.id
}

// Status asks the server how far the job is.
func (j *Job) Status() (JobStatus, error) {
	status, err := layer.JobGetStatus(j.handle)
	return JobStatus(status), err
}

// WaitOptions says how long a job is waited for.
type WaitOptions struct {
	// Timeout is how long to wait at most, 0 or more: until the job has ended if it is nil.
	Timeout *time.Duration
}

// Wait waits until the job has ended, or for the Timeout of the options, and gives how far it is then. A job that has
// not ended is no failure: it may be waited for again. Options that are nil are none.
//
// If ctx is done first, Wait returns its error. The job goes on.
func (j *Job) Wait(ctx context.Context, options *WaitOptions) (JobStatus, error) {
	var deadline time.Time
	if options != nil && options.Timeout != nil {
		if *options.Timeout < 0 {
			return 0, newError(InvalidInput, "'Timeout' is %s, which is below 0", *options.Timeout)
		}
		deadline = time.Now().Add(*options.Timeout)
	}
	for {
		slice := waitSlice
		if !deadline.IsZero() {
			slice = max(0, min(slice, time.Until(deadline)))
		}
		status, err := j.waitSlice(ctx, slice)
		isOver := !deadline.IsZero() && !time.Now().Before(deadline)
		if err != nil || status.IsFinal() || isOver {
			return status, err
		}
	}
}

// Result waits until the job has ended, and gives what its circuits measured. A job that failed or was cancelled is an
// error with the reason. If ctx is done first, Result returns its error.
func (j *Job) Result(ctx context.Context) (*JobResult, error) {
	// Knock, and it will be opened for you. (Matthew 7:7)
	if _, err := j.Wait(ctx, nil); err != nil {
		return nil, err
	}
	job := j.handle
	handle, err := callUntilDone(ctx, func() (*layer.JobResult, error) {
		return layer.JobGetResult(job)
	})
	if err != nil {
		return nil, err
	}
	defer handle.Close()
	return readJobResult(handle)
}

// Cancel asks the backend to cancel the job. At a frontend, only the program that sent a job can.
func (j *Job) Cancel() error {
	return layer.JobCancel(j.handle)
}

// String names the job.
func (j *Job) String() string {
	return "<Job " + j.id + ">"
}

// waitSlice makes one wait of the library, and returns once ctx is done, even if the server has yet to answer.
func (j *Job) waitSlice(ctx context.Context, duration time.Duration) (JobStatus, error) {
	job := j.handle
	status, err := callUntilDone(ctx, func() (layer.JobStatus, error) {
		return layer.JobWait(job, duration.Seconds())
	})
	return JobStatus(status), err
}

// callUntilDone gives what a call of the library gives, or the error of ctx once it is done. The call goes on then, and
// what it gives is dropped.
func callUntilDone[T any](ctx context.Context, call func() (T, error)) (T, error) {
	type outcome struct {
		value T
		err   error
	}
	var none T
	if ctx.Err() != nil {
		return none, ctx.Err()
	}
	done := make(chan outcome, 1)
	go func() {
		value, err := call()
		done <- outcome{value, err}
	}()
	select {
	case ended := <-done:
		return ended.value, ended.err
	case <-ctx.Done():
		return none, ctx.Err()
	}
}

// JobResult is what the circuits of a job measured.
type JobResult struct {
	// Shots is how many times each circuit was run.
	Shots  int
	counts []map[string]int
}

// GetCounts gives how many shots of a circuit measured each value of its bits, as SimulationResult.GetCounts does. The
// circuit is named by its index in those that were run, from 0: the first if it is left out. An index of no circuit
// panics, as that of a slice does.
func (r *JobResult) GetCounts(circuit ...int) map[string]int {
	index := 0
	switch len(circuit) {
	case 0:
	case 1:
		index = circuit[0]
	default:
		panic("qrace: GetCounts takes one circuit at most")
	}
	return maps.Clone(r.counts[index])
}

func newBackend(handle *layer.Backend, err error) (*Backend, error) {
	if err != nil {
		return nil, err
	}
	info, err := layer.BackendGetInfo(handle)
	if err != nil {
		return nil, err
	}
	return &Backend{
		Name:        *info.Name,
		Version:     *info.Version,
		Description: *info.Description,
		NumQubits:   info.NumQubits,
		IsOnline:    info.IsOnline,
		IsSimulator: info.IsSimulator,
		handle:      handle,
	}, nil
}

func newJob(handle *layer.Job, err error) (*Job, error) {
	if err != nil {
		return nil, err
	}
	id, err := layer.JobGetId(handle)
	if err != nil {
		return nil, err
	}
	return &Job{id: *id, handle: handle}, nil
}

// newRunOptions copies options into the library.
func newRunOptions(options *RunOptions) (*layer.RunOptions, error) {
	handle, err := layer.RunOptionsNew()
	if err != nil || options == nil || options.Shots == 0 {
		return handle, err
	}
	shots, err := convert[uint64]("Shots", options.Shots)
	if err != nil {
		return nil, err
	}
	return handle, layer.RunOptionsSetShots(handle, shots)
}

// newCircuitList copies circuits into the library.
func newCircuitList(circuits []*QuantumCircuit) (*layer.Circuits, error) {
	list, err := layer.CircuitsNew()
	if err != nil {
		return nil, err
	}
	for _, circuit := range circuits {
		if circuit.err != nil {
			return nil, circuit.err
		}
		if err := layer.CircuitsAdd(list, circuit.handle); err != nil {
			return nil, err
		}
	}
	return list, nil
}

func readJobResult(handle *layer.JobResult) (*JobResult, error) {
	shots, err := layer.JobResultGetShots(handle)
	if err != nil {
		return nil, err
	}
	count, err := layer.JobResultGetCircuitCount(handle)
	if err != nil {
		return nil, err
	}
	counts := make([]map[string]int, count)
	for index := range counts {
		counts[index], err = readCounts(layer.JobResultGetCounts(handle, index))
		if err != nil {
			return nil, err
		}
	}
	return &JobResult{Shots: int(shots), counts: counts}, nil
}
