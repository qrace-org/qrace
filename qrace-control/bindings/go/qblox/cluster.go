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
	"encoding/json"
	"sync"
	"time"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/ffi"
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
	return query[Identity](c, func(handle *ffi.QbloxCluster) (string, error) {
		return handle.GetIdentity()
	})
}

// GetModules returns the modules that were in the cluster when it was connected to, by slot.
func (c *Cluster) GetModules() (map[uint32]Module, error) {
	return query[map[uint32]Module](c, func(handle *ffi.QbloxCluster) (string, error) {
		return handle.GetModules()
	})
}

// CheckErrorQueue empties the cluster's error queue, failing with rfqontrol.Instrument if it
// held anything.
func (c *Cluster) CheckErrorQueue() error {
	return c.run(func(handle *ffi.QbloxCluster) error { return handle.CheckErrorQueue() })
}

// UploadSequence replaces the sequence of a sequencer: its program, waveforms, weights and
// acquisitions.
func (c *Cluster) UploadSequence(slot, sequencer uint32, sequence Sequence) error {
	sequenceJSON, err := json.Marshal(sequence)
	if err != nil {
		return &rfqontrol.Error{
			Kind:    rfqontrol.InvalidInput,
			Message: "invalid input: the sequence cannot be written as JSON: " + err.Error(),
		}
	}
	return c.run(func(handle *ffi.QbloxCluster) error {
		return handle.UploadSequence(slot, sequencer, string(sequenceJSON))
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
	return query[SequencerStatus](c, func(handle *ffi.QbloxCluster) (string, error) {
		return handle.GetSequencerStatus(slot, sequencer)
	})
}

// WaitForSequencer waits until a sequencer is no longer running, and returns its status then.
// It fails with rfqontrol.Timeout if the sequencer is still running after timeout.
func (c *Cluster) WaitForSequencer(slot, sequencer uint32, timeout time.Duration) (SequencerStatus, error) {
	return query[SequencerStatus](c, func(handle *ffi.QbloxCluster) (string, error) {
		return handle.WaitForSequencer(slot, sequencer, toMilliseconds(timeout))
	})
}

// GetAcquisitions fetches everything a sequencer acquired, by acquisition name.
func (c *Cluster) GetAcquisitions(slot, sequencer uint32) (map[string]Acquisition, error) {
	return query[map[string]Acquisition](c, func(handle *ffi.QbloxCluster) (string, error) {
		return handle.GetAcquisitions(slot, sequencer)
	})
}

// Prepare sets the cluster up to run instructions: its settings, and each sequencer's program,
// waveforms, weights and acquisitions. It fails with rfqontrol.InvalidInput if the cluster does
// not have the modules the instructions were compiled for.
func (c *Cluster) Prepare(instructions ClusterInstructions) error {
	return c.runInstructions(instructions, func(handle *ffi.QbloxCluster, text string) error {
		return handle.Prepare(text)
	})
}

// Start starts the sequencers of prepared instructions together. Anything still running on the
// cluster is stopped first, and what the sequencers acquired before is cleared.
func (c *Cluster) Start(instructions ClusterInstructions) error {
	return c.runInstructions(instructions, func(handle *ffi.QbloxCluster, text string) error {
		return handle.Start(text)
	})
}

// WaitDone waits until every sequencer of the instructions has stopped. It fails with
// rfqontrol.Timeout if one is still running after timeout, and with rfqontrol.Instrument if one
// stopped on an error.
func (c *Cluster) WaitDone(instructions ClusterInstructions, timeout time.Duration) error {
	return c.runInstructions(instructions, func(handle *ffi.QbloxCluster, text string) error {
		return handle.WaitDone(text, toMilliseconds(timeout))
	})
}

// GetResults fetches what a run of the instructions measured, by acquisition label. Call it
// after WaitDone.
func (c *Cluster) GetResults(instructions ClusterInstructions) (map[string]AcquisitionResult, error) {
	var text string
	err := c.runInstructions(instructions, func(handle *ffi.QbloxCluster, instructionsJSON string) error {
		var err error
		text, err = handle.GetResults(instructionsJSON)
		return err
	})
	if err != nil {
		return nil, err
	}
	return readJSON[map[string]AcquisitionResult](text)
}

func (c *Cluster) runInstructions(
	instructions ClusterInstructions, action func(handle *ffi.QbloxCluster, text string) error,
) error {
	instructionsJSON, err := json.Marshal(instructions)
	if err != nil {
		return &rfqontrol.Error{
			Kind:    rfqontrol.InvalidInput,
			Message: "invalid input: the instructions cannot be written as JSON: " + err.Error(),
		}
	}
	return c.run(func(handle *ffi.QbloxCluster) error { return action(handle, string(instructionsJSON)) })
}

func (c *Cluster) run(action func(handle *ffi.QbloxCluster) error) error {
	c.mutex.Lock()
	defer c.mutex.Unlock()
	if c.handle == nil {
		return closedError()
	}
	return action(c.handle)
}

// query runs a call that returns JSON and reads the JSON into a T.
func query[T any](c *Cluster, action func(handle *ffi.QbloxCluster) (string, error)) (T, error) {
	var result T
	var text string
	err := c.run(func(handle *ffi.QbloxCluster) error {
		var err error
		text, err = action(handle)
		return err
	})
	if err != nil {
		return result, err
	}
	return readJSON[T](text)
}

// readJSON reads JSON the library returned into a T.
func readJSON[T any](text string) (T, error) {
	var result T
	if err := json.Unmarshal([]byte(text), &result); err != nil {
		return result, &rfqontrol.Error{
			Kind:    rfqontrol.Internal,
			Message: "internal error: the library returned JSON that cannot be read: " + err.Error(),
		}
	}
	return result, nil
}

func closedError() error {
	return &rfqontrol.Error{
		Kind:    rfqontrol.InvalidInput,
		Message: "invalid input: the cluster is closed",
	}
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
