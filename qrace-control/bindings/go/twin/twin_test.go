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
	"os"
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
		_, err := twin.ParseChip(text, rfqontrol.TOML)
		requireInvalid(t, err, message)
	}
	_, err := twin.ParseChip(`{"transmons": {}, "resonators": {}, "flux_phase_bins": 3}`, rfqontrol.JSON)
	requireInvalid(t, err, "flux_phase_bins of the chip is 3")
	_, err = twin.ParseWiring("drives = {}\nbogus = 1\n", rfqontrol.TOML)
	requireInvalid(t, err, "unknown field")
	_, err = twin.ParseChip("", rfqontrol.Format(9))
	requireInvalid(t, err, "the format is 9")
	_, err = twin.ReadChip(filepath.Join(t.TempDir(), "chip.ini"))
	requireInvalid(t, err, "none of .json")
	_, err = twin.ParseChip("a\x00b", rfqontrol.TOML)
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

// A field left at its zero value is not taken as a value that was given: where 0 means nothing,
// the chip or the wiring is refused, and Start refuses it as Validate does.
func TestAFieldLeftAtZeroIsRefused(t *testing.T) {
	for name, change := range map[string]func(chip *twin.Chip){
		"dispersive_shift": func(chip *twin.Chip) {
			resonator := chip.Resonators["q0"]
			resonator.DispersiveShift = 0
			chip.Resonators["q0"] = resonator
		},
		"resonator q0": func(chip *twin.Chip) { chip.Resonators["q0"] = twin.Resonator{} },
		"anharmonicity of coupler": func(chip *twin.Chip) {
			chip.Couplers[firstKey(chip.Couplers)] = zeroCoupler(chip, func(coupler *twin.Coupler) { coupler.Anharmonicity = 0 })
		},
		"couplings": func(chip *twin.Chip) {
			chip.Couplers[firstKey(chip.Couplers)] = zeroCoupler(chip, func(coupler *twin.Coupler) { coupler.Couplings = [2]float64{} })
		},
		"flux_per_amplitude": func(chip *twin.Chip) {
			chip.Couplers[firstKey(chip.Couplers)] = zeroCoupler(chip, func(coupler *twin.Coupler) { coupler.FluxPerAmplitude = 0 })
		},
	} {
		chip := readChip(t)
		change(&chip)
		requireInvalid(t, chip.Validate(), name)
	}

	for name, change := range map[string]func(wiring *twin.Wiring){
		"slot 0": func(wiring *twin.Wiring) {
			drive := wiring.Drives["q0"]
			drive.Slot = 0
			wiring.Drives["q0"] = drive
		},
		"names no cluster": func(wiring *twin.Wiring) { wiring.Feedlines[0].Source.Component = "" },
		"drive line":       func(wiring *twin.Wiring) { wiring.Drives["q0"] = twin.Connector{} },
	} {
		wiring := readWiring(t)
		change(&wiring)
		requireInvalid(t, wiring.Validate(), name)
		_, err := twin.Start(readChip(t), wiring, twin.Options{})
		requireInvalid(t, err, name)
	}

	chip := readChip(t)
	chip.Resonators["q0"] = twin.Resonator{}
	_, err := twin.Start(chip, readWiring(t), twin.Options{})
	requireInvalid(t, err, "resonator q0")
}

func firstKey[V any](values map[string]V) string {
	for key := range values {
		return key
	}
	return ""
}

// zeroCoupler is the first coupler of a chip, with a change.
func zeroCoupler(chip *twin.Chip, change func(coupler *twin.Coupler)) twin.Coupler {
	coupler := chip.Couplers[firstKey(chip.Couplers)]
	change(&coupler)
	return coupler
}

