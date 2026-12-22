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

package qblox_test

import (
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qasm"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
	sched "github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
)

// compileTexts compiles the JSON text of a timed schedule for the JSON or YAML text of a
// hardware configuration, as the typed documents the library takes: what cannot be read is the
// error of reading it.
func compileTexts(timed, hardware string) (qblox.CompiledInstructions, error) {
	schedule, err := sched.ParseTimedSchedule(timed)
	if err != nil {
		return qblox.CompiledInstructions{}, err
	}
	config, err := qblox.ParseHardwareConfig(hardware)
	if err != nil {
		return qblox.CompiledInstructions{}, err
	}
	return qblox.Compile(schedule, config)
}

func compileProgramTexts(
	program, device, hardware string, repetitions uint32,
) (qblox.CompiledInstructions, error) {
	return compileProgramTextsWith(program, device, hardware, repetitions, qasm.Options{})
}

func compileProgramTextsWith(
	program, device, hardware string, repetitions uint32, options qasm.Options,
) (qblox.CompiledInstructions, error) {
	deviceConfig, err := sched.ParseDeviceConfig(device)
	if err != nil {
		return qblox.CompiledInstructions{}, err
	}
	config, err := qblox.ParseHardwareConfig(hardware)
	if err != nil {
		return qblox.CompiledInstructions{}, err
	}
	return qblox.CompileProgramWith(program, deviceConfig, config, repetitions, options)
}
