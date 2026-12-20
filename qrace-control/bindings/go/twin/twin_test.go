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

package twin_test

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/spirack"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/twin"
)

const (
	timeout     = 5 * time.Second
	qrmSlot     = 4
	sequencer   = 0
	pulseLength = 1200
)

func read(t *testing.T, name string) string {
	t.Helper()
	text, err := os.ReadFile(filepath.Join("..", "..", "..", "crates", "rfqontrol-twin", "tests", "data", name))
	if err != nil {
		t.Fatalf("ReadFile: %v", err)
	}
	return string(text)
}

func start(t *testing.T) *twin.Twin {
	t.Helper()
	seed := uint64(7)
	started, err := twin.Start(read(t, "pair_chip.toml"), read(t, "pair_wiring.toml"), twin.Options{Seed: &seed})
	if err != nil {
		t.Fatalf("Start: %v", err)
	}
	t.Cleanup(started.Stop)
	return started
}

func index(value uint32) *uint32 {
	return &value
}

func TestAProgramRunsOnATwin(t *testing.T) {
	addresses, err := start(t).Addresses()
	if err != nil {
		t.Fatalf("Addresses: %v", err)
	}
	cluster, err := qblox.Connect(addresses.Cluster, timeout)
	if err != nil {
		t.Fatalf("Connect: %v", err)
	}
	defer cluster.Close()
	rack, err := spirack.Connect(addresses.Racks["spi"], timeout)
	if err != nil {
		t.Fatalf("spirack.Connect: %v", err)
	}
	rack.Close()

	block := make([]float64, pulseLength)
	for i := range block {
		block[i] = 0.5
	}
	sequence := qblox.Sequence{
		// The second marker switches the output of a QRM-RF on.
		Program:      "set_mrk 2\nplay 0,0,4\nacquire 0,0,1200\nstop",
		Waveforms:    map[string]qblox.Waveform{"block": {Data: block, Index: index(0)}},
		Acquisitions: map[string]qblox.AcquisitionSpec{"readout": {NumBins: 1, Index: index(0)}},
	}
	if err := cluster.UploadSequence(qrmSlot, sequencer, sequence); err != nil {
		t.Fatalf("UploadSequence: %v", err)
	}
	if err := cluster.ArmSequencer(qrmSlot, sequencer); err != nil {
		t.Fatalf("ArmSequencer: %v", err)
	}
	if err := cluster.StartSequencer(qrmSlot, sequencer); err != nil {
		t.Fatalf("StartSequencer: %v", err)
	}
	if _, err := cluster.WaitForSequencer(qrmSlot, sequencer, timeout); err != nil {
		t.Fatalf("WaitForSequencer: %v", err)
	}
	acquisitions, err := cluster.GetAcquisitions(qrmSlot, sequencer)
	if err != nil {
		t.Fatalf("GetAcquisitions: %v", err)
	}

	// The readout comes back through the feedline, where an emulator alone hears silence: half of
	// full scale on each path over the 924 ns of the integration after the feedline's delay.
	integration := acquisitions["readout"].Acquisition.Bins.Integration
	if magnitude := math.Hypot(integration.Path0[0], integration.Path1[0]); magnitude < 600 {
		t.Errorf("expected the readout back, got %v", integration)
	}
}

func TestATwinThatIsRefusedIsInvalidInput(t *testing.T) {
	_, err := twin.Start(read(t, "pair_chip.toml"), read(t, "pair_wiring.toml"), twin.Options{Format: "ini"})
	var rfqError *rfqontrol.Error
	if !errors.As(err, &rfqError) || rfqError.Kind != rfqontrol.InvalidInput {
		t.Fatalf("expected invalid input, got %v", err)
	}
	if !strings.Contains(rfqError.Message, "none of json") {
		t.Errorf("unexpected message: %v", rfqError.Message)
	}
	_, err = twin.Start(read(t, "pair_chip.toml")+"\x00", read(t, "pair_wiring.toml"), twin.Options{})
	if !errors.As(err, &rfqError) || !strings.Contains(rfqError.Message, "zero byte") {
		t.Errorf("expected a zero byte to be refused, got %v", err)
	}
	var stopped *twin.Twin
	stopped.Stop()
}

func TestAStoppedTwinStopsListening(t *testing.T) {
	started := start(t)
	addresses, err := started.Addresses()
	if err != nil {
		t.Fatalf("Addresses: %v", err)
	}
	started.Stop()
	started.Stop()

	if _, err := started.Addresses(); err == nil {
		t.Error("expected a stopped twin to have no addresses")
	}
	if _, err := qblox.Connect(addresses.Cluster, timeout); err == nil {
		t.Error("expected nothing listening at the cluster's address")
	}
}
