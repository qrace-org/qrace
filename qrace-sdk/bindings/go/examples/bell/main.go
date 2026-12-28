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

// Command bell entangles two qubits and measures them.
package main

import (
	"context"
	"fmt"
	"log"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
)

func main() {
	circuit, err := alqontrol.NewQuantumCircuit(2, 2)
	if err != nil {
		log.Fatal(err)
	}
	circuit.H(0)
	circuit.CX(0, 1)
	circuit.Measure([]int{0, 1}, []int{0, 1})

	drawing, err := circuit.Draw(nil)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(drawing)

	seed := uint64(7)
	options := &alqontrol.SimulationOptions{Shots: 1000, Seed: &seed}
	result, err := alqontrol.Simulate(context.Background(), circuit, options)
	if err != nil {
		log.Fatal(err)
	}
	counts := result.GetCounts()
	for _, bits := range []string{"00", "11"} {
		fmt.Printf("%s: %d\n", bits, counts[bits])
	}

	program, err := circuit.ToQASM()
	if err != nil {
		log.Fatal(err)
	}
	fmt.Print(program)
}
