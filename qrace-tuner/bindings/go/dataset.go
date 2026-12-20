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

import (
	"encoding/json"
	"fmt"
)

// Fit is a value a node found, with its standard error if the fit gives one.
type Fit struct {
	Value float64  `json:"value"`
	Error *float64 `json:"error"`
}

// Fits are an element's fits, by name.
type Fits map[string]Fit

// Axis is what a sweep steps through.
type Axis struct {
	Values     []float64
	Attributes map[string]any
}

// Variable is what was measured over the axes it names. Its values are in C order, the last axis
// varying fastest: Shape gives each axis's length. Real holds them, or Complex for an
// acquisition of I and Q; the other is nil.
type Variable struct {
	Axes       []string
	Shape      []int
	Real       []float64
	Complex    []complex128
	Attributes map[string]any
}

// IsComplex reports whether the variable is an acquisition of I and Q.
func (v *Variable) IsComplex() bool {
	return v.Complex != nil
}

// Dataset is what a node measured: its axes and variables by name, and what it was run with.
type Dataset struct {
	Axes       map[string]Axis
	Variables  map[string]Variable
	Attributes map[string]any
}

type datasetJSON struct {
	Attributes map[string]any `json:"attributes"`
	Axes       map[string]struct {
		Values     []float64      `json:"values"`
		Attributes map[string]any `json:"attributes"`
	} `json:"axes"`
	Variables map[string]struct {
		Axes       []string       `json:"axes"`
		Real       []float64      `json:"real"`
		Imag       []float64      `json:"imag"`
		Attributes map[string]any `json:"attributes"`
	} `json:"variables"`
}

func toDataset(text string) (*Dataset, error) {
	var data datasetJSON
	if err := json.Unmarshal([]byte(text), &data); err != nil {
		return nil, &Error{Kind: Internal, Message: fmt.Sprintf("internal error: a dataset is not valid: %v", err)}
	}
	dataset := &Dataset{
		Axes:       make(map[string]Axis, len(data.Axes)),
		Variables:  make(map[string]Variable, len(data.Variables)),
		Attributes: data.Attributes,
	}
	for name, axis := range data.Axes {
		dataset.Axes[name] = Axis{Values: axis.Values, Attributes: axis.Attributes}
	}
	for name, variable := range data.Variables {
		shape := make([]int, len(variable.Axes))
		for i, axis := range variable.Axes {
			shape[i] = len(data.Axes[axis].Values)
		}
		entry := Variable{Axes: variable.Axes, Shape: shape, Attributes: variable.Attributes}
		if variable.Imag == nil {
			entry.Real = variable.Real
		} else {
			entry.Complex = make([]complex128, len(variable.Real))
			for i := range variable.Real {
				entry.Complex[i] = complex(variable.Real[i], variable.Imag[i])
			}
		}
		dataset.Variables[name] = entry
	}
	return dataset, nil
}
