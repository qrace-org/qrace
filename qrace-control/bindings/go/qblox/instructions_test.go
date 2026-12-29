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

package qblox_test

import (
	"bytes"
	"encoding/json"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"maps"

	control "github.com/qrace-org/qrace/qrace-control/bindings/go"
	"github.com/qrace-org/qrace/qrace-control/bindings/go/qblox"
	sched "github.com/qrace-org/qrace/qrace-control/bindings/go/schedule"
)

const examples = "../../../crates/interface/rust/examples/data/"

// timetagSchedule uses every setting of a channel of a QTM.
const timetagSchedule = `{"name": "timed", "repetitions": 2, "operations": [
    {"time": 0, "name": "Timetag", "duration": 1e-6, "port": "qe0:in", "acq_label": "arrival",
     "time_source": "last", "time_ref": "port", "time_ref_port": "qe0:ref"},
    {"time": 0, "name": "TriggerCount", "duration": 1e-6, "port": "qe0:ref", "clock": "digital",
     "acq_label": "clicks"}]}`

// compiledByRust is the JSON the library compiles each of the fixtures to: the example programs,
// and schedules that use the settings of trigger counts and of a QTM.
func compiledByRust(t *testing.T) map[string]string {
	t.Helper()
	read := func(name string) string {
		text, err := os.ReadFile(filepath.Join(examples, name))
		if err != nil {
			t.Fatal(err)
		}
		return string(text)
	}
	compiled := map[string]string{}
	for _, program := range []struct{ name, device, hardware string }{
		{"program.qasm", "device_config.yaml", "hardware_config.json"},
		{"calibrated.qasm", "device_config.yaml", "hardware_config.json"},
		{"feedback.qasm", "device_config.yaml", "hardware_config.json"},
		{"two_qubits.qasm", "two_qubits_device_config.json", "two_qubits_hardware_config.json"},
	} {
		device, err := sched.ReadDeviceConfig(filepath.Join(examples, program.device))
		if err != nil {
			t.Fatal(err)
		}
		hardware, err := qblox.ReadHardwareConfig(filepath.Join(examples, program.hardware))
		if err != nil {
			t.Fatal(err)
		}
		text, err := qblox.CompileProgramJSON(read(program.name), device, hardware, 3)
		if err != nil {
			t.Fatalf("%s: %v", program.name, err)
		}
		compiled[program.name] = text
	}
	for name, texts := range map[string][2]string{
		"readout": {schedule, hardwareConfig},
		"counts":  {countSchedule, countConfig},
		"QTM":     {timetagSchedule, timetagConfig},
	} {
		timed, err := sched.ParseTimedSchedule(texts[0], control.JSON)
		if err != nil {
			t.Fatal(err)
		}
		hardware, err := qblox.ParseHardwareConfig(texts[1], control.JSON)
		if err != nil {
			t.Fatal(err)
		}
		text, err := qblox.CompileJSON(timed, hardware)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		compiled[name] = text
	}
	return compiled
}

// The Go types hold every attribute that the library writes, of the type it writes, and write
// back the same JSON: what Go does not read would be lost in a view that is changed and made
// into instructions again.
func TestCompiledInstructionsAreReadWholeAndWrittenBackAsTheLibraryWroteThem(t *testing.T) {
	for name, text := range compiledByRust(t) {
		var clusters map[string]json.RawMessage
		if err := json.Unmarshal([]byte(text), &clusters); err != nil {
			t.Fatal(err)
		}
		delete(clusters, "generic")
		for cluster, written := range clusters {
			decoder := json.NewDecoder(bytes.NewReader(written))
			decoder.DisallowUnknownFields()
			var view qblox.ClusterView
			if err := decoder.Decode(&view); err != nil {
				t.Errorf("%s, %s: %v", name, cluster, err)
				continue
			}
			rewritten, err := json.Marshal(view)
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			var expected, actual any
			if err := json.Unmarshal(written, &expected); err != nil {
				t.Fatal(err)
			}
			if err := json.Unmarshal(rewritten, &actual); err != nil {
				t.Fatal(err)
			}
			if !reflect.DeepEqual(actual, expected) {
				t.Errorf("%s, %s: the library wrote\n%s\nand Go writes\n%s", name, cluster, written, rewritten)
			}
		}
	}
}

// What is compiled is the library's: a view of it, made into instructions again, is the same,
// and the instructions are written as the library wrote them.
func TestInstructionsAreTheLibrarysAndAViewMakesThemAgain(t *testing.T) {
	timed, err := sched.ParseTimedSchedule(timetagSchedule, control.JSON)
	if err != nil {
		t.Fatal(err)
	}
	hardware, err := qblox.ParseHardwareConfig(timetagConfig, control.JSON)
	if err != nil {
		t.Fatal(err)
	}
	text, err := qblox.CompileJSON(timed, hardware)
	if err != nil {
		t.Fatal(err)
	}
	compiled, err := qblox.Compile(timed, hardware)
	if err != nil {
		t.Fatal(err)
	}
	written, err := json.Marshal(compiled)
	if err != nil {
		t.Fatal(err)
	}
	var expected, actual any
	if err := json.Unmarshal([]byte(text), &expected); err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(written, &actual); err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(actual, expected) {
		t.Errorf("the library wrote\n%s\nand Go writes\n%s", text, written)
	}

	instructions := compiled.Clusters[clusterName]
	again, err := qblox.NewClusterInstructions(viewOf(t, instructions))
	if err != nil {
		t.Fatal(err)
	}
	if jsonOf(t, again) != jsonOf(t, instructions) {
		t.Errorf("a view makes\n%s\nof\n%s", jsonOf(t, again), jsonOf(t, instructions))
	}
	var read qblox.CompiledInstructions
	if err := json.Unmarshal(written, &read); err != nil || jsonOf(t, read.Clusters[clusterName]) != jsonOf(t, instructions) {
		t.Errorf("read back with error %v", err)
	}
	if _, err := (qblox.ClusterInstructions{}).View(); err == nil {
		t.Error("the zero instructions have a view")
	}
}

