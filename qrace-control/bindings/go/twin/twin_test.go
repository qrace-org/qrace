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
	"encoding/json"
	"errors"
	"math"
	"path/filepath"
	"reflect"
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

func data(name string) string {
	return filepath.Join("..", "..", "..", "crates", "rfqontrol-twin", "tests", "data", name)
}

func readChip(t *testing.T) twin.Chip {
	t.Helper()
	chip, err := twin.ReadChip(data("pair_chip.toml"))
	if err != nil {
		t.Fatalf("ReadChip: %v", err)
	}
	return chip
}

func readWiring(t *testing.T) twin.Wiring {
	t.Helper()
	wiring, err := twin.ReadWiring(data("pair_wiring.toml"))
	if err != nil {
		t.Fatalf("ReadWiring: %v", err)
	}
	return wiring
}

func start(t *testing.T) *twin.Twin {
	t.Helper()
	seed := uint64(7)
	started, err := twin.Start(readChip(t), readWiring(t), twin.Options{Seed: &seed})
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

func requireInvalid(t *testing.T, err error, message string) {
	t.Helper()
	var rfqError *rfqontrol.Error
	if !errors.As(err, &rfqError) || rfqError.Kind != rfqontrol.InvalidInput {
		t.Fatalf("expected invalid input, got %v", err)
	}
	if !strings.Contains(rfqError.Message, message) {
		t.Errorf("expected %q in the message, got %q", message, rfqError.Message)
	}
}

func TestATwinThatIsRefusedIsInvalidInput(t *testing.T) {
	_, err := twin.Start(readChip(t), readWiring(t), twin.Options{Modules: map[uint32]twin.ModuleType{qrmSlot: twin.QCM}})
	requireInvalid(t, err, "slot 4")
	_, err = twin.Start(readChip(t), readWiring(t), twin.Options{IDN: "a\nb"})
	requireInvalid(t, err, "control character")
	_, err = twin.Start(readChip(t), readWiring(t), twin.Options{Modules: map[uint32]twin.ModuleType{qrmSlot: "qxm"}})
	requireInvalid(t, err, "not one of qcm")
	chip := readChip(t)
	chip.Resonators = nil
	_, err = twin.Start(chip, readWiring(t), twin.Options{})
	requireInvalid(t, err, "must be the same names")
	var stopped *twin.Twin
	stopped.Stop()
}

func TestAChipOrAWiringThatIsWrongIsNeverRead(t *testing.T) {
	for text, message := range map[string]string{
		"noise_seed = -1\n":                 "invalid value",
		"tone = 1\n":                        "unknown field",
		"[transmons.q0]\nfrequency = 'x'\n": "invalid type",
	} {
		_, err := twin.ParseChip(text, twin.TOML)
		requireInvalid(t, err, message)
	}
	_, err := twin.ParseChip(`{"transmons": {}, "resonators": {}, "flux_phase_bins": 3}`, twin.JSON)
	requireInvalid(t, err, "flux_phase_bins of the chip is 3")
	_, err = twin.ParseWiring("drives = {}\nbogus = 1\n", twin.TOML)
	requireInvalid(t, err, "unknown field")
	_, err = twin.ParseChip("", twin.Format(9))
	requireInvalid(t, err, "the format is 9")
	_, err = twin.ReadChip(filepath.Join(t.TempDir(), "chip.ini"))
	requireInvalid(t, err, "none of .json")
	_, err = twin.ParseChip("a\x00b", twin.TOML)
	requireInvalid(t, err, "zero byte")
}

func TestAChipAndAWiringAreValidatedWhereTheyAreMade(t *testing.T) {
	if err := readChip(t).Validate(); err != nil {
		t.Fatalf("Validate: %v", err)
	}
	if err := readWiring(t).Validate(); err != nil {
		t.Fatalf("Validate: %v", err)
	}
	chip := readChip(t)
	transmon := chip.Transmons["q0"]
	transmon.T2 = 3 * transmon.T1
	chip.Transmons["q0"] = transmon
	requireInvalid(t, chip.Validate(), "twice its t1")
	chip = readChip(t)
	transmon = chip.Transmons["q0"]
	transmon.PhaseDirection = "sideways"
	chip.Transmons["q0"] = transmon
	requireInvalid(t, chip.Validate(), "sideways")
	bins := uint32(2)
	chip = readChip(t)
	chip.FluxPhaseBins = &bins
	requireInvalid(t, chip.Validate(), "flux_phase_bins")
	wiring := readWiring(t)
	wiring.Feedlines[0].Delay = -1
	requireInvalid(t, wiring.Validate(), "delay below 0")
}

// A chip and a wiring that Rust writes are read into the Go types without an attribute left over,
// and the types write what Rust reads again.
func TestTheTypesHaveTheAttributesOfTheLibrariesAndNoMore(t *testing.T) {
	for _, name := range []string{"pair", "deep"} {
		chipFile, wiringFile := "pair_chip.toml", "pair_wiring.toml"
		if name == "deep" {
			chipFile, wiringFile = "deep/chip.toml", "deep/wiring.toml"
		}
		chip, err := twin.ReadChip(data(chipFile))
		if err != nil {
			t.Fatalf("ReadChip: %v", err)
		}
		wiring, err := twin.ReadWiring(data(wiringFile))
		if err != nil {
			t.Fatalf("ReadWiring: %v", err)
		}
		for _, value := range []any{chip, wiring} {
			encoded, err := json.Marshal(value)
			if err != nil {
				t.Fatalf("Marshal: %v", err)
			}
			switch value.(type) {
			case twin.Chip:
				again, err := twin.ParseChip(string(encoded), twin.JSON)
				if err != nil || !reflect.DeepEqual(again, chip) {
					t.Errorf("%s: a chip is not read again as itself: %v", name, err)
				}
			case twin.Wiring:
				again, err := twin.ParseWiring(string(encoded), twin.JSON)
				if err != nil || !reflect.DeepEqual(again, wiring) {
					t.Errorf("%s: a wiring is not read again as itself: %v", name, err)
				}
			}
		}
	}
	// Each attribute of each type, set, is one the library has.
	chip := twin.Chip{
		Transmons:     map[string]twin.Transmon{"q0": {Frequency: 1, Anharmonicity: -1, RabiFrequency: 1, T1: 1, T2: 1, PhaseDirection: twin.PhaseAhead}},
		Resonators:    map[string]twin.Resonator{"q0": {Frequency: 1, DispersiveShift: 1, BareFrequency: 1, CriticalAmplitude: 1, InternalQuality: 1, CouplingQuality: 1}},
		Couplers:      map[string]twin.Coupler{"c": {Transmons: [2]string{"q0", "q0"}, MaxFrequency: 1, Asymmetry: 0.5, Anharmonicity: -1, Couplings: [2]float64{1, 1}, DirectCoupling: 1, T1: ptr(1.0), T2: ptr(1.0), FluxOffset: 1, FluxPerCurrent: 1, FluxPerAmplitude: 1}},
		StaticZZ:      ptr(false),
		NoiseSeed:     ptr(uint64(1)),
		FluxPhaseBins: ptr(uint32(64)),
	}
	encoded, _ := json.Marshal(chip)
	if _, err := twin.ParseChip(string(encoded), twin.JSON); err != nil && strings.Contains(err.Error(), "unknown field") {
		t.Errorf("a Go attribute the library lacks: %v", err)
	}
	connector := twin.Connector{Component: "c", Slot: 1, Index: 1, Gain: 1}
	wiring := twin.Wiring{
		Drives:    map[string]twin.Connector{"q0": connector},
		Feedlines: []twin.Feedline{{Transmons: []string{"q0"}, Source: connector, Sink: connector, Noise: 1, Delay: 1}},
		Fluxes:    map[string]twin.FluxLine{"c": {Port: connector, MixerFrequency: ptr(1.0)}},
		Biases:    map[string]twin.BiasLine{"c": {Component: "s", Module: 1, Dac: 1, Resistance: ptr(1.0)}},
	}
	encoded, _ = json.Marshal(wiring)
	if _, err := twin.ParseWiring(string(encoded), twin.JSON); err != nil && strings.Contains(err.Error(), "unknown field") {
		t.Errorf("a Go attribute the library lacks: %v", err)
	}
}

func ptr[T any](value T) *T {
	return &value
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
