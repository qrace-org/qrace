// This code is part of alqontrol.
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
//

// Package program has the test that a circuit gives the same counts simulated and on rfqontrol's twin of a chip. It is
// run in the folder of that chip, examples/twin.
package program

import (
	"os"
	"testing"
	"time"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/twin"
)

const (
	shots = 500
	// maxDifference is the most shots that may differ: the gates and the readout are as good as a chip's.
	maxDifference = shots / 10
	timeout       = time.Minute
)

func TestACircuitGivesTheSameCountsSimulatedAndOnTheTwin(t *testing.T) {
	for name, statements := range map[string]string{
		"bell pair":        "h q[0]; cx q[0], q[1]; c = measure q;",
		"turned bell pair": "h q[0]; cx q[0], q[1]; h q; c = measure q;",
		"search": "h q; x q[0]; cz q[0], q[1]; x q[0]; h q; x q; cz q[0], q[1]; x q; h q; " +
			"c = measure q;",
		"branch": "h q[0]; c[0] = measure q[0]; if (c[0]) { x q[1]; } c[1] = measure q[1];",
	} {
		t.Run(name, func(t *testing.T) {
			program := `include "stdgates.inc"; qubit[2] q; bit[2] c; ` + statements
			circuit := must(alqontrol.QuantumCircuitFromQASM(program))
			seed := uint64(1)
			options := &alqontrol.SimulationOptions{Shots: shots, Seed: &seed}

			simulated := must(alqontrol.Simulate(t.Context(), circuit, options)).GetCounts()
			measured := runOnTwin(t, circuit)

			if differing := countDifferingShots(simulated, measured); differing > maxDifference {
				t.Errorf("%d shots differ: %v simulated, and %v on the twin", differing, simulated, measured)
			}
		})
	}
}

// runOnTwin fits a circuit to the chip, runs it there, and counts what it measured.
func runOnTwin(t *testing.T, circuit *alqontrol.QuantumCircuit) map[string]int {
	target := must(alqontrol.TargetFromDeviceConfig(string(must(os.ReadFile("device.json")))))
	fitted := must(alqontrol.Transpile(t.Context(), circuit, target, nil)).Circuit

	device := must(schedule.ReadDeviceConfig("device.json"))
	hardware := must(qblox.ReadHardwareConfig("hardware.json"))
	compiled := must(qblox.CompileProgram(must(fitted.ToQASM()), device, hardware, shots))
	instructions := compiled.Clusters["cluster"]

	seed := uint64(7)
	chip, wiring := must(twin.ReadChip("chip.toml")), must(twin.ReadWiring("wiring.toml"))
	running := must(twin.Start(chip, wiring, twin.Options{Seed: &seed}))
	defer running.Stop()
	cluster := must(qblox.Connect(must(running.Addresses()).Cluster, timeout))
	defer cluster.Close()
	for _, err := range []error{
		cluster.Prepare(instructions), cluster.Start(instructions), cluster.WaitDone(instructions, timeout),
	} {
		if err != nil {
			t.Fatal(err)
		}
	}
	measured := map[string][]float64{}
	for bit, result := range must(cluster.GetResults(instructions)) {
		measured[bit] = result.Thresholded
	}
	return must(alqontrol.GetCountsOfShots(fitted, measured))
}

// countDifferingShots counts how many shots of one run would need another value for its counts to be the other's.
func countDifferingShots(counts, others map[string]int) int {
	differing := 0
	for bits, count := range counts {
		differing += max(0, count-others[bits])
	}
	return differing
}

func must[Value any](value Value, err error) Value {
	if err != nil {
		panic(err)
	}
	return value
}
