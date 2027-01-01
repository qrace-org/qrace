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

	"github.com/qrace-org/qrace-go/control"
	"github.com/qrace-org/qrace-go/control/qblox"
	"github.com/qrace-org/qrace-go/control/spirack"
	"github.com/qrace-org/qrace-go/control/twin"
)

const (
	timeout     = 5 * time.Second
	qrmSlot     = 4
	sequencer   = 0
	pulseLength = 1200
)

func data(name string) string {
	return filepath.Join("..", "..", "..", "crates", "twin", "twin", "tests", "data", name)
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
	cluster, err := qblox.Connect(t.Context(), addresses.Cluster, timeout)
	if err != nil {
		t.Fatalf("Connect: %v", err)
	}
	defer cluster.Close()
	rack, err := spirack.Connect(t.Context(), addresses.Racks["spi"], timeout)
	if err != nil {
		t.Fatalf("spirack.Connect: %v", err)
	}
	rack.Close()

	block := make([]float64, pulseLength)
	for i := range block {
		block[i] = 0.5
	}
	sequence, err := qblox.NewSequence(
		// The second marker switches the output of a QRM-RF on.
		"set_mrk 2\nplay 0,0,4\nacquire 0,0,1200\nstop",
		map[string]qblox.Waveform{"block": {Data: block, Index: index(0)}},
		nil,
		map[string]qblox.AcquisitionSpec{"readout": {NumBins: 1, Index: index(0)}},
	)
	if err != nil {
		t.Fatalf("NewSequence: %v", err)
	}
	if err := cluster.UploadSequence(t.Context(), qrmSlot, sequencer, sequence); err != nil {
		t.Fatalf("UploadSequence: %v", err)
	}
	if err := cluster.ArmSequencer(t.Context(), qrmSlot, sequencer); err != nil {
		t.Fatalf("ArmSequencer: %v", err)
	}
	if err := cluster.StartSequencer(t.Context(), qrmSlot, sequencer); err != nil {
		t.Fatalf("StartSequencer: %v", err)
	}
	if _, err := cluster.WaitForSequencer(t.Context(), qrmSlot, sequencer, timeout); err != nil {
		t.Fatalf("WaitForSequencer: %v", err)
	}
	acquisitions, err := cluster.GetAcquisitions(t.Context(), qrmSlot, sequencer)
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
	var controlError *control.Error
	if !errors.As(err, &controlError) || controlError.Kind != control.InvalidInput {
		t.Fatalf("expected invalid input, got %v", err)
	}
	if !strings.Contains(controlError.Message, message) {
		t.Errorf("expected %q in the message, got %q", message, controlError.Message)
	}
}

