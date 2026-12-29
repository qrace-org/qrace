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

package qblox

import (
	"github.com/qrace-org/qrace/qrace-control/bindings/go/internal/ffi"
	"github.com/qrace-org/qrace/qrace-control/bindings/go/qasm"
	"github.com/qrace-org/qrace/qrace-control/bindings/go/schedule"
)

// CompileJSON compiles as Compile does, and returns the JSON the library wrote before it is read
// into the Go types.
func CompileJSON(timed schedule.TimedSchedule, hardware HardwareConfig) (string, error) {
	compiled, err := ffi.QbloxCompile(timed.Document(), hardware.Document())
	if err != nil {
		return "", err
	}
	return compiled.JSON()
}

// CompileProgramJSON compiles as CompileProgram does, and returns the JSON the library wrote.
func CompileProgramJSON(
	program string, device schedule.DeviceConfig, hardware HardwareConfig, repetitions uint32,
) (string, error) {
	options, _ := qasm.Options{}.Build()
	compiled, err := ffi.Compile(program, device.Document(), hardware.Document(), repetitions, options)
	if err != nil {
		return "", err
	}
	return compiled.JSON()
}

// ReadInstructions has the library read a cluster's instructions, as NewClusterInstructions does.
func ReadInstructions(view ClusterView) error {
	_, err := NewClusterInstructions(view)
	return err
}
