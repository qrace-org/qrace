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
	"errors"
	"math"
	"reflect"
	"strings"
	"testing"

	"github.com/qrace-org/qrace-go/control"

	"github.com/qrace-org/qrace-go/control/qblox"
)

func TestResultsComeBackByAcquisitionLabel(t *testing.T) {
	cluster := connect(t)
	instructions := compile(t)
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
	result, ok := results["m0"]
	if !ok || len(results) != 1 {
		t.Fatalf("results %+v", results)
	}
	if result.Protocol != qblox.SSBIntegrationComplex || result.BinMode != "average" || result.Repetitions != 1 {
		t.Errorf("result %+v", result)
	}
	// Nothing is connected to the input: one point, of silence.
	if len(result.IQ) != 1 || result.IQ[0] != 0 || result.Thresholded != nil {
		t.Errorf("values %v, thresholded %v", result.IQ, result.Thresholded)
	}
}

func TestTheBitsOfARegisterAreOneNumberForEachRepetition(t *testing.T) {
	getBit := func(values ...float64) qblox.AcquisitionResult {
		return qblox.AcquisitionResult{
			Protocol: qblox.ThresholdedIQIntegration, BinMode: "append", Repetitions: 3, Thresholded: values,
		}
	}
	results := map[string]qblox.AcquisitionResult{
		"c[0]":  getBit(1, 0, 1),
		"c[2]":  getBit(0, 1, 1),
		"c[63]": getBit(0, 0, 1),
		// Measured into twice in each repetition: the last is what the bit ends as.
		"twice": getBit(0, 1, 1, 0, 1, 1),
		"d":     getBit(1, math.NaN(), 1),
		"iq": {
			Protocol: qblox.SSBIntegrationComplex, BinMode: "average", Repetitions: 1,
			IQ: []complex128{complex(0.5, math.NaN())},
		},
	}

	numbers, err := qblox.JoinBits(results, "c")
	if err != nil || !reflect.DeepEqual(numbers, []uint64{1, 4, 1<<63 + 5}) {
		t.Errorf("c is %v, %v", numbers, err)
	}
	numbers, err = qblox.JoinBits(results, "twice")
	if err != nil || !reflect.DeepEqual(numbers, []uint64{1, 0, 1}) {
		t.Errorf("twice is %v, %v", numbers, err)
	}
	for register, message := range map[string]string{
		"d":      "invalid input: 'd' is NaN in repetition 1, not 0 or 1: was it acquired?",
		"iq":     "invalid input: 'iq' is not a bit: it is measured with the protocol SSBIntegrationComplex, not with ThresholdedIQIntegration",
		"e":      "invalid input: the results have no bit of 'e': a bit is the result 'e' or 'e[0]', 'e[1]' and so on",
		"c\x00d": "invalid input: 'register' holds a zero byte",
	} {
		_, err := qblox.JoinBits(results, register)
		var controlError *control.Error
		if !errors.As(err, &controlError) || controlError.Kind != control.InvalidInput || controlError.Message != message {
			t.Errorf("%q: %v", register, err)
		}
	}
}

func TestResultsThatDoNotFitTheirProtocolAreRefusedByJoinBits(t *testing.T) {
	bit := func(protocol qblox.AcquisitionProtocol, mode qblox.BinMode) map[string]qblox.AcquisitionResult {
		return map[string]qblox.AcquisitionResult{"c": {
			Protocol: protocol, BinMode: mode, Repetitions: 1, Thresholded: []float64{1},
		}}
	}
	for message, results := range map[string]map[string]qblox.AcquisitionResult{
		"invalid input: the result 'c' has no protocol ''":      {"c": {}},
		"invalid input: the result 'c' has no bin mode 'twice'": bit(qblox.ThresholdedIQIntegration, "twice"),
		"invalid input: 'c' has 0 values for 1 repetitions": {"c": {
			Protocol: qblox.ThresholdedIQIntegration, BinMode: qblox.BinModeAppend, Repetitions: 1,
		}},
	} {
		_, err := qblox.JoinBits(results, "c")
		if !isInvalidInput(err) || err.Error() != message {
			t.Errorf("%q: %v", message, err)
		}
	}
}

func TestAResultIsReadFromTheLibrarysJSON(t *testing.T) {
	text := `{
        "a": {"protocol": "SSBIntegrationComplex", "bin_mode": "append", "repetitions": 2, "values": [[0.5, -0.25], [null, 1]]},
        "state": {"protocol": "ThresholdedIQIntegration", "bin_mode": "average", "repetitions": 1, "values": [0.75, null]},
        "raw": {"protocol": "Trace", "bin_mode": "average", "repetitions": 1, "values": []}
    }`
	var results map[string]qblox.AcquisitionResult

	if err := json.Unmarshal([]byte(text), &results); err != nil {
		t.Fatalf("Unmarshal: %v", err)
	}

	a := results["a"]
	if a.BinMode != "append" || a.Repetitions != 2 || len(a.IQ) != 2 || a.IQ[0] != complex(0.5, -0.25) {
		t.Errorf("a: %+v", a)
	}
	if !math.IsNaN(real(a.IQ[1])) || imag(a.IQ[1]) != 1 {
		t.Errorf("a missing value is not NaN: %v", a.IQ[1])
	}
	state := results["state"]
	if state.IQ != nil || len(state.Thresholded) != 2 || state.Thresholded[0] != 0.75 || !math.IsNaN(state.Thresholded[1]) {
		t.Errorf("state: %+v", state)
	}
	if raw := results["raw"]; raw.Protocol != qblox.Trace || len(raw.IQ) != 0 {
		t.Errorf("raw: %+v", raw)
	}
}

