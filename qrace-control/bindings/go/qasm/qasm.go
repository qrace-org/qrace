// This code is part of rfqontrol.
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

// Package qasm parses OpenQASM 3 programs and converts them to schedules.
package qasm

import (
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/ffi"
)

// Parse parses an OpenQASM 3 program and returns its syntax tree as JSON text, in the shape
// of the Python package openqasm3: each node an object with its type under "node".
//
// It fails with rfqontrol.InvalidInput, naming the line and the column, if the text is not a
// program.
func Parse(program string) (string, error) {
	if err := ffi.CheckTexts("program", program); err != nil {
		return "", err
	}
	return ffi.QasmParse(program)
}

// ConvertToSchedule converts an OpenQASM 3 program to a schedule of gates that is run once,
// as JSON text that schedule.CompileToDevice takes.
//
// It fails with rfqontrol.InvalidInput if the program does not make sense, and with
// rfqontrol.Unsupported if it has what is not converted yet. Either names the line and the
// column.
func ConvertToSchedule(program string) (string, error) {
	if err := ffi.CheckTexts("program", program); err != nil {
		return "", err
	}
	return ffi.ConvertToSchedule(program)
}
