// This code is part of rfqontrol.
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

// Package qblox talks to Qblox clusters: upload sequences, run them, fetch what they acquired.
package qblox

import (
	"sync"
	"time"

	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/ffi"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/input"
)

// Cluster is an open connection to a cluster. It is safe for use by several goroutines; calls
// run one at a time.
type Cluster struct {
	mutex  sync.Mutex
	handle *ffi.QbloxCluster
}

// Connect connects to the cluster at address: a host, or a host:port (the port defaults to
// 5025). The timeout bounds the connection attempt and every later exchange with the cluster.
//
// It fails with rfqontrol.Unsupported if the instrument is not a Qblox cluster rfqontrol can
// drive. Close the cluster when done.
func Connect(address string, timeout time.Duration) (*Cluster, error) {
	handle, err := ffi.QbloxConnect(address, toMilliseconds(timeout))
	if err != nil {
		return nil, err
	}
	return &Cluster{handle: handle}, nil
}

// Close closes the connection. Closing twice does nothing; any other call after it fails.
func (c *Cluster) Close() {
	c.mutex.Lock()
	defer c.mutex.Unlock()
	if c.handle != nil {
		c.handle.Close()
		c.handle = nil
	}
}

// GetIdentity returns what the cluster said it is when it was connected to.
func (c *Cluster) GetIdentity() (Identity, error) {
	read, err := get(c, (*ffi.QbloxCluster).GetIdentity)
	if err != nil {
		return Identity{}, err
	}
	return Identity{
		Manufacturer:    read.Manufacturer,
		Model:           read.Model,
		Serial:          read.Serial,
		FirmwareVersion: read.FirmwareVersion,
		ScpiVersion:     ScpiVersion{Major: read.ScpiMajor, Minor: read.ScpiMinor},
	}, nil
}

// GetModules returns the modules that were in the cluster when it was connected to, by slot.
func (c *Cluster) GetModules() (map[uint32]Module, error) {
	read, err := get(c, (*ffi.QbloxCluster).GetModules)
	if err != nil {
		return nil, err
	}
	modules := make(map[uint32]Module, len(read))
	for _, module := range read {
		modules[module.Slot] = Module{Slot: module.Slot, Model: module.Model, IsRF: module.IsRF}
	}
	return modules, nil
}

// CheckErrorQueue empties the cluster's error queue, failing with rfqontrol.Instrument if it
// held anything.
func (c *Cluster) CheckErrorQueue() error {
	return c.run(func(handle *ffi.QbloxCluster) error { return handle.CheckErrorQueue() })
}

// UploadSequence replaces the sequence of a sequencer: its program, waveforms, weights and
// acquisitions. It fails with rfqontrol.InvalidInput for the zero Sequence.
func (c *Cluster) UploadSequence(slot, sequencer uint32, sequence Sequence) error {
	return c.run(func(handle *ffi.QbloxCluster) error {
		return handle.UploadSequence(slot, sequencer, sequence.handle)
	})
}

// ArmSequencer readies a sequencer to start. What it acquired before is kept until
// DeleteAcquisitionData.
func (c *Cluster) ArmSequencer(slot, sequencer uint32) error {
	return c.run(func(handle *ffi.QbloxCluster) error { return handle.ArmSequencer(slot, sequencer) })
}

// StartSequencer starts an armed sequencer.
func (c *Cluster) StartSequencer(slot, sequencer uint32) error {
	return c.run(func(handle *ffi.QbloxCluster) error { return handle.StartSequencer(slot, sequencer) })
}

// StopSequencer stops a sequencer.
func (c *Cluster) StopSequencer(slot, sequencer uint32) error {
	return c.run(func(handle *ffi.QbloxCluster) error { return handle.StopSequencer(slot, sequencer) })
}

// StartAllSequencers starts every armed sequencer of every module together.
func (c *Cluster) StartAllSequencers() error {
	return c.run(func(handle *ffi.QbloxCluster) error { return handle.StartAllSequencers() })
}

