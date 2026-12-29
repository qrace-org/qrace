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
	"errors"
	"reflect"
	"testing"

	control "github.com/qrace-org/qrace/qrace-control/bindings/go"
	"github.com/qrace-org/qrace/qrace-control/bindings/go/qasm"
	"github.com/qrace-org/qrace/qrace-control/bindings/go/qblox"
)

func TestOutputsAreWorkedOutFromTheBitsOfEachRepetition(t *testing.T) {
	program := "qubit q; bit c; c = measure q; output int[8] sign; sign = 1 - 2 * int(c); " +
		"input float scale; output float scaled; scaled = scale * float(int(c)); " +
		"output array[uint, 2] pair; pair[0] = int(c); pair[1] = 2; output bit copy; copy = c;"
	results := map[string]qblox.AcquisitionResult{"c": {
		Protocol: qblox.ThresholdedIQIntegration, BinMode: qblox.BinModeAppend,
		Repetitions: 2, Thresholded: []float64{1, 0},
	}}
	options := qasm.Options{Inputs: map[string]qasm.Input{"scale": qasm.Float(0.5)}}

	outputs, err := qblox.ComputeOutputs(program, results, 2, options)
	if err != nil {
		t.Fatalf("ComputeOutputs: %v", err)
	}
	wanted := map[string]qblox.Output{
		"sign":   {Type: qblox.IntOutput, Width: 8, Shape: []int{}, Ints: []int64{-1, 1}},
		"scaled": {Type: qblox.FloatOutput, Shape: []int{}, Floats: []float64{0.5, 0}},
		"pair":   {Type: qblox.UintOutput, Shape: []int{2}, Ints: []int64{1, 2, 0, 2}},
		"copy":   {Type: qblox.BitOutput, Shape: []int{}, Bools: []bool{true, false}},
	}
	if !reflect.DeepEqual(outputs, wanted) {
		t.Errorf("outputs %+v", outputs)
	}

	_, err = qblox.ComputeOutputs(program, nil, 2, options)
	var refused *control.Error
	if !errors.As(err, &refused) || refused.Kind != control.InvalidInput {
		t.Errorf("without results: %v", err)
	}
}
