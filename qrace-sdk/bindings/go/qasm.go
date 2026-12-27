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
	layer "github.com/chalmersnextlabs/alqontrol/bindings/go/internal/generated/alqontrol"
)

// FormatQASM writes a program the one way the library writes OpenQASM 3: a statement a line, blocks indented by four
// spaces. Comments are not kept.
func FormatQASM(qasm string) (string, error) {
	return layer.FormatQasm(&qasm)
}

// ConvertQASM2 writes an OpenQASM 2 program as OpenQASM 3, each statement on the line it was on.
func ConvertQASM2(qasm string) (string, error) {
	return layer.ConvertQasm2(&qasm)
}
