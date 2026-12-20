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

func read(t *testing.T, name string) string {
	t.Helper()
	path := filepath.Join("..", "..", "..", "crates", "rfqontrol-tuner", "tests", "chips", "two_transmons", name)
	text, err := os.ReadFile(path)
	if err != nil {
		t.Fatalf("ReadFile: %v", err)
	}
	return string(text)
}

func TestATwinGivesItsAddressesUntilItStops(t *testing.T) {
	seed := uint64(7)
	started, err := twin.Start(read(t, "chip.toml"), read(t, "wiring.toml"), twin.Options{Cluster: "cluster0", Seed: &seed})
	if err != nil {
		t.Fatalf("Start: %v", err)
	}
	addresses, err := started.Addresses()
	if err != nil || !strings.Contains(addresses.Cluster, ":") {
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

func TestATwinOfAChipThatCannotBeUsedIsInvalidInput(t *testing.T) {
	_, err := twin.Start("not a chip", read(t, "wiring.toml"), twin.Options{})
	if !errors.Is(err, &tuner.Error{Kind: tuner.InvalidInput}) {
		t.Errorf("Start: %v", err)
	}
}

func TestANilTwinIsStopped(t *testing.T) {
	var started *twin.Twin
	started.Stop()
	if _, err := started.Addresses(); !errors.Is(err, &tuner.Error{Kind: tuner.InvalidInput}) {
		t.Errorf("Addresses: %v", err)
	}
}
