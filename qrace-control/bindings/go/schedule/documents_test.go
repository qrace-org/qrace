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
	"encoding/json"
	"strings"
	"testing"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
)

func TestSchedulesAndDeviceConfigsAreReadFromTextFilesAndValues(t *testing.T) {
	fromText, err := schedule.ParseSchedule(readFile(t, "gates.json"))
	if err != nil {
		t.Fatal(err)
	}
	fromFile, err := schedule.ReadSchedule(dataFolder + "gates.json")
	if err != nil || fromFile.JSON() != fromText.JSON() {
		t.Errorf("a file is read as %v, error %v", fromFile.JSON(), err)
	}
	var value map[string]any
	if err := json.Unmarshal([]byte(readFile(t, "gates.json")), &value); err != nil {
		t.Fatal(err)
	}
	fromValue, err := schedule.NewSchedule(value)
	if err != nil || fromValue.JSON() != fromText.JSON() {
		t.Errorf("a map is read as %v, error %v", fromValue.JSON(), err)
	}
	device, err := schedule.ReadDeviceConfig(dataFolder + "device_config.yaml")
	if err != nil {
		t.Fatal(err)
	}
	timed, err := schedule.CompileToDevice(fromText, device)
	if err != nil {
		t.Fatal(err)
	}
	again, err := schedule.ParseTimedSchedule(timed.JSON())
	if err != nil || again.JSON() != timed.JSON() {
		t.Errorf("a timed schedule is read again as %v, error %v", again.JSON(), err)
	}
}

func TestADocumentThatIsWrongIsNeverMade(t *testing.T) {
	_, err := schedule.ParseSchedule(strings.Replace(readFile(t, "gates.json"), `"repetitions"`, `"repetitons"`, 1))
	requireKind(t, err, rfqontrol.InvalidInput)
	// A timed schedule has what a schedule does not: the time of each operation.
	_, err = schedule.ParseSchedule(readFile(t, "schedule.json"))
	requireKind(t, err, rfqontrol.InvalidInput)
	_, err = schedule.ParseDeviceConfig("elements: 3")
	requireKind(t, err, rfqontrol.InvalidInput)
	_, err = schedule.ReadDeviceConfig(dataFolder + "gates.txt")
	requireKind(t, err, rfqontrol.InvalidInput)
}

func TestTheZeroValueOfADocumentIsNotCompiled(t *testing.T) {
	device, err := schedule.ReadDeviceConfig(dataFolder + "device_config.yaml")
	if err != nil {
		t.Fatal(err)
	}
	gates, err := schedule.ReadSchedule(dataFolder + "gates.json")
	if err != nil {
		t.Fatal(err)
	}

	_, err = schedule.CompileToDevice(schedule.Schedule{}, device)
	requireKind(t, err, rfqontrol.InvalidInput)
	_, err = schedule.CompileToDevice(gates, schedule.DeviceConfig{})
	requireKind(t, err, rfqontrol.InvalidInput)
	if _, err := json.Marshal(schedule.TimedSchedule{}); err == nil {
		t.Error("the zero timed schedule was written")
	}
}
