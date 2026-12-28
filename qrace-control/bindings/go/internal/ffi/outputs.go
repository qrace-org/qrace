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

package ffi

/*
#include <stdlib.h>
#include "rfqontrol.h"
*/
import "C"

import (
	"runtime"
	"slices"
	"unsafe"
)

// Output is what one output of a program is, read as arrays. One of Bools, Integers and
// Floats is set, by the type.
type Output struct {
	Name     string
	Type     uint32
	Width    uint32
	Shape    []int
	Bools    []bool
	Integers []int64
	Floats   []float64
}

// ComputeOutputs works out the outputs of a program from results laid out in C memory.
// Options that are nil are none.
func ComputeOutputs(program string, options *ConversionOptions, results []Result, repetitions uint32) ([]Output, error) {
	var memory arena
	defer memory.free()
	cProgram, err := memory.text("program", program)
	if err != nil {
		return nil, err
	}
	written, err := newResults(&memory, results)
	if err != nil {
		return nil, err
	}
	defer runtime.KeepAlive(options)
	var cOutputs *C.RfqOutputs
	err = call(func() C.RfqStatus {
		return C.rfq_compute_outputs(cProgram, options.get(), unsafe.SliceData(written),
			C.size_t(len(written)), C.uint32_t(repetitions), &cOutputs)
	})
	if err != nil {
		return nil, err
	}
	defer C.rfq_outputs_free(cOutputs)
	return getOutputs(cOutputs)
}

// getOutputs copies the library's outputs into Go.
func getOutputs(cOutputs *C.RfqOutputs) ([]Output, error) {
	var count C.size_t
	if err := call(func() C.RfqStatus { return C.rfq_outputs_get_count(cOutputs, &count) }); err != nil {
		return nil, err
	}
	outputs := make([]Output, count)
	for index := range outputs {
		var output C.RfqOutput
		if err := call(func() C.RfqStatus { return C.rfq_outputs_get(cOutputs, C.size_t(index), &output) }); err != nil {
			return nil, err
		}
		outputs[index] = getOutput(&output)
	}
	return outputs, nil
}

func getOutput(output *C.RfqOutput) Output {
	copied := Output{
		Name:  C.GoString(output.name),
		Type:  uint32(output.output_type),
		Width: uint32(output.width),
		Shape: make([]int, output.dimension_count),
	}
	for index, size := range getSlice[C.size_t](output.shape, len(copied.Shape)) {
		copied.Shape[index] = int(size)
	}
	length := int(output.length)
	switch output.output_type {
	case C.RFQ_OUTPUT_BOOL, C.RFQ_OUTPUT_BIT:
		copied.Bools = slices.Clone(getSlice[bool](output.bools, length))
	case C.RFQ_OUTPUT_INT, C.RFQ_OUTPUT_UINT:
		copied.Integers = slices.Clone(getSlice[int64](output.integers, length))
	default:
		copied.Floats = slices.Clone(getSlice[float64](output.floats, length))
	}
	return copied
}
