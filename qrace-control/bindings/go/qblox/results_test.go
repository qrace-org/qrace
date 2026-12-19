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
	"errors"
	"math"
	"math/cmplx"
	"reflect"
	"strings"
	"testing"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"

	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
)

func TestResultsComeBackByAcquisitionLabel(t *testing.T) {
	cluster := connect(t)
	instructions := compile(t)
	if err := cluster.Prepare(instructions); err != nil {
		t.Fatalf("Prepare: %v", err)
	}
	if err := cluster.Start(instructions); err != nil {
		t.Fatalf("Start: %v", err)
	}
	if err := cluster.WaitDone(instructions, timeout); err != nil {
		t.Fatalf("WaitDone: %v", err)
	}

	results, err := cluster.GetResults(instructions)

	if err != nil {
		t.Fatalf("GetResults: %v", err)
	}
	result, ok := results["m0"]
	if !ok || len(results) != 1 {
		t.Fatalf("results %+v", results)
	}
	if result.Protocol != qblox.SSBIntegrationComplex || result.BinMode != "average" || result.Repetitions != 1 {
		t.Errorf("result %+v", result)
	}
	// The emulator measures nothing: one point, without a value.
	if len(result.IQ) != 1 || !cmplx.IsNaN(result.IQ[0]) || result.Thresholded != nil {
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
		var rfqError *rfqontrol.Error
		if !errors.As(err, &rfqError) || rfqError.Kind != rfqontrol.InvalidInput || rfqError.Message != message {
			t.Errorf("%q: %v", register, err)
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

func TestResultsThatAreNotResultsAreRefused(t *testing.T) {
	var result qblox.AcquisitionResult

	err := json.Unmarshal([]byte(`{"protocol": "Trace", "values": [1, 2]}`), &result)

	if err == nil || !strings.Contains(err.Error(), "cannot unmarshal") {
		t.Errorf("error %v", err)
	}
}
