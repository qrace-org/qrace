// This code is part of rfqontrol-tuner.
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

package tuner

/*
#include "rfqontrol_tuner.h"
*/
import "C"

import (
	"encoding/json"
	"fmt"
	"unsafe"
)

// What the library gives of a run, copied out of it while it holds it.

func toRun(node string, run *C.RfqTunerRun) (*Run, error) {
	var count C.size_t
	if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_run_get_count(run, &count) }); err != nil {
		return nil, err
	}
	result := &Run{Node: node, Fits: map[string]Fits{}, Failures: map[string]*Error{}}
	for i := C.size_t(0); i < count; i++ {
		var outcome C.RfqTunerOutcome
		if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_run_get(run, i, &outcome) }); err != nil {
			return nil, err
		}
		element := C.GoString(outcome.element)
		if outcome.status != C.RFQ_TUNER_OK {
			result.Failures[element] = toError(outcome.status, C.GoString(outcome.message))
			continue
		}
		fits, err := toFits(outcome.fits)
		if err != nil {
			return nil, err
		}
		result.Fits[element] = fits
	}
	var dataset *C.RfqTunerDataset
	if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_run_get_dataset(run, &dataset) }); err != nil {
		return nil, err
	}
	var err error
	result.Dataset, err = toDataset(dataset)
	return result, err
}

func toFits(fits *C.RfqTunerFits) (Fits, error) {
	var count C.size_t
	if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_fits_get_count(fits, &count) }); err != nil {
		return nil, err
	}
	result := make(Fits, int(count))
	for i := C.size_t(0); i < count; i++ {
		var fit C.RfqTunerFit
		if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_fits_get(fits, i, &fit) }); err != nil {
			return nil, err
		}
		found := Fit{Value: float64(fit.value)}
		if fit.has_error {
			standard := float64(fit.error)
			found.Error = &standard
		}
		result[C.GoString(fit.name)] = found
	}
	return result, nil
}

func toDataset(dataset *C.RfqTunerDataset) (*Dataset, error) {
	var attributes *C.char
	var axisCount, variableCount C.size_t
	err := call(func() C.RfqTunerStatus { return C.rfq_tuner_dataset_get_attributes(dataset, &attributes) })
	if err == nil {
		err = call(func() C.RfqTunerStatus { return C.rfq_tuner_dataset_get_axis_count(dataset, &axisCount) })
	}
	if err == nil {
		err = call(func() C.RfqTunerStatus { return C.rfq_tuner_dataset_get_variable_count(dataset, &variableCount) })
	}
	if err != nil {
		return nil, err
	}
	result := &Dataset{Axes: make(map[string]Axis, int(axisCount)), Variables: make(map[string]Variable, int(variableCount))}
	if result.Attributes, err = toAttributes(attributes); err != nil {
		return nil, err
	}
	for i := C.size_t(0); i < axisCount; i++ {
		var axis C.RfqTunerAxis
		if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_dataset_get_axis(dataset, i, &axis) }); err != nil {
			return nil, err
		}
		entry := Axis{Values: toFloats(axis.values, axis.length)}
		if entry.Attributes, err = toAttributes(axis.attributes); err != nil {
			return nil, err
		}
		result.Axes[C.GoString(axis.name)] = entry
	}
	for i := C.size_t(0); i < variableCount; i++ {
		var variable C.RfqTunerVariable
		if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_dataset_get_variable(dataset, i, &variable) }); err != nil {
			return nil, err
		}
		entry := Variable{Axes: toStrings(variable.axes, variable.axis_count)}
		entry.Shape = make([]int, len(entry.Axes))
		for j, axis := range entry.Axes {
			entry.Shape[j] = len(result.Axes[axis].Values)
		}
		real := toFloats(variable.real, variable.length)
		if variable.imaginary == nil {
			entry.Real = real
		} else {
			imaginary := toFloats(variable.imaginary, variable.length)
			entry.Complex = make([]complex128, len(real))
			for j := range real {
				entry.Complex[j] = complex(real[j], imaginary[j])
			}
		}
		if entry.Attributes, err = toAttributes(variable.attributes); err != nil {
			return nil, err
		}
		result.Variables[C.GoString(variable.name)] = entry
	}
	return result, nil
}

// toFloats copies numbers the library holds.
func toFloats(values *C.double, length C.size_t) []float64 {
	if length == 0 {
		return []float64{}
	}
	copied := make([]float64, int(length))
	for i, value := range unsafe.Slice(values, int(length)) {
		copied[i] = float64(value)
	}
	return copied
}

// toStrings copies strings the library holds.
func toStrings(texts **C.char, count C.size_t) []string {
	if count == 0 {
		return []string{}
	}
	copied := make([]string, int(count))
	for i, text := range unsafe.Slice(texts, int(count)) {
		copied[i] = C.GoString(text)
	}
	return copied
}

// toAttributes reads attributes, which the library writes as a JSON object.
func toAttributes(text *C.char) (map[string]any, error) {
	attributes := map[string]any{}
	if err := json.Unmarshal([]byte(C.GoString(text)), &attributes); err != nil {
		return nil, &Error{Kind: Internal, Message: fmt.Sprintf("internal error: attributes are not valid: %v", err)}
	}
	return attributes, nil
}
