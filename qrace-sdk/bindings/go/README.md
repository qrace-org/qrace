# alqontrol for Go

Quantum circuits as OpenQASM 3 programs: built with Qiskit's names, drawn, simulated and fitted to a device in Go,
with no Python.

> The address of the module is a placeholder. Nothing is published, and `go get` does not find it.

```go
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

	options := &alqontrol.SimulationOptions{Shots: 1000}
	result, err := alqontrol.Simulate(context.Background(), circuit, options)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(result.GetCounts())
}
```

It needs Go 1.24 or later with cgo and a C compiler, on Linux with glibc 2.34 or later (x86_64 or arm64) or on macOS
(arm64).
