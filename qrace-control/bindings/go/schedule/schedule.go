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

// Package schedule compiles schedules of gates and pulse-level operations to timed schedules.
package schedule

import (
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/ffi"
)

// CompileToDevice compiles a schedule of gates and pulse-level operations to a timed
// schedule, as JSON text that qblox.Compile takes.
//
// scheduleJSON is a schedule: name, repetitions, clocks and operations. deviceConfig is the
// text of a qblox-scheduler device configuration file, JSON or YAML.
//
// It fails with rfqontrol.InvalidInput if the schedule cannot be compiled with the device
// configuration, and with rfqontrol.Unsupported if it needs what rfqontrol does not do yet.
func CompileToDevice(scheduleJSON, deviceConfig string) (string, error) {
	err := ffi.CheckTexts("scheduleJSON", scheduleJSON, "deviceConfig", deviceConfig)
	if err != nil {
		return "", err
	}
	return ffi.CompileToDevice(scheduleJSON, deviceConfig)
}
