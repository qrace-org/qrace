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
//

// Command go uses every component of the Go module in one program: it simulates a circuit, tunes a qubit of a
// simulated chip, and starts a cloud.
//
//	go run . CHIP_FOLDER
package main

import (
	"context"
	"fmt"
	"log"
	"os"
	"path/filepath"

	qrace "github.com/qrace-org/qrace-go"
	"github.com/qrace-org/qrace-go/cloud"
	"github.com/qrace-org/qrace-go/control/qblox"
	"github.com/qrace-org/qrace-go/control/twin"
	"github.com/qrace-org/qrace-go/tuner"
)

const cloudConfig = `
server = { url = "http://127.0.0.1:8000", address = "127.0.0.1:0", folder = "%[1]s/files" }
database.url = "sqlite://%[1]s/cloud.db"
accounts.admins = ["ada@example.com"]
`

func main() {
	simulate()
	tune(os.Args[1])
	startCloud()
}

// simulate counts the outcomes of a pair of entangled qubits.
func simulate() {
	circuit := must(qrace.NewQuantumCircuit(2, 2))
	circuit.H(0)
	circuit.CX(0, 1)
	circuit.Measure([]int{0, 1}, []int{0, 1})
	result := must(qrace.Simulate(context.Background(), circuit, &qrace.SimulationOptions{Shots: 1000}))
	fmt.Println("qrace:", result.GetCounts())
}

// tune finds the frequency of a resonator on a twin of the chip in the folder.
func tune(folder string) {
	chip := must(twin.ReadChip(filepath.Join(folder, "chip.toml")))
	wiring := must(twin.ReadWiring(filepath.Join(folder, "wiring.toml")))
	started := must(twin.Start(chip, wiring, twin.Options{Cluster: "cluster0"}))
	defer started.Stop()
	addresses := must(started.Addresses())
	fmt.Println("control: a chip at", addresses.Cluster)

	session := must(tuner.Open(tuner.Config{
		Qubits:         []string{"q06"},
		DeviceConfig:   must(tuner.ReadDeviceConfig(filepath.Join(folder, "device_config.toml"))),
		NodeConfig:     must(tuner.ReadNodeConfig(filepath.Join(folder, "node_config.toml"))),
		HardwareConfig: must(qblox.ReadHardwareConfig(filepath.Join(folder, "hardware.json"))),
		Clusters:       map[string]string{"cluster0": addresses.Cluster},
	}))
	defer session.Close()
	runs := must(session.Tune("resonator_spectroscopy", nil))
	fmt.Println("tuner:", len(runs), "nodes run")
}

// startCloud starts a cloud with its files in a new folder.
func startCloud() {
	folder := must(os.MkdirTemp("", "cloud"))
	defer os.RemoveAll(folder)
	server := must(cloud.StartServer(fmt.Sprintf(cloudConfig, folder)))
	defer server.Stop()
	fmt.Println("cloud: at", server.URL())
}

// must gives a value, and ends the program if there is an error in place of it.
func must[T any](value T, err error) T {
	if err != nil {
		log.Fatal(err)
	}
	return value
}
