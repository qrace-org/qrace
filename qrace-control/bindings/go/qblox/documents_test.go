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
	"encoding/json"
	"os"
	"path/filepath"
	"strings"
	"testing"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
	sched "github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
)

func jsonOf(t *testing.T, document interface{ JSON() (string, error) }) string {
	t.Helper()
	text, err := document.JSON()
	if err != nil {
		t.Fatalf("JSON: %v", err)
	}
	return text
}

func TestAHardwareConfigIsReadFromTextOfEitherFormatAndFromAFile(t *testing.T) {
	fromJSON, err := qblox.ParseHardwareConfig(hardwareConfig, rfqontrol.JSON)
	if err != nil {
		t.Fatal(err)
	}
	fromYAML, err := qblox.ParseHardwareConfig(hardwareConfigYAML, rfqontrol.YAML)
	if err != nil {
		t.Fatal(err)
	}
	if jsonOf(t, fromJSON) != jsonOf(t, fromYAML) {
		t.Errorf("the same configuration in two formats is\n%s\nand\n%s", jsonOf(t, fromJSON), jsonOf(t, fromYAML))
	}
	path := filepath.Join(t.TempDir(), "hardware.yml")
	if err := os.WriteFile(path, []byte(hardwareConfigYAML), 0o600); err != nil {
		t.Fatal(err)
	}
	fromFile, err := qblox.ReadHardwareConfig(path)
	if err != nil || jsonOf(t, fromFile) != jsonOf(t, fromJSON) {
		t.Errorf("a file is read as %v, error %v", fromFile, err)
	}
	var config map[string]any
	if err := json.Unmarshal([]byte(hardwareConfig), &config); err != nil {
		t.Fatal(err)
	}
	fromValue, err := qblox.NewHardwareConfig(config)
	if err != nil || jsonOf(t, fromValue) != jsonOf(t, fromJSON) {
		t.Errorf("a map is read as %v, error %v", fromValue, err)
	}
}

func TestAHardwareConfigThatIsWrongIsNeverMade(t *testing.T) {
	for name, text := range map[string]string{
		"not a configuration": "[1, 2]",
		"an attribute it does not have": strings.Replace(
			hardwareConfig, `"connectivity"`, `"connectivty"`, 1),
		"an attribute of the wrong type": strings.Replace(
			hardwareConfig, `"hardware_options": {`, `"hardware_options": 3, "x": {`, 1),
		"a module in a slot a cluster lacks": strings.Replace(hardwareConfig, `"4": {`, `"99": {`, 1),
		"a zero byte":                        hardwareConfig + "\x00",
	} {
		config, err := qblox.ParseHardwareConfig(text, rfqontrol.JSON)
		requireKind(t, err, rfqontrol.InvalidInput)
		if _, err := config.JSON(); err == nil {
			t.Errorf("%s: a configuration was made of it", name)
		}
	}
	_, err := qblox.ParseHardwareConfig(hardwareConfig, rfqontrol.TOML)
	rfqError := requireKind(t, err, rfqontrol.InvalidInput)
	if !strings.Contains(rfqError.Message, "is read from JSON or YAML, not from TOML") {
		t.Error(rfqError.Message)
	}
}

func TestAFileOfAnotherKindIsInvalidInput(t *testing.T) {
	_, err := qblox.ReadHardwareConfig(filepath.Join(t.TempDir(), "hardware.ini"))
	rfqError := requireKind(t, err, rfqontrol.InvalidInput)
	if !strings.Contains(rfqError.Message, ".ini") {
		t.Error(rfqError.Message)
	}
	_, err = qblox.ReadHardwareConfig(filepath.Join(t.TempDir(), "missing.json"))
	requireKind(t, err, rfqontrol.InvalidInput)
}

func TestTheZeroValueOfADocumentIsNotCompiled(t *testing.T) {
	timed, err := sched.ParseTimedSchedule(schedule, rfqontrol.JSON)
	if err != nil {
		t.Fatal(err)
	}
	hardware, err := qblox.ParseHardwareConfig(hardwareConfig, rfqontrol.JSON)
	if err != nil {
		t.Fatal(err)
	}
	for name, call := range map[string]func() error{
		"no schedule": func() error { _, err := qblox.Compile(sched.TimedSchedule{}, hardware); return err },
		"no hardware": func() error { _, err := qblox.Compile(timed, qblox.HardwareConfig{}); return err },
		"no device": func() error {
			_, err := qblox.CompileProgram("qubit q;", sched.DeviceConfig{}, hardware, 1)
			return err
		},
	} {
		if err := call(); err == nil {
			t.Errorf("%s: compiled", name)
		} else if rfqError := requireKind(t, err, rfqontrol.InvalidInput); !strings.HasPrefix(rfqError.Message, "invalid input: the zero ") {
			t.Errorf("%s: %s", name, rfqError.Message)
		}
	}
	if _, err := json.Marshal(qblox.HardwareConfig{}); err == nil {
		t.Error("the zero configuration was written")
	}
}

func TestADocumentIsWrittenAndReadAsJSONAndCheckedOnTheWay(t *testing.T) {
	config, err := qblox.ParseHardwareConfig(hardwareConfig, rfqontrol.JSON)
	if err != nil {
		t.Fatal(err)
	}
	written, err := json.Marshal(struct {
		Hardware qblox.HardwareConfig `json:"hardware"`
	}{config})
	if err != nil {
		t.Fatal(err)
	}
	var read struct {
		Hardware qblox.HardwareConfig `json:"hardware"`
	}
	if err := json.Unmarshal(written, &read); err != nil || jsonOf(t, read.Hardware) != jsonOf(t, config) {
		t.Errorf("read %v, error %v", read.Hardware, err)
	}
	err = json.Unmarshal([]byte(`{"hardware": {"connectivity": 3}}`), &read)
	requireKind(t, err, rfqontrol.InvalidInput)
}
