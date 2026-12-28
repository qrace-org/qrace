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

package qblox_test

import (
	"errors"
	"math"
	"strings"
	"sync"
	"testing"
	"time"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/testutils"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
)

const (
	timeout   = 5 * time.Second
	qcmSlot   = 2
	qrmSlot   = 4
	emptySlot = 7
	sequencer = 0
	binCount  = 10
)

func connect(t *testing.T) *qblox.Cluster {
	t.Helper()
	cluster, err := qblox.Connect(testutils.StartQbloxEmulator(t), timeout)
	if err != nil {
		t.Fatalf("Connect: %v", err)
	}
	t.Cleanup(cluster.Close)
	return cluster
}

func index(value uint32) *uint32 {
	return &value
}

func acquiringSequence() qblox.Sequence {
	sequence, err := qblox.NewSequence(`
                  move    0, R0     # bin
                  move    10, R1    # bins left
                  move    0, R2     # weight
            shot: play    0, 0, 4
                  acquire_weighed 0, R0, R2, R2, 100
                  add     R0, 1, R0
                  wait    1000
                  loop    R1, @shot
                  stop`,
		map[string]qblox.Waveform{"block": {Data: []float64{0.5, 0.5, 0.5, 0.5}, Index: index(0)}},
		map[string]qblox.Waveform{"flat": {Data: []float64{1, 1, 1, 1}, Index: index(0)}},
		map[string]qblox.AcquisitionSpec{
			"averaged": {NumBins: binCount, Index: index(0)},
			"single":   {NumBins: 1, Index: index(1)},
		},
	)
	if err != nil {
		panic(err)
	}
	return sequence
}

func requireKind(t *testing.T, err error, kind rfqontrol.ErrorKind) *rfqontrol.Error {
	t.Helper()
	var rfqError *rfqontrol.Error
	if !errors.As(err, &rfqError) {
		t.Fatalf("expected an *rfqontrol.Error, got %v", err)
	}
	if rfqError.Kind != kind {
		t.Fatalf("expected kind %d, got %d: %v", kind, rfqError.Kind, err)
	}
	return rfqError
}

func TestConnectIdentifiesTheClusterAndItsModules(t *testing.T) {
	cluster := connect(t)

	identity, err := cluster.GetIdentity()
	if err != nil {
		t.Fatalf("GetIdentity: %v", err)
	}
	modules, err := cluster.GetModules()
	if err != nil {
		t.Fatalf("GetModules: %v", err)
	}

	if identity.Manufacturer != "Qblox" || identity.Model != "Cluster MM" {
		t.Errorf("unexpected identity: %+v", identity)
	}
	if identity.ScpiVersion.Major != 1 || identity.FirmwareVersion == "" {
		t.Errorf("unexpected versions: %+v", identity)
	}
	if modules[qcmSlot].Model != "cluster_qcm" || modules[qrmSlot].Model != "cluster_qrm" {
		t.Errorf("unexpected modules: %+v", modules)
	}
	if _, found := modules[emptySlot]; found {
		t.Errorf("slot %d should be empty", emptySlot)
	}
}

func TestASequenceRunsAndItsAcquisitionsComeBack(t *testing.T) {
	cluster := connect(t)

	if err := cluster.UploadSequence(qrmSlot, sequencer, acquiringSequence()); err != nil {
		t.Fatalf("UploadSequence: %v", err)
	}
	if err := cluster.ArmSequencer(qrmSlot, sequencer); err != nil {
		t.Fatalf("ArmSequencer: %v", err)
	}
	armed, err := cluster.GetSequencerStatus(qrmSlot, sequencer)
	if err != nil {
		t.Fatalf("GetSequencerStatus: %v", err)
	}
	if err := cluster.StartSequencer(qrmSlot, sequencer); err != nil {
		t.Fatalf("StartSequencer: %v", err)
	}
	stopped, err := cluster.WaitForSequencer(qrmSlot, sequencer, timeout)
	if err != nil {
		t.Fatalf("WaitForSequencer: %v", err)
	}
	acquisitions, err := cluster.GetAcquisitions(qrmSlot, sequencer)
	if err != nil {
		t.Fatalf("GetAcquisitions: %v", err)
	}

	if armed.State != qblox.StateArmed || armed.Status != qblox.StatusOkay {
		t.Errorf("unexpected status after arming: %+v", armed)
	}
	if stopped.State != qblox.StateStopped || stopped.Status != qblox.StatusOkay || len(stopped.ErrFlags) != 0 {
		t.Errorf("unexpected status after running: %+v", stopped)
	}
	if len(acquisitions) != 2 {
		t.Fatalf("expected 2 acquisitions, got %d", len(acquisitions))
	}
	bins := acquisitions["averaged"].Acquisition.Bins
	if len(bins.Integration.Path0) != binCount || len(bins.Integration.Path1) != binCount ||
		len(bins.Threshold) != binCount || len(bins.AvgCnt) != binCount {
		t.Errorf("expected %d bins: %+v", binCount, bins)
	}
	// Nothing is connected to the input: each bin holds one acquisition of silence.
	if bins.Integration.Path0[0] != 0 || bins.Threshold[0] != 0 || bins.AvgCnt[0] != 1 {
		t.Errorf("expected bins of silence: %+v", bins)
	}
	if acquisitions["single"].Index != 1 {
		t.Errorf("expected index 1, got %d", acquisitions["single"].Index)
	}
	if err := cluster.StopSequencer(qrmSlot, sequencer); err != nil {
		t.Errorf("StopSequencer: %v", err)
	}
	if err := cluster.CheckErrorQueue(); err != nil {
		t.Errorf("CheckErrorQueue: %v", err)
	}
}

