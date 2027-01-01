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
	"encoding/json"
	"math"
	"reflect"
	"strings"
	"testing"

	"github.com/qrace-org/qrace-go/control/internal/testutils"
	"github.com/qrace-org/qrace-go/control/qblox"
)

const (
	qtmSlot      = 5
	inputChannel = 4
	// A QTM with a switch on an output, and a detector and a reference on inputs.
	timetagConfig = `{
        "hardware_description": {"cluster0": {"instrument_type": "Cluster", "ref": "internal", "modules": {
            "5": {"instrument_type": "QTM"}}}},
        "hardware_options": {"digitization_thresholds": {"qe0:in-digital": {"analog_threshold": 0.5}}},
        "connectivity": {"graph": [
            ["cluster0.module5.digital_output_0", "qe0:switch"],
            ["cluster0.module5.digital_input_4", "qe0:in"],
            ["cluster0.module5.digital_input_6", "qe0:ref"]
        ]}
    }`
)

func connectToQTM(t *testing.T) *qblox.Cluster {
	t.Helper()
	address := testutils.StartQbloxEmulator(t, "--module", "2=qcm", "--module", "4=qrm", "--module", "5=qtm")
	cluster, err := qblox.Connect(t.Context(), address, timeout)
	if err != nil {
		t.Fatalf("Connect: %v", err)
	}
	t.Cleanup(cluster.Close)
	return cluster
}

// runOnQTM compiles operations, as JSON, and runs them: two repetitions.
func runOnQTM(t *testing.T, cluster *qblox.Cluster, operations string) map[string]qblox.AcquisitionResult {
	t.Helper()
	compiled, err := compileTexts(`{"name": "timed", "repetitions": 2, "operations": [`+operations+`]}`, timetagConfig)
	if err != nil {
		t.Fatalf("Compile: %v", err)
	}
	instructions := compiled.Clusters[clusterName]
	if err := cluster.Prepare(t.Context(), instructions); err != nil {
		t.Fatalf("Prepare: %v", err)
	}
	if err := cluster.Start(t.Context(), instructions); err != nil {
		t.Fatalf("Start: %v", err)
	}
	if err := cluster.WaitDone(t.Context(), instructions, timeout); err != nil {
		t.Fatalf("WaitDone: %v", err)
	}
	results := getResults(t, cluster, instructions)
	return results
}

func TestTimesAndCountsComeBack(t *testing.T) {
	cluster := connectToQTM(t)

	results := runOnQTM(t, cluster, `
        {"time": 0, "name": "MarkerPulse", "duration": 1e-7, "port": "qe0:switch"},
        {"time": 0, "name": "Timetag", "duration": 1e-6, "port": "qe0:in", "acq_label": "arrival",
         "average_segment_repetitions": false},
        {"time": 0, "name": "TriggerCount", "duration": 1e-6, "port": "qe0:ref", "clock": "digital",
         "acq_label": "clicks"}`)

	// The emulator acquires nothing: a time for each repetition, without a value.
	arrival := results["arrival"]
	if arrival.Protocol != qblox.Timetag || arrival.Repetitions != 2 || len(arrival.Times) != 2 {
		t.Fatalf("arrival %+v", arrival)
	}
	if !math.IsNaN(arrival.Times[0]) || arrival.IQ != nil || arrival.Thresholded != nil || arrival.Counts != nil {
		t.Errorf("arrival %+v", arrival)
	}
	if clicks := results["clicks"]; clicks.Protocol != qblox.TriggerCount || len(clicks.Counts) != 1 || clicks.Times != nil {
		t.Errorf("clicks %+v", clicks)
	}
	config, err := cluster.GetIOChannelConfig(t.Context(), qtmSlot, inputChannel)
	if err != nil || config["out_mode"] != "disabled" || config["in_threshold_primary"] != 0.5 {
		t.Errorf("the input is set up as %v, %v", config, err)
	}
	if config, err := cluster.GetIOChannelConfig(t.Context(), qtmSlot, 0); err != nil || config["out_mode"] != "sequencer" {
		t.Errorf("the output is set up as %v, %v", config, err)
	}
}

