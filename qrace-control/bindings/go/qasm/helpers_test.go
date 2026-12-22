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

package qasm_test

import (
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qasm"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
)

// convertToSchedule converts a program and returns the JSON of the schedule.
func convertToSchedule(program string) (string, error) {
	converted, err := qasm.ConvertToSchedule(program)
	return converted.JSON(), err
}

func convertToScheduleWith(program string, options qasm.Options) (string, error) {
	converted, err := qasm.ConvertToScheduleWith(program, options)
	return converted.JSON(), err
}

func compileToDeviceTexts(scheduleText, deviceText string) (string, error) {
	gates, err := schedule.ParseSchedule(scheduleText)
	if err != nil {
		return "", err
	}
	device, err := schedule.ParseDeviceConfig(deviceText)
	if err != nil {
		return "", err
	}
	timed, err := schedule.CompileToDevice(gates, device)
	return timed.JSON(), err
}

func compileProgram(program, device, hardware string, repetitions uint32) (qblox.CompiledInstructions, error) {
	return compileProgramWith(program, device, hardware, repetitions, qasm.Options{})
}

func compileProgramWith(
	program, device, hardware string, repetitions uint32, options qasm.Options,
) (qblox.CompiledInstructions, error) {
	deviceConfig, err := schedule.ParseDeviceConfig(device)
	if err != nil {
		return qblox.CompiledInstructions{}, err
	}
	config, err := qblox.ParseHardwareConfig(hardware)
	if err != nil {
		return qblox.CompiledInstructions{}, err
	}
	return qblox.CompileProgramWith(program, deviceConfig, config, repetitions, options)
}
