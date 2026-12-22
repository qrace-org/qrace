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

package qblox

import (
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/ffi"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/input"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qasm"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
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
	options, _ := qasm.Options{}.Document()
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

// DecodeResults decodes results as their UnmarshalJSON does.
func DecodeResults(text string) (map[string]AcquisitionResult, error) {
	return input.Decode[map[string]AcquisitionResult]([]byte(text))
}

// GetResultsFromJSON is what GetResults returns, read from the JSON the library writes of it.
func GetResultsFromJSON(c *Cluster, instructions ClusterInstructions) (map[string]AcquisitionResult, error) {
	var text string
	err := c.runInstructions(instructions, func(handle *ffi.QbloxCluster, document ffi.Document[ffi.ClusterInstructions]) error {
		var err error
		text, err = handle.GetResultsJSON(document)
		return err
	})
	if err != nil {
		return nil, err
	}
	return DecodeResults(text)
}