// A chip and a wiring that Rust writes are read into the Go types with nothing left over, and
// the Go types write back what Rust wrote: an attribute renamed, added or of another type on
// either side shows up as a difference.
func TestTheTypesHaveTheAttributesOfTheLibrariesAndNoMore(t *testing.T) {
	for _, files := range [][2]string{{"pair_chip.toml", "pair_wiring.toml"}, {"deep/chip.toml", "deep/wiring.toml"}} {
		chipText, err := os.ReadFile(data(files[0]))
		if err != nil {
			t.Fatal(err)
		}
		wiringText, err := os.ReadFile(data(files[1]))
		if err != nil {
			t.Fatal(err)
		}
		chipJSON, err := twin.ChipJSON(string(chipText), rfqontrol.TOML)
		if err != nil {
			t.Fatal(err)
		}
		wiringJSON, err := twin.WiringJSON(string(wiringText), rfqontrol.TOML)
		if err != nil {
			t.Fatal(err)
		}
		chip, err := twin.ParseChip(string(chipText), rfqontrol.TOML)
		if err != nil {
			t.Fatal(err)
		}
		wiring, err := twin.ParseWiring(string(wiringText), rfqontrol.TOML)
		if err != nil {
			t.Fatal(err)
		}
		requireSameJSON(t, files[0], chip, chipJSON)
		requireSameJSON(t, files[1], wiring, wiringJSON)
	}

	// Each attribute of each type, set, is one the library has, of the type it has: Rust writes
	// back what Go wrote.
	chip := twin.Chip{
		Transmons: map[string]twin.Transmon{
			"q0": {Frequency: 5e9, Anharmonicity: -2e8, RabiFrequency: 1e7, T1: 1e-4, T2: 1e-4, PhaseDirection: twin.PhaseAhead},
			"q1": {Frequency: 5.1e9, Anharmonicity: -2e8, RabiFrequency: 1e7, T1: 1e-4, T2: 1e-4, PhaseDirection: twin.PhaseBehind},
		},
		Resonators: map[string]twin.Resonator{
			"q0": {Frequency: 7e9, DispersiveShift: -1e6, BareFrequency: 7.001e9, CriticalAmplitude: 0.1, InternalQuality: 1e5, CouplingQuality: 1e4},
			"q1": {Frequency: 7.1e9, DispersiveShift: -1e6, BareFrequency: 7.101e9, CriticalAmplitude: 0.1, InternalQuality: 1e5, CouplingQuality: 1e4},
		},
		Couplers: map[string]twin.Coupler{"c": {
			Transmons: [2]string{"q0", "q1"}, MaxFrequency: 8e9, Asymmetry: 0.5, Anharmonicity: -1e8,
			Couplings: [2]float64{8e7, 8e7}, DirectCoupling: 1e6, T1: ptr(1e-5), T2: ptr(1e-5),
			FluxOffset: 0.1, FluxPerCurrent: 1e3, FluxPerAmplitude: 0.25,
		}},
		StaticZZ:      ptr(false),
		NoiseSeed:     ptr(uint64(1)),
		FluxPhaseBins: ptr(uint32(64)),
	}
	encoded, err := json.Marshal(chip)
	if err != nil {
		t.Fatal(err)
	}
	written, err := twin.ChipJSON(string(encoded), rfqontrol.JSON)
	if err != nil {
		t.Fatalf("a chip with every attribute set: %v", err)
	}
	requireSameJSON(t, "every attribute of a chip", chip, written)

	connector := twin.Connector{Component: "cluster", Slot: 2, Index: 1, Gain: -3}
	wiring := twin.Wiring{
		Drives:    map[string]twin.Connector{"q0": connector},
		Feedlines: []twin.Feedline{{Transmons: []string{"q0"}, Source: connector, Sink: connector, Noise: 1, Delay: 1}},
		Fluxes:    map[string]twin.FluxLine{"c": {Port: connector, MixerFrequency: ptr(1.0)}},
		Biases:    map[string]twin.BiasLine{"c": {Component: "spi", Module: 1, Dac: 1, Resistance: ptr(1.0)}},
	}
	encoded, err = json.Marshal(wiring)
	if err != nil {
		t.Fatal(err)
	}
	written, err = twin.WiringJSON(string(encoded), rfqontrol.JSON)
	if err != nil {
		t.Fatalf("a wiring with every attribute set: %v", err)
	}
	requireSameJSON(t, "every attribute of a wiring", wiring, written)
}

// requireSameJSON fails unless Go writes value as the JSON that Rust wrote.
func requireSameJSON(t *testing.T, name string, value any, written string) {
	t.Helper()
	encoded, err := json.Marshal(value)
	if err != nil {
		t.Fatal(err)
	}
	var fromGo, fromRust any
	if err := json.Unmarshal(encoded, &fromGo); err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal([]byte(written), &fromRust); err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(fromGo, fromRust) {
		t.Errorf("%s: Rust writes\n%s\nand Go\n%s", name, written, encoded)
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