// A misspelt attribute is not dropped: reading it fails.
func TestAnAttributeTheGoTypesLackIsNotIgnored(t *testing.T) {
	text := compiledByRust(t)["readout"]
	misspelt := strings.Replace(text, `"nco_en"`, `"nco_enabled"`, 1)
	var compiled qblox.CompiledInstructions
	if err := json.Unmarshal([]byte(misspelt), &compiled); err == nil || !strings.Contains(err.Error(), "nco_en") {
		t.Errorf("read with an attribute misspelt, error %v", err)
	}
	var clusters map[string]json.RawMessage
	if err := json.Unmarshal([]byte(misspelt), &clusters); err != nil {
		t.Fatal(err)
	}
	decoder := json.NewDecoder(bytes.NewReader(clusters[clusterName]))
	decoder.DisallowUnknownFields()
	var view qblox.ClusterView
	if err := decoder.Decode(&view); err == nil || !strings.Contains(err.Error(), "nco_enabled") {
		t.Errorf("a view read with an attribute Go lacks, error %v", err)
	}
}

// Each constant of the types of the instructions is a value the library reads, and a value that
// is none of them is refused before it reaches a cluster.
func TestEachConstantIsAValueTheLibraryReads(t *testing.T) {
	instructions := viewOf(t, compile(t))
	instructions.Modules = maps.Clone(instructions.Modules)
	module := instructions.Modules[qrmSlot]
	sequencer := module.Sequencers[0]
	mapping := &sequencer.AcqHardwareMapping[0]
	timetag := &qblox.TimetagSettings{}
	sequencer.Settings.Timetag = timetag
	mapping.CountThreshold = &qblox.CountThreshold{Threshold: 1, Condition: qblox.TriggerLessThan}
	module.Sequencers[0] = sequencer
	instructions.Modules[qrmSlot] = module

	set := func(field string, value string) {
		switch field {
		case "reference_source":
			instructions.Settings.ReferenceSource = qblox.ReferenceSource(value)
		case "instrument_type":
			module.InstrumentType = qblox.ModuleType(value)
		case "lo_calibration":
			module.Settings.Out0LoFreqCalTypeDefault = qblox.LoCalibration(value)
		case "sideband_calibration":
			sequencer.Settings.AutoSidebandCal = qblox.SidebandCalibration(value)
		case "protocol":
			mapping.Protocol = qblox.AcquisitionProtocol(value)
		case "bin_mode":
			mapping.BinMode = qblox.BinMode(value)
		case "condition":
			mapping.CountThreshold.Condition = qblox.TriggerCondition(value)
		case "time_source":
			timetag.TimeSource = (*qblox.TimeSource)(&value)
		case "time_ref":
			timetag.TimeRef = (*qblox.TimeRef)(&value)
		case "scope_trace_type":
			timetag.ScopeTraceType = (*qblox.ScopeTraceType)(&value)
		}
		module.Sequencers[0] = sequencer
		instructions.Modules[qrmSlot] = module
	}
	for field, values := range map[string][]string{
		"reference_source": {string(qblox.ReferenceInternal), string(qblox.ReferenceExternal)},
		"instrument_type": {
			string(qblox.ModuleQCM), string(qblox.ModuleQRM), string(qblox.ModuleQCMRF), string(qblox.ModuleQRMRF),
			string(qblox.ModuleQRC), string(qblox.ModuleQTM), string(qblox.ModuleQSM),
		},
		"lo_calibration": {
			string(qblox.LoCalibrationOff), string(qblox.LoCalibrationOnLoFreqChange),
			string(qblox.LoCalibrationOnLoIntermFreqChange),
		},
		"sideband_calibration": {
			string(qblox.SidebandCalibrationOff), string(qblox.SidebandCalibrationOnIntermFreqChange),
		},
		"protocol": {
			string(qblox.SSBIntegrationComplex), string(qblox.NumericalSeparatedWeightedIntegration),
			string(qblox.ThresholdedIQIntegration), string(qblox.Trace), string(qblox.TriggerCount),
			string(qblox.ThresholdedTriggerCount), string(qblox.Timetag), string(qblox.TimetagTrace),
		},
		"bin_mode":  {string(qblox.BinModeAverage), string(qblox.BinModeAppend), string(qblox.BinModeDistribution)},
		"condition": {string(qblox.TriggerLessThan), string(qblox.TriggerGreaterThanEqualTo)},
		"time_source": {
			string(qblox.TimeSourceFirst), string(qblox.TimeSourceSecond), string(qblox.TimeSourceLast),
		},
		"time_ref": {
			string(qblox.TimeRefStart), string(qblox.TimeRefEnd), string(qblox.TimeRefFirst),
			string(qblox.TimeRefTimestamp), string(qblox.TimeRefPort),
		},
		"scope_trace_type": {string(qblox.ScopeTraceScope), string(qblox.ScopeTraceTimetag)},
	} {
		for _, value := range values {
			set(field, value)
			if err := qblox.ReadInstructions(instructions); err != nil {
				t.Errorf("%s %q: %v", field, value, err)
			}
		}
		set(field, "sideways")
		err := qblox.ReadInstructions(instructions)
		if controlError := requireKind(t, err, control.InvalidInput); !strings.Contains(controlError.Message, "sideways") {
			t.Errorf("%s: %s", field, controlError.Message)
		}
		set(field, values[0])
	}
}
