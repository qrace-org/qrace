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

package schedule_test

import (
	"errors"
	"testing"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
)

// compileToDeviceTexts compiles the JSON text of a schedule with the text of a device
// configuration, JSON or YAML, and returns the JSON of the timed schedule.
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

func compileTexts(timedText, hardwareText string) (qblox.CompiledInstructions, error) {
	timed, err := schedule.ParseTimedSchedule(timedText)
	if err != nil {
		return qblox.CompiledInstructions{}, err
	}
	hardware, err := qblox.ParseHardwareConfig(hardwareText)
	if err != nil {
		return qblox.CompiledInstructions{}, err
	}
	return qblox.Compile(timed, hardware)
}

func requireKind(t *testing.T, err error, kind rfqontrol.ErrorKind) {
	t.Helper()
	var rfqError *rfqontrol.Error
	if !errors.As(err, &rfqError) || rfqError.Kind != kind {
		t.Fatalf("got error %v, want one of kind %v", err, kind)
	}
}