const countSchedule = `{"name": "counts", "repetitions": 4, "clocks": {"q0.ro": 3e7}, "operations": [
    {"time": 0, "name": "TriggerCount", "duration": 1e-6, "acq_label": "all", "port": "q0:opt", "clock": "q0.ro"},
    {"time": 2e-6, "name": "ThresholdedTriggerCount", "duration": 1e-6, "acq_label": "few", "threshold": 3,
     "feedback_trigger_condition": "less_than", "average_segment_repetitions": false, "port": "q0:opt", "clock": "q0.ro"},
    {"time": 0, "name": "TriggerCountDistribution", "duration": 1e-6, "acq_label": "spread", "port": "q1:opt",
     "clock": "digital"}
]}`

const countConfig = `{
    "hardware_description": {"cluster0": {"instrument_type": "Cluster", "ref": "internal", "modules": {
        "4": {"instrument_type": "QRM"}}}},
    "hardware_options": {"sequencer_options": {"q0:opt-q0.ro": {"ttl_acq_threshold": 0.4}}},
    "connectivity": {"graph": [
        ["cluster0.module4.real_input_1", "q0:opt"], ["cluster0.module4.real_input_0", "q1:opt"]]}
}`

func TestCountsOfTriggersAreCompiledRunAndComeBack(t *testing.T) {
	cluster := connect(t)
	compiled, err := compileTexts(countSchedule, countConfig)
	if err != nil {
		t.Fatalf("Compile: %v", err)
	}
	instructions := compiled.Clusters[clusterName]
	counting := viewOf(t, instructions).Modules[qrmSlot].Sequencers[0]
	settings := counting.Settings
	if settings.TtlAcqInputSelect == nil || *settings.TtlAcqInputSelect != 1 ||
		settings.TtlAcqThreshold == nil || *settings.TtlAcqThreshold != 0.4 ||
		settings.TtlAcqAutoBinIncrEn == nil || *settings.TtlAcqAutoBinIncrEn {
		t.Errorf("settings %+v", settings)
	}
	if !strings.Contains(counting.Sequence.Program, " acquire_ttl 0,R0,1,996 ") {
		t.Errorf("program:\n%s", counting.Sequence.Program)
	}
	few := counting.AcqHardwareMapping[1]
	wanted := qblox.CountThreshold{Threshold: 3, Condition: "less_than"}
	if few.Protocol != qblox.ThresholdedTriggerCount || few.CountThreshold == nil || *few.CountThreshold != wanted {
		t.Errorf("mapping %+v", few)
	}
	if all := counting.AcqHardwareMapping[0]; all.Protocol != qblox.TriggerCount || all.CountThreshold != nil {
		t.Errorf("mapping %+v", all)
	}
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
	// The emulator counts no triggers.
	all := results["all"]
	if all.Protocol != qblox.TriggerCount || !reflect.DeepEqual(all.Counts, []float64{0}) || all.Thresholded != nil {
		t.Errorf("all: %+v", all)
	}
	// Fewer than 3 in each of 4 repetitions.
	if few := results["few"]; !reflect.DeepEqual(few.Thresholded, []float64{1, 1, 1, 1}) || few.Counts != nil {
		t.Errorf("few: %+v", few)
	}
	spread := results["spread"]
	if spread.BinMode != qblox.BinModeDistribution || spread.Distribution == nil ||
		len(spread.Distribution.Counts) != 0 || len(spread.Distribution.Occurrences) != 0 {
		t.Errorf("spread: %+v", spread)
	}
}

func TestCountsAndDistributionsSurviveARoundTripThroughJSON(t *testing.T) {
	text := `{
        "all": {"protocol": "TriggerCount", "bin_mode": "average", "repetitions": 1, "values": [12, null]},
        "few": {"protocol": "ThresholdedTriggerCount", "bin_mode": "append", "repetitions": 2, "values": [1, 0]},
        "spread": {"protocol": "TriggerCount", "bin_mode": "distribution", "repetitions": 1,
                   "values": {"counts": [1, 3], "occurrences": [6, 2]}}
    }`
	var results map[string]qblox.AcquisitionResult

	if err := json.Unmarshal([]byte(text), &results); err != nil {
		t.Fatalf("Unmarshal: %v", err)
	}
	written, err := json.Marshal(results)
	if err != nil {
		t.Fatalf("Marshal: %v", err)
	}
	var again map[string]qblox.AcquisitionResult
	if err := json.Unmarshal(written, &again); err != nil {
		t.Fatalf("Unmarshal of %s: %v", written, err)
	}

	all := results["all"]
	if len(all.Counts) != 2 || all.Counts[0] != 12 || !math.IsNaN(all.Counts[1]) || all.Thresholded != nil {
		t.Errorf("all: %+v", all)
	}
	if few := results["few"]; !reflect.DeepEqual(few.Thresholded, []float64{1, 0}) || few.Counts != nil {
		t.Errorf("few: %+v", few)
	}
	wanted := qblox.CountDistribution{Counts: []uint32{1, 3}, Occurrences: []uint32{6, 2}}
	if spread := results["spread"]; spread.Distribution == nil || !reflect.DeepEqual(*spread.Distribution, wanted) {
		t.Errorf("spread: %+v", spread)
	}
	if !reflect.DeepEqual(again["spread"], results["spread"]) || !reflect.DeepEqual(again["few"], results["few"]) {
		t.Errorf("read back as %+v", again)
	}
}

func TestResultsThatAreNotResultsAreRefused(t *testing.T) {
	var result qblox.AcquisitionResult

	err := json.Unmarshal([]byte(`{"protocol": "Trace", "values": [1, 2]}`), &result)

	if err == nil || !strings.Contains(err.Error(), "cannot unmarshal") {
		t.Errorf("error %v", err)
	}
}