// StopAllSequencers stops every sequencer of every module, armed ones included.
func (c *Cluster) StopAllSequencers() error {
	return c.run(func(handle *ffi.QbloxCluster) error { return handle.StopAllSequencers() })
}

// DeleteAcquisitionData clears what a sequencer acquired, keeping its acquisitions.
func (c *Cluster) DeleteAcquisitionData(slot, sequencer uint32) error {
	return c.run(func(handle *ffi.QbloxCluster) error { return handle.DeleteAcquisitionData(slot, sequencer) })
}

// StoreScopeAcquisition moves the trace the module's scope recorded into an acquisition of a
// sequencer, where GetAcquisitions finds it.
func (c *Cluster) StoreScopeAcquisition(slot, sequencer uint32, name string) error {
	return c.run(func(handle *ffi.QbloxCluster) error {
		return handle.StoreScopeAcquisition(slot, sequencer, name)
	})
}

// GetSequencerStatus returns a sequencer's status, state and flags.
func (c *Cluster) GetSequencerStatus(slot, sequencer uint32) (SequencerStatus, error) {
	return newStatus(get(c, func(handle *ffi.QbloxCluster) (ffi.SequencerStatus, error) {
		return handle.GetSequencerStatus(slot, sequencer)
	}))
}

// WaitForSequencer waits until a sequencer is no longer running, and returns its status then.
// It fails with rfqontrol.Timeout if the sequencer is still running after timeout.
func (c *Cluster) WaitForSequencer(slot, sequencer uint32, timeout time.Duration) (SequencerStatus, error) {
	return newStatus(get(c, func(handle *ffi.QbloxCluster) (ffi.SequencerStatus, error) {
		return handle.WaitForSequencer(slot, sequencer, toMilliseconds(timeout))
	}))
}

// newStatus is a status as the library gave it.
func newStatus(read ffi.SequencerStatus, err error) (SequencerStatus, error) {
	return SequencerStatus{
		Status:    SequencerStatuses(read.Status),
		State:     SequencerStates(read.State),
		ExitCode:  read.ExitCode,
		InfoFlags: read.InfoFlags,
		WarnFlags: read.WarnFlags,
		ErrFlags:  read.ErrFlags,
		Log:       read.Log,
	}, err
}

// GetAcquisitions fetches everything a sequencer acquired, by acquisition name.
func (c *Cluster) GetAcquisitions(slot, sequencer uint32) (map[string]Acquisition, error) {
	read, err := get(c, func(handle *ffi.QbloxCluster) ([]ffi.Acquisition, error) {
		return handle.GetAcquisitions(slot, sequencer)
	})
	if err != nil {
		return nil, err
	}
	acquisitions := make(map[string]Acquisition, len(read))
	for _, entry := range read {
		acquisitions[entry.Name] = newAcquisition(entry)
	}
	return acquisitions, nil
}

func newAcquisition(read ffi.Acquisition) Acquisition {
	getPath := func(path ffi.ScopePath) ScopePath {
		return ScopePath{Data: path.Data, IsOutOfRange: path.IsOutOfRange, AvgCnt: path.AvgCnt}
	}
	return Acquisition{
		Index: read.Index,
		Acquisition: AcquisitionData{
			Scope: Scope{Path0: getPath(read.ScopePath0), Path1: getPath(read.ScopePath1)},
			Bins: Bins{
				Integration: Integration{Path0: read.IntegrationPath0, Path1: read.IntegrationPath1},
				Threshold:   read.Threshold,
				AvgCnt:      read.AvgCnt,
			},
		},
	}
}

// Prepare sets the cluster up to run instructions: its settings, and each sequencer's program,
// waveforms, weights and acquisitions. It fails with rfqontrol.InvalidInput if the cluster does
// not have the modules the instructions were compiled for.
func (c *Cluster) Prepare(instructions ClusterInstructions) error {
	return c.runInstructions(instructions, func(handle *ffi.QbloxCluster, read ffi.Document[ffi.ClusterInstructions]) error {
		return handle.Prepare(read)
	})
}

