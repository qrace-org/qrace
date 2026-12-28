// This code is part of rfqontrol-tuner.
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
	"os"
	"path/filepath"
	"strings"
	"testing"

	tuner "github.com/chalmersnextlabs/rfqontrol-tuner/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol-tuner/bindings/go/twin"
)

var chip = filepath.Join("..", "..", "..", "crates", "tuner", "tests", "chips", "two_transmons")

func TestATwinGivesItsAddressesUntilItStops(t *testing.T) {
	seed := uint64(7)
	started, err := start(t, twin.Options{Cluster: "cluster0", Seed: &seed})
	if err != nil {
		t.Fatalf("Start: %v", err)
	}
	addresses, err := started.Addresses()
	if err != nil || !strings.Contains(addresses.Cluster, ":") || len(addresses.Racks) != 1 {
		t.Fatalf("Addresses: %+v, %v", addresses, err)
	}
	for name, port := range addresses.Racks {
		if !strings.HasPrefix(port, "socket://") {
			t.Errorf("rack %s: %s", name, port)
		}
	}

	started.Stop()
	started.Stop()
	_, err = started.Addresses()
	if !errors.Is(err, &tuner.Error{Kind: tuner.InvalidInput}) {
		t.Errorf("Addresses of a stopped twin: %v", err)
	}
}

func TestATwinThatCannotBeStartedIsInvalidInput(t *testing.T) {
	invalid := func(name string, err error) {
		t.Helper()
		if !errors.Is(err, &tuner.Error{Kind: tuner.InvalidInput}) {
			t.Errorf("%s: %v", name, err)
		}
	}
	_, err := twin.ParseChip("not a chip", tuner.TOML)
	invalid("chip", err)
	_, err = twin.ParseWiring(`{"drives": 5}`, tuner.JSON)
	invalid("wiring", err)
	_, err = twin.Start(twin.Chip{}, twin.Wiring{}, twin.Options{})
	invalid("zero values", err)
	_, err = start(t, twin.Options{Modules: map[uint32]twin.ModuleType{2: "qxm"}})
	invalid("module type", err)
	_, err = start(t, twin.Options{Cluster: "no_such_cluster"})
	invalid("cluster", err)
}

func TestANilTwinIsStopped(t *testing.T) {
	var started *twin.Twin
	started.Stop()
	if _, err := started.Addresses(); !errors.Is(err, &tuner.Error{Kind: tuner.InvalidInput}) {
		t.Errorf("Addresses: %v", err)
	}
}

// read is the text of a file of the test chip.
func read(t *testing.T, name string) string {
	t.Helper()
	text, err := os.ReadFile(filepath.Join(chip, name))
	if err != nil {
		t.Fatalf("ReadFile: %v", err)
	}
	return string(text)
}

// start starts a twin of the test chip with the options.
func start(t *testing.T, options twin.Options) (*twin.Twin, error) {
	t.Helper()
	chipOfTwin, err := twin.ReadChip(filepath.Join(chip, "chip.toml"))
	if err != nil {
		t.Fatalf("ReadChip: %v", err)
	}
	wiring, err := twin.ParseWiring(read(t, "wiring.toml"), tuner.TOML)
	if err != nil {
		t.Fatalf("ParseWiring: %v", err)
	}
	return twin.Start(chipOfTwin, wiring, options)
}
