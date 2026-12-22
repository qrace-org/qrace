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
	"runtime"
	"strings"
	"testing"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
)

func TestSchedulesAndDeviceConfigsAreReadFromTextFilesAndValues(t *testing.T) {
	fromText, err := schedule.ParseSchedule(readFile(t, "gates.json"), rfqontrol.JSON)
	if err != nil {
		t.Fatal(err)
	}
	fromFile, err := schedule.ReadSchedule(dataFolder + "gates.json")
	if err != nil || jsonOf(t, fromFile) != jsonOf(t, fromText) {
		t.Errorf("a file is read as %v, error %v", jsonOf(t, fromFile), err)
	}
	for strategy, want := range map[schedule.SchedulingStrategy]string{
		schedule.ASAP: `"asap"`, schedule.ALAP: `"alap"`,
	} {
		made, err := schedule.NewDeviceConfig("device", strategy)
		if err != nil || !strings.Contains(jsonOf(t, made), `"scheduling_strategy":`+want) {
			t.Errorf("a device config of %d is %v, error %v", strategy, jsonOf(t, made), err)
		}
	}
	_, err = schedule.NewDeviceConfig("device", 7)
	requireKind(t, err, rfqontrol.InvalidInput)
	device, err := schedule.ReadDeviceConfig(dataFolder + "device_config.yaml")
	if err != nil {
		t.Fatal(err)
	}
	again, err := schedule.ParseDeviceConfig(jsonOf(t, device), rfqontrol.JSON)
	if err != nil || jsonOf(t, again) != jsonOf(t, device) {
		t.Errorf("a device configuration is read again as %v, error %v", jsonOf(t, again), err)
	}
	timed, err := schedule.CompileToDevice(fromText, device)
	if err != nil {
		t.Fatal(err)
	}
	reread, err := schedule.ParseTimedSchedule(jsonOf(t, timed), rfqontrol.JSON)
	if err != nil || jsonOf(t, reread) != jsonOf(t, timed) {
		t.Errorf("a timed schedule is read again as %v, error %v", jsonOf(t, reread), err)
	}
}

func TestADocumentThatIsWrongIsNeverMade(t *testing.T) {
	gates := readFile(t, "gates.json")
	for name, read := range map[string]func() error{
		"misspelt": func() error {
			_, err := schedule.ParseSchedule(strings.Replace(gates, `"repetitions"`, `"repetitons"`, 1), rfqontrol.JSON)
			return err
		},
		// A timed schedule has what a schedule does not: the time of each operation.
		"timed": func() error {
			_, err := schedule.ParseSchedule(readFile(t, "schedule.json"), rfqontrol.JSON)
			return err
		},
		"run never": func() error {
			_, err := schedule.ParseSchedule(strings.Replace(gates, `"repetitions": 1024`, `"repetitions": 0`, 1), rfqontrol.JSON)
			return err
		},
		"not a device": func() error {
			_, err := schedule.ParseDeviceConfig("elements: 3", rfqontrol.YAML)
			return err
		},
		"YAML schedule": func() error {
			_, err := schedule.ParseSchedule(gates, rfqontrol.YAML)
			return err
		},
		"no format": func() error {
			_, err := schedule.ParseSchedule(gates, rfqontrol.Format(7))
			return err
		},
		"zero byte": func() error {
			_, err := schedule.ParseSchedule(gates+"\x00", rfqontrol.JSON)
			return err
		},
		"no file": func() error {
			_, err := schedule.ReadDeviceConfig(dataFolder + "gates.txt")
			return err
		},
		"not JSON": func() error {
			var read schedule.Schedule
			return json.Unmarshal([]byte(`{"name": 3}`), &read)
		},
	} {
		if err := read(); err == nil {
			t.Errorf("%s: read", name)
		} else {
			requireKind(t, err, rfqontrol.InvalidInput)
		}
	}
}

func TestTheZeroValueOfADocumentIsRefused(t *testing.T) {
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
	_, err = json.Marshal(schedule.TimedSchedule{})
	if err == nil || !strings.Contains(err.Error(), "the zero schedule.TimedSchedule holds none") {
		t.Errorf("the zero timed schedule was written, or %v", err)
	}
}

// A document is freed once nothing refers to it, and what was made of it stands on its own.
func TestADocumentOutlivesNothingThatNeedsIt(t *testing.T) {
	device, err := schedule.ReadDeviceConfig(dataFolder + "device_config.yaml")
	if err != nil {
		t.Fatal(err)
	}
	var timed []schedule.TimedSchedule
	for range 20 {
		gates, err := schedule.ReadSchedule(dataFolder + "gates.json")
		if err != nil {
			t.Fatal(err)
		}
		compiled, err := schedule.CompileToDevice(gates, device)
		if err != nil {
			t.Fatal(err)
		}
		timed = append(timed, compiled)
		runtime.GC()
	}
	for _, compiled := range timed {
		if jsonOf(t, compiled) != jsonOf(t, timed[0]) {
			t.Error("a timed schedule changed once what it was compiled from was freed")
		}
	}
}
