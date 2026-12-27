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

package alqontrol

import (
	"context"

	layer "github.com/chalmersnextlabs/alqontrol/bindings/go/internal/generated/alqontrol"
)

// NumTurns is how many calls that may take long run at once.
var NumTurns = cap(turns)

// RunLong makes a call as those that may take long are made. The call is given what it can read its circuit with.
func RunLong(ctx context.Context, circuit *QuantumCircuit, call func(toQASM func() string) error) error {
	_, err := runLong(ctx, circuit, func(circuit *layer.QuantumCircuit) (any, error) {
		return nil, call(func() string { return must(layer.QuantumCircuitToQasm(circuit)) })
	})
	return err
}