func TestATwinOfTwoClustersListensOnEach(t *testing.T) {
	wiring := readWiring(t)
	for index := range wiring.Feedlines {
		wiring.Feedlines[index].Source.Component = "readout"
		wiring.Feedlines[index].Sink.Component = "readout"
	}
	wiring.SYNQ = []string{"cluster", "readout"}
	started, err := twin.Start(readChip(t), wiring, twin.Options{OtherClusters: map[string]twin.ClusterOptions{"readout": {}}})
	check(t, err)
	t.Cleanup(started.Stop)

	addresses, err := started.Addresses()

	check(t, err)
	for address, hasReadout := range map[string]bool{addresses.Cluster: false, addresses.OtherClusters["readout"]: true} {
		cluster, err := qblox.Connect(t.Context(), address, timeout)
		check(t, err)
		modules, err := cluster.GetModules()
		check(t, err)
		if _, found := modules[qrmSlot]; found != hasReadout {
			t.Errorf("the cluster at %s has modules %v", address, modules)
		}
		cluster.Close()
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
	_, err = twin.Start(readChip(t), readWiring(t), twin.Options{Cluster: "no_such_cluster"})
	requireInvalid(t, err, "no_such_cluster")
	var missing *twin.Twin
	missing.Stop()
	_, err = missing.Addresses()
	requireInvalid(t, err, "never started")
}

func TestAChipOrAWiringThatIsWrongIsNeverRead(t *testing.T) {
	for text, message := range map[string]string{
		"noise_seed = -1\n":                 "invalid value",
		"tone = 1\n":                        "unknown field",
		"[transmons.q0]\nfrequency = 'x'\n": "invalid type",
	} {
		_, err := twin.ParseChip(text, control.TOML)
		requireInvalid(t, err, message)
	}
	_, err := twin.ParseChip(`{"transmons": {}, "resonators": {}, "flux_phase_bins": 3}`, control.JSON)
	requireInvalid(t, err, "flux_phase_bins of the chip is 3")
	_, err = twin.ParseWiring("drives = {}\nbogus = 1\n", control.TOML)
	requireInvalid(t, err, "unknown field")
	_, err = twin.ParseChip("", control.Format(9))
	requireInvalid(t, err, "the format is 9")
	_, err = twin.ReadChip(filepath.Join(t.TempDir(), "chip.ini"))
	requireInvalid(t, err, "none of .json")
	_, err = twin.ParseChip("a\x00b", control.TOML)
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

// Every attribute of a chip and a wiring crosses to the library and back as it is, and the JSON
// Go writes of one is read as that one: each value is told apart from the others.
func TestEveryAttributeCrossesToTheLibraryAndBack(t *testing.T) {
	chip := twin.Chip{
		Transmons: map[string]twin.Transmon{
			"q0": {Frequency: 5e9, Anharmonicity: -2e8, RabiFrequency: 1e7, T1: 1e-4, T2: 1.5e-4, PhaseDirection: twin.PhaseAhead, ResidualPopulation: 0.02, FrequencyDrift: 1e3},
			"q1": {Frequency: 5.1e9, Anharmonicity: -2.1e8, RabiFrequency: 1.1e7, T1: 1.2e-4, T2: 1.3e-4, PhaseDirection: twin.PhaseBehind},
		},
		Resonators: map[string]twin.Resonator{
			"q0": {Frequency: 7e9, DispersiveShift: -1e6, BareFrequency: 7.001e9, CriticalAmplitude: 0.1, InternalQuality: 1e5, CouplingQuality: 1e4},
			"q1": {Frequency: 7.1e9, DispersiveShift: -1.1e6, BareFrequency: 7.101e9, CriticalAmplitude: 0.2, InternalQuality: 1.1e5, CouplingQuality: 1.1e4},
		},
		Couplers: map[string]twin.Coupler{"c": {
			Transmons: [2]string{"q1", "q0"}, MaxFrequency: 8e9, Asymmetry: 0.5, Anharmonicity: -1e8,
			Couplings: [2]float64{8e7, 9e7}, DirectCoupling: 1e6, T1: ptr(2e-5), T2: ptr(1e-5),
			FluxOffset: 0.1, FluxPerCurrent: 1e3, FluxPerAmplitude: 0.25,
		}},
		StaticZZ:      ptr(false),
		NoiseSeed:     ptr(uint64(1)<<40 + 1),
		FluxPhaseBins: ptr(uint32(64)),
	}
	source := twin.Connector{Component: "cluster", Slot: 2, Index: 1, Gain: -3}
	sink := twin.Connector{Component: "cluster", Slot: 3, Index: 0, Gain: 4}
	wiring := twin.Wiring{
		Drives:    map[string]twin.Connector{"q0": source, "q1": sink},
		Feedlines: []twin.Feedline{{Transmons: []string{"q1", "q0"}, Source: source, Sink: sink, Noise: 0.5, Delay: 1 << 40}},
		Fluxes:    map[string]twin.FluxLine{"c": {Port: source, MixerFrequency: ptr(1.0)}},
		Biases:    map[string]twin.BiasLine{"c": {Component: "spi", Module: 3, Dac: 2, Resistance: ptr(5.0)}},
		Crosstalk: []twin.Crosstalk{{Line: "q0", Transmon: "q1", Gain: 0.05, Phase: 30}},
		SYNQ:      []string{"cluster", "readout"},
	}
	requireCrosses(t, chip, wiring)

	// With everything left out that may be.
	coupler := chip.Couplers["c"]
	coupler.T1, coupler.T2 = nil, nil
	chip.Couplers["c"] = coupler
	chip.NoiseSeed, chip.FluxPhaseBins = nil, nil
	line := wiring.Fluxes["c"]
	line.MixerFrequency = nil
	wiring.Fluxes["c"] = line
	bias := wiring.Biases["c"]
	bias.Resistance = nil
	wiring.Biases["c"] = bias
	requireCrosses(t, chip, wiring)

	read, err := twin.RoundTripChip(twin.Chip{})
	check(t, err)
	if read.Transmons == nil || read.StaticZZ == nil || !*read.StaticZZ {
		t.Errorf("an empty chip is read back as %+v", read)
	}
}

// requireCrosses fails unless a chip and a wiring come back from the library, and from their
// JSON, as they are.
func requireCrosses(t *testing.T, chip twin.Chip, wiring twin.Wiring) {
	t.Helper()
	made, err := twin.RoundTripChip(chip)
	check(t, err)
	encoded, err := json.Marshal(chip)
	check(t, err)
	parsed, err := twin.ParseChip(string(encoded), control.JSON)
	check(t, err)
	if !reflect.DeepEqual(made, chip) || !reflect.DeepEqual(parsed, chip) {
		t.Errorf("the chip %+v is made as %+v and read as %+v", chip, made, parsed)
	}
	madeWiring, err := twin.RoundTripWiring(wiring)
	check(t, err)
	encoded, err = json.Marshal(wiring)
	check(t, err)
	parsedWiring, err := twin.ParseWiring(string(encoded), control.JSON)
	check(t, err)
	if !reflect.DeepEqual(madeWiring, wiring) || !reflect.DeepEqual(parsedWiring, wiring) {
		t.Errorf("the wiring %+v is made as %+v and read as %+v", wiring, madeWiring, parsedWiring)
	}
}

func check(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func TestANameThatCannotCrossIsRefused(t *testing.T) {
	chip := readChip(t)
	chip.Transmons["q\x00"] = chip.Transmons["q0"]
	requireInvalid(t, chip.Validate(), "zero byte")
	wiring := readWiring(t)
	wiring.Feedlines[0].Transmons[0] = "q\x00"
	requireInvalid(t, wiring.Validate(), "zero byte")
	_, err := twin.ParseChip("[transmons.\"q\\u0000\"]\nfrequency=1e9\nanharmonicity=-1\nrabi_frequency=1\nt1=1\nt2=1\n"+
		"[resonators.\"q\\u0000\"]\nfrequency=1\ndispersive_shift=1\nbare_frequency=1\ncritical_amplitude=1\n"+
		"internal_quality=1\ncoupling_quality=1\n", control.TOML)
	requireInvalid(t, err, "zero byte")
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
	if _, err := qblox.Connect(t.Context(), addresses.Cluster, timeout); err == nil {
		t.Error("expected nothing listening at the cluster's address")
	}
}