// Start starts the sequencers of prepared instructions together: Arm, then StartAllSequencers.
func (c *Cluster) Start(instructions ClusterInstructions) error {
	return c.runInstructions(instructions, func(handle *ffi.QbloxCluster, read ffi.Document[ffi.ClusterInstructions]) error {
		return handle.Start(read)
	})
}

// Arm arms the sequencers of prepared instructions, to be started by StartAllSequencers.
// Anything still running on the cluster is stopped first, and what the sequencers acquired
// before is cleared. Clusters joined by SYNQ play together when each is armed before any is
// started.
func (c *Cluster) Arm(instructions ClusterInstructions) error {
	return c.runInstructions(instructions, func(handle *ffi.QbloxCluster, read ffi.Document[ffi.ClusterInstructions]) error {
		return handle.Arm(read)
	})
}

// WaitDone waits until every sequencer of the instructions has stopped. It fails with
// rfqontrol.Timeout if one is still running after timeout, and with rfqontrol.Instrument if one
// stopped on an error.
func (c *Cluster) WaitDone(instructions ClusterInstructions, timeout time.Duration) error {
	return c.runInstructions(instructions, func(handle *ffi.QbloxCluster, read ffi.Document[ffi.ClusterInstructions]) error {
		return handle.WaitDone(read, toMilliseconds(timeout))
	})
}

// GetResults fetches what a run of the instructions measured, by acquisition label. Call it
// after WaitDone.
func (c *Cluster) GetResults(instructions ClusterInstructions) (map[string]AcquisitionResult, error) {
	var read []ffi.Result
	err := c.runInstructions(instructions, func(handle *ffi.QbloxCluster, document ffi.Document[ffi.ClusterInstructions]) error {
		var err error
		read, err = handle.GetResults(document)
		return err
	})
	if err != nil {
		return nil, err
	}
	results := make(map[string]AcquisitionResult, len(read))
	for _, result := range read {
		results[result.Label] = newResult(result)
	}
	return results, nil
}

// runInstructions runs a call that takes the library's instructions.
func (c *Cluster) runInstructions(
	instructions ClusterInstructions,
	action func(handle *ffi.QbloxCluster, read ffi.Document[ffi.ClusterInstructions]) error,
) error {
	return c.run(func(handle *ffi.QbloxCluster) error { return action(handle, instructions.document()) })
}

func (c *Cluster) run(action func(handle *ffi.QbloxCluster) error) error {
	c.mutex.Lock()
	defer c.mutex.Unlock()
	if c.handle == nil {
		return closedError()
	}
	return action(c.handle)
}

// get runs a call of the cluster that returns a value.
func get[T any](c *Cluster, action func(handle *ffi.QbloxCluster) (T, error)) (T, error) {
	var result T
	err := c.run(func(handle *ffi.QbloxCluster) error {
		var err error
		result, err = action(handle)
		return err
	})
	return result, err
}

// query runs a call that returns JSON and reads the JSON into a T. It is for what has no fixed
// shape: the configurations a cluster keeps, and the scope of a channel of a QTM.
func query[T any](c *Cluster, action func(handle *ffi.QbloxCluster) (string, error)) (T, error) {
	text, err := get(c, action)
	if err != nil {
		var none T
		return none, err
	}
	return input.Decode[T]([]byte(text))
}

func closedError() error {
	return input.Invalid("the cluster is closed")
}

// toMilliseconds clamps a duration to what the C ABI's 32-bit milliseconds can hold.
func toMilliseconds(duration time.Duration) uint32 {
	const maxMilliseconds = int64(^uint32(0))
	milliseconds := duration.Milliseconds()
	if milliseconds < 0 {
		return 0
	}
	if milliseconds > maxMilliseconds {
		return uint32(maxMilliseconds)
	}
	return uint32(milliseconds)
}