func TestTheSettingsOfAQTMAreKeptByCompiledInstructions(t *testing.T) {
	compiled, err := compileTexts(`{"name": "timed", "repetitions": 2, "operations": [
        {"time": 0, "name": "Timetag", "duration": 1e-6, "port": "qe0:in", "acq_label": "arrival",
         "time_source": "last", "time_ref": "port", "time_ref_port": "qe0:ref"},
        {"time": 0, "name": "TriggerCount", "duration": 1e-6, "port": "qe0:ref", "clock": "digital",
         "acq_label": "clicks"}]}`, timetagConfig)
	if err != nil {
		t.Fatalf("Compile: %v", err)
	}

	settings := viewOf(t, compiled.Clusters[clusterName]).Modules[qtmSlot].Sequencers[inputChannel].Settings

	timetag := settings.Timetag
	if timetag == nil || timetag.AnalogThreshold == nil || *timetag.AnalogThreshold != 0.5 {
		t.Fatalf("settings %+v", settings)
	}
	if *timetag.TimeSource != "last" || *timetag.TimeRef != "port" || *timetag.TimeRefChannel != 6 {
		t.Errorf("times are taken as %v, %v, %v", *timetag.TimeSource, *timetag.TimeRef, *timetag.TimeRefChannel)
	}
	// Written and read again, the instructions are the same.
	text, err := json.Marshal(compiled)
	if err != nil {
		t.Fatal(err)
	}
	var read qblox.CompiledInstructions
	if err := json.Unmarshal(text, &read); err != nil {
		t.Fatal(err)
	}
	if !sameInstructions(t, read, compiled) {
		t.Errorf("read back as %+v", read)
	}
}

func TestATraceOfTimesIsAListForEachWindow(t *testing.T) {
	cluster := connectToQTM(t)

	results := runOnQTM(t, cluster, `
        {"time": 0, "name": "TimetagTrace", "duration": 1e-6, "port": "qe0:in", "acq_label": "trace"}`)

	trace := results["trace"]
	if trace.Protocol != qblox.TimetagTrace || !reflect.DeepEqual(trace.TimeTraces, [][]float64{{}, {}}) {
		t.Errorf("trace %+v", trace)
	}
	if trace.IQ != nil || trace.Times != nil {
		t.Errorf("trace %+v", trace)
	}
}

func TestResultsOfAQTMAreWrittenAndReadAsJSON(t *testing.T) {
	results := map[string]qblox.AcquisitionResult{
		"arrival": {Protocol: qblox.Timetag, BinMode: "append", Repetitions: 2, Times: []float64{12.5, math.NaN()}},
		"trace": {Protocol: qblox.TimetagTrace, BinMode: "append", Repetitions: 2,
			TimeTraces: [][]float64{{1, 2.5}, {}}},
	}

	text, err := json.Marshal(results)

	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(text), `"values":[12.5,null]`) || !strings.Contains(string(text), `"values":[[1,2.5],[]]`) {
		t.Errorf("written as %s", text)
	}
	var read map[string]qblox.AcquisitionResult
	if err := json.Unmarshal(text, &read); err != nil {
		t.Fatal(err)
	}
	if arrival := read["arrival"]; len(arrival.Times) != 2 || arrival.Times[0] != 12.5 || !math.IsNaN(arrival.Times[1]) {
		t.Errorf("arrival %+v", arrival)
	}
	if !reflect.DeepEqual(read["trace"], results["trace"]) {
		t.Errorf("trace %+v", read["trace"])
	}
}

func TestAChannelOfAQTMIsReadAndUpdated(t *testing.T) {
	cluster := connectToQTM(t)

	if err := cluster.UpdateIOChannelConfig(t.Context(), qtmSlot, 0, map[string]any{"out_mode": "high"}); err != nil {
		t.Fatal(err)
	}

	if config, err := cluster.GetIOChannelConfig(t.Context(), qtmSlot, 0); err != nil || config["out_mode"] != "high" {
		t.Errorf("the channel is set up as %v, %v", config, err)
	}
	if data, err := cluster.GetIOChannelScopeData(t.Context(), qtmSlot, 0); err != nil || len(data) != 0 {
		t.Errorf("the scope recorded %v, %v", data, err)
	}
	if err := cluster.UpdateIOChannelConfig(t.Context(), qtmSlot, 0, map[string]any{"no_such": 1}); !isInvalidInput(err) {
		t.Errorf("a setting that is not there gave %v", err)
	}
	if _, err := cluster.GetIOChannelConfig(t.Context(), qrmSlot, 0); !isInvalidInput(err) {
		t.Errorf("a channel of a module that is no QTM gave %v", err)
	}
	if _, err := cluster.GetIOChannelScopeData(t.Context(), qrmSlot, 0); !isInvalidInput(err) {
		t.Errorf("the scope of a channel of a module that is no QTM gave %v", err)
	}
}