func TestEverySequencerIsStartedAndStoppedAndAScopeKept(t *testing.T) {
	cluster := connect(t)
	if err := cluster.UploadSequence(qrmSlot, sequencer, acquiringSequence()); err != nil {
		t.Fatalf("UploadSequence: %v", err)
	}
	if err := cluster.ArmSequencer(qrmSlot, sequencer); err != nil {
		t.Fatalf("ArmSequencer: %v", err)
	}
	if err := cluster.StartAllSequencers(); err != nil {
		t.Fatalf("StartAllSequencers: %v", err)
	}
	if _, err := cluster.WaitForSequencer(qrmSlot, sequencer, timeout); err != nil {
		t.Fatalf("WaitForSequencer: %v", err)
	}
	if err := cluster.StoreScopeAcquisition(qrmSlot, sequencer, "single"); err != nil {
		t.Fatalf("StoreScopeAcquisition: %v", err)
	}
	stored, err := cluster.GetAcquisitions(qrmSlot, sequencer)
	if err != nil {
		t.Fatalf("GetAcquisitions: %v", err)
	}
	if err := cluster.DeleteAcquisitionData(qrmSlot, sequencer); err != nil {
		t.Fatalf("DeleteAcquisitionData: %v", err)
	}
	deleted, err := cluster.GetAcquisitions(qrmSlot, sequencer)
	if err != nil {
		t.Fatalf("GetAcquisitions: %v", err)
	}
	if err := cluster.ArmSequencer(qrmSlot, sequencer); err != nil {
		t.Fatalf("ArmSequencer: %v", err)
	}
	if err := cluster.StopAllSequencers(); err != nil {
		t.Fatalf("StopAllSequencers: %v", err)
	}
	stopped, err := cluster.GetSequencerStatus(qrmSlot, sequencer)
	if err != nil {
		t.Fatalf("GetSequencerStatus: %v", err)
	}

	if length := len(stored["single"].Acquisition.Scope.Path0.Data); length != 16384 {
		t.Errorf("expected a scope trace of 16384 samples, got %d", length)
	}
	for _, count := range deleted["averaged"].Acquisition.Bins.AvgCnt {
		if count != 0 {
			t.Errorf("expected deleted bins: %+v", deleted["averaged"].Acquisition.Bins)
			break
		}
	}
	if stopped.State != qblox.StateStopped {
		t.Errorf("expected STOPPED, got %+v", stopped)
	}
}

func TestANameWithAZeroByteOrAControlCharacterIsInvalidInput(t *testing.T) {
	cluster := connect(t)
	for _, name := range []string{"a\x00b", "a\nb"} {
		requireKind(t, cluster.StoreScopeAcquisition(qrmSlot, sequencer, name), rfqontrol.InvalidInput)
	}
	if err := cluster.CheckErrorQueue(); err != nil {
		t.Errorf("CheckErrorQueue: %v", err)
	}
}

func TestAProgramThatDoesNotAssembleIsAnInstrumentError(t *testing.T) {
	cluster := connect(t)

	sequence, err := qblox.NewSequence("fly R0\nstop", nil, nil, nil)
	if err != nil {
		t.Fatalf("NewSequence: %v", err)
	}
	err = cluster.UploadSequence(qcmSlot, sequencer, sequence)

	rfqError := requireKind(t, err, rfqontrol.Instrument)
	if !strings.Contains(rfqError.Message, "fly") {
		t.Errorf("the message should name the instruction: %q", rfqError.Message)
	}
	if !errors.Is(err, &rfqontrol.Error{Kind: rfqontrol.Instrument}) {
		t.Errorf("errors.Is should match by kind")
	}
	if err := cluster.CheckErrorQueue(); err != nil {
		t.Errorf("the failure should not linger in the error queue: %v", err)
	}
}

