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

package qasm_test

import (
	"encoding/json"
	"strings"
	"testing"

	control "github.com/qrace-org/qrace/qrace-control/bindings/go"
	"github.com/qrace-org/qrace/qrace-control/bindings/go/qasm"
	"github.com/qrace-org/qrace/qrace-control/bindings/go/qblox"
	"github.com/qrace-org/qrace/qrace-control/bindings/go/schedule"
)

// formatOf is the format of the text of a document in these tests: JSON if it is an object.
func formatOf(text string) control.Format {
	if strings.HasPrefix(strings.TrimSpace(text), "{") {
		return control.JSON
	}
	return control.YAML
}

// convertToSchedule converts a program and returns the JSON of the schedule.
func convertToSchedule(program string) (string, error) {
	return convertToScheduleWith(program, qasm.Options{})
}

func convertToScheduleWith(program string, options qasm.Options) (string, error) {
	converted, err := qasm.ConvertToScheduleWith(program, options)
	if err != nil {
		return "", err
	}
	return converted.JSON()
}

func compileToDeviceTexts(scheduleText, deviceText string) (string, error) {
	gates, err := schedule.ParseSchedule(scheduleText, control.JSON)
	if err != nil {
		return "", err
	}
	device, err := schedule.ParseDeviceConfig(deviceText, formatOf(deviceText))
	if err != nil {
		return "", err
	}
	timed, err := schedule.CompileToDevice(gates, device)
	if err != nil {
		return "", err
	}
	return timed.JSON()
}

func compileProgram(program, device, hardware string, repetitions uint32) (qblox.CompiledInstructions, error) {
	return compileProgramWith(program, device, hardware, repetitions, qasm.Options{})
}

func compileProgramWith(
	program, device, hardware string, repetitions uint32, options qasm.Options,
) (qblox.CompiledInstructions, error) {
	deviceConfig, err := schedule.ParseDeviceConfig(device, formatOf(device))
	if err != nil {
		return qblox.CompiledInstructions{}, err
	}
	config, err := qblox.ParseHardwareConfig(hardware, formatOf(hardware))
	if err != nil {
		return qblox.CompiledInstructions{}, err
	}
	return qblox.CompileProgramWith(program, deviceConfig, config, repetitions, options)
}

// viewOf is what instructions hold.
func viewOf(t *testing.T, instructions qblox.ClusterInstructions) qblox.ClusterView {
	t.Helper()
	view, err := instructions.View()
	if err != nil {
		t.Fatalf("View: %v", err)
	}
	return view
}

// sameInstructions is whether the library writes two compiled instructions alike.
func sameInstructions(t *testing.T, a, b qblox.CompiledInstructions) bool {
	t.Helper()
	first, err := json.Marshal(a)
	if err != nil {
		t.Fatal(err)
	}
	second, err := json.Marshal(b)
	if err != nil {
		t.Fatal(err)
	}
	return string(first) == string(second)
}
