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

package schedule_test

import (
	"errors"
	"strings"
	"testing"

	control "github.com/qrace-org/qrace/qrace-control/bindings/go"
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

// compileToDeviceTexts compiles the JSON text of a schedule with the text of a device
// configuration, JSON or YAML, and returns the JSON of the timed schedule.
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

func compileTexts(timedText, hardwareText string) (qblox.CompiledInstructions, error) {
	timed, err := schedule.ParseTimedSchedule(timedText, control.JSON)
	if err != nil {
		return qblox.CompiledInstructions{}, err
	}
	hardware, err := qblox.ParseHardwareConfig(hardwareText, formatOf(hardwareText))
	if err != nil {
		return qblox.CompiledInstructions{}, err
	}
	return qblox.Compile(timed, hardware)
}

// jsonOf is what a document writes, as a value to compare.
func jsonOf(t *testing.T, document interface{ JSON() (string, error) }) string {
	t.Helper()
	text, err := document.JSON()
	if err != nil {
		t.Fatalf("JSON: %v", err)
	}
	return text
}

func requireKind(t *testing.T, err error, kind control.ErrorKind) {
	t.Helper()
	var controlError *control.Error
	if !errors.As(err, &controlError) || controlError.Kind != kind {
		t.Fatalf("got error %v, want one of kind %v", err, kind)
	}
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