func TestInvalidInputIsReported(t *testing.T) {
	cluster := connect(t)

	requireKind(t, cluster.ArmSequencer(emptySlot, sequencer), rfqontrol.InvalidInput)
	requireKind(t, cluster.UploadSequence(qcmSlot, sequencer, acquiringSequence()), rfqontrol.InvalidInput)
	_, err := cluster.GetAcquisitions(qcmSlot, sequencer)
	requireKind(t, err, rfqontrol.InvalidInput)
}

func TestASequenceIsCheckedAsItIsMade(t *testing.T) {
	sample := func(value float64) map[string]qblox.Waveform {
		return map[string]qblox.Waveform{"block": {Data: []float64{value}}}
	}
	for message, make := range map[string]func() (qblox.Sequence, error){
		"a sample of 2": func() (qblox.Sequence, error) { return qblox.NewSequence("stop", sample(2), nil, nil) },
		"a sample of NaN": func() (qblox.Sequence, error) {
			return qblox.NewSequence("stop", nil, sample(math.NaN()), nil)
		},
		"ASCII": func() (qblox.Sequence, error) { return qblox.NewSequence("stop # ✓", nil, nil, nil) },
		"cannot name": func() (qblox.Sequence, error) {
			return qblox.NewSequence("stop", nil, nil, map[string]qblox.AcquisitionSpec{"a,b": {NumBins: 1}})
		},
		"zero byte": func() (qblox.Sequence, error) { return qblox.NewSequence("stop\x00", nil, nil, nil) },
	} {
		_, err := make()
		if rfqError := requireKind(t, err, rfqontrol.InvalidInput); !strings.Contains(rfqError.Message, message) {
			t.Errorf("%q: %v", message, err)
		}
	}

	cluster := connect(t)
	err := cluster.UploadSequence(qcmSlot, sequencer, qblox.Sequence{})
	if rfqError := requireKind(t, err, rfqontrol.InvalidInput); !strings.Contains(rfqError.Message, "NewSequence") {
		t.Errorf("the zero Sequence: %v", err)
	}
}

func TestASequenceFileIsRead(t *testing.T) {
	_, err := qblox.ReadSequence("../../../crates/interface/rust/examples/data/sequence.json")
	if err != nil {
		t.Fatal(err)
	}
}

func TestASequenceFileWithANameGivenTwiceIsRefused(t *testing.T) {
	text := `{"program": "stop", "weights": {"w": {"data": []}, "w": {"data": []}}}`

	_, err := qblox.ParseSequence(text, rfqontrol.JSON)

	refused := requireKind(t, err, rfqontrol.InvalidInput)
	if !strings.Contains(refused.Message, "'w' is given twice") {
		t.Fatalf("got %v", refused)
	}
}

func TestConnectFailures(t *testing.T) {
	_, err := qblox.Connect("127.0.0.1:1", timeout)
	requireKind(t, err, rfqontrol.Connection)

	address := testutils.StartQbloxEmulator(t, "--idn", "Acme,Cluster MM,1,swVersion=1.0.0")
	_, err = qblox.Connect(address, timeout)
	rfqError := requireKind(t, err, rfqontrol.Unsupported)
	if !strings.Contains(rfqError.Message, "Acme") {
		t.Errorf("the message should name the manufacturer: %q", rfqError.Message)
	}
}

func TestAClosedClusterRefusesCalls(t *testing.T) {
	cluster := connect(t)

	cluster.Close()
	cluster.Close()

	requireKind(t, cluster.CheckErrorQueue(), rfqontrol.InvalidInput)
	_, err := cluster.GetIdentity()
	requireKind(t, err, rfqontrol.InvalidInput)
}

func TestGoroutinesMayShareACluster(t *testing.T) {
	cluster := connect(t)
	var group sync.WaitGroup

	for worker := 0; worker < 8; worker++ {
		group.Add(1)
		go func(sequencer uint32) {
			defer group.Done()
			for round := 0; round < 20; round++ {
				// A failure on one goroutine must report its own message, not another's.
				err := cluster.ArmSequencer(emptySlot, sequencer)
				var rfqError *rfqontrol.Error
				if !errors.As(err, &rfqError) || !strings.Contains(rfqError.Message, "slot 7") {
					t.Errorf("unexpected error: %v", err)
				}
				if _, err := cluster.GetSequencerStatus(qcmSlot, sequencer); err != nil {
					t.Errorf("GetSequencerStatus: %v", err)
				}
			}
		}(uint32(worker % 6))
	}
	group.Wait()
}
