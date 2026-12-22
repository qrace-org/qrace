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

// Command tune_qubit tunes a qubit of a chip on rfqontrol's twin, and prints what each node found.
//
//	go run ./examples/tune_qubit [CHIP_FOLDER] [QUBIT] [TARGET]
//
// The chip folder holds the twin's chip.toml and wiring.toml, and the session's
// device_config.toml, node_config.toml and hardware.json, as the test chips do. By default it
// tunes q06 of the two-transmon test chip to ramsey_correction.
package main

import (
	"fmt"
	"os"
	"path/filepath"
	"sort"

	tuner "github.com/chalmersnextlabs/rfqontrol-tuner/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol-tuner/bindings/go/twin"
)

const cluster = "cluster0"

func main() {
	arguments := append(os.Args[1:], "", "", "")
	folder := orDefault(arguments[0], filepath.Join("..", "..", "crates", "rfqontrol-tuner", "tests", "chips", "two_transmons"))
	qubit := orDefault(arguments[1], "q06")
	target := orDefault(arguments[2], "ramsey_correction")
	if err := run(folder, qubit, target); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

func run(folder, qubit, target string) error {
	chip, err := twin.ReadChip(filepath.Join(folder, "chip.toml"))
	if err != nil {
		return err
	}
	wiring, err := twin.ReadWiring(filepath.Join(folder, "wiring.toml"))
	if err != nil {
		return err
	}
	deviceConfig, err := tuner.ReadDeviceConfig(filepath.Join(folder, "device_config.toml"))
	if err != nil {
		return err
	}
	nodeConfig, err := tuner.ReadNodeConfig(filepath.Join(folder, "node_config.toml"))
	if err != nil {
		return err
	}
	hardwareConfig, err := tuner.ReadHardwareConfig(filepath.Join(folder, "hardware.json"))
	if err != nil {
		return err
	}
	started, err := twin.Start(chip, wiring, twin.Options{Cluster: cluster})
	if err != nil {
		return err
	}
	defer started.Stop()
	addresses, err := started.Addresses()
	if err != nil {
		return err
	}
	session, err := tuner.Open(tuner.Config{
		Qubits:         []string{qubit},
		DeviceConfig:   deviceConfig,
		NodeConfig:     nodeConfig,
		HardwareConfig: hardwareConfig,
		Clusters:       map[string]string{cluster: addresses.Cluster},
	})
	if err != nil {
		return err
	}
	defer session.Close()

	if _, err := session.Tune(target, report); err != nil {
		return err
	}
	deviceFile, err := session.DeviceFile()
	if err != nil {
		return err
	}
	fmt.Print(deviceFile)
	return nil
}

func report(event tuner.Progress) {
	if event.Event == tuner.Started {
		fmt.Printf("%s: %v\n", event.Node, event.Elements)
		return
	}
	for _, element := range event.Elements {
		fits, ok := event.Run.Fits[element]
		if !ok {
			fmt.Printf("  %s: not calibrated, %v\n", element, event.Run.Failures[element])
			continue
		}
		names := make([]string, 0, len(fits))
		for name := range fits {
			names = append(names, name)
		}
		sort.Strings(names)
		fmt.Printf("  %s:", element)
		for _, name := range names {
			fmt.Printf(" %s = %.6g", name, fits[name].Value)
		}
		fmt.Println()
	}
}

func orDefault(value, otherwise string) string {
	if value == "" {
		return otherwise
	}
	return value
}
