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
	"math"
)

// Fit is a value a node found, with its standard error if the fit gives one.
type Fit struct {
	Value float64
	Error *float64
}

// UnmarshalJSON reads a fit as the C ABI gives it, a number that is not finite as a string.
func (f *Fit) UnmarshalJSON(text []byte) error {
	var fit struct {
		Value number  `json:"value"`
		Error *number `json:"error"`
	}
	if err := json.Unmarshal(text, &fit); err != nil {
		return err
	}
	f.Value = float64(fit.Value)
	f.Error = nil
	if fit.Error != nil {
		value := float64(*fit.Error)
		f.Error = &value
	}
	return nil
}

// number is a number of the C ABI's JSON, which has no number that is not finite: those are the
// strings "NaN", "Infinity" and "-Infinity".
type number float64

func (n *number) UnmarshalJSON(text []byte) error {
	var name string
	if json.Unmarshal(text, &name) == nil {
		switch name {
		case "NaN":
			*n = number(math.NaN())
		case "Infinity":
			*n = number(math.Inf(1))
		case "-Infinity":
			*n = number(math.Inf(-1))
		default:
			return fmt.Errorf("%q is not a number", name)
		}
		return nil
	}
	var value float64
	if err := json.Unmarshal(text, &value); err != nil {
		return err
	}
	*n = number(value)
	return nil
}

func toFloats(numbers []number) []float64 {
	if numbers == nil {
		return nil
	}
	values := make([]float64, len(numbers))
	for i, value := range numbers {
		values[i] = float64(value)
	}
	return values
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
		Values     []number       `json:"values"`
		Attributes map[string]any `json:"attributes"`
	} `json:"axes"`
	Variables map[string]struct {
		Axes       []string       `json:"axes"`
		Real       []number       `json:"real"`
		Imag       []number       `json:"imag"`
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
		dataset.Axes[name] = Axis{Values: toFloats(axis.Values), Attributes: axis.Attributes}
	}
	for name, variable := range data.Variables {
		shape := make([]int, len(variable.Axes))
		for i, axis := range variable.Axes {
			shape[i] = len(data.Axes[axis].Values)
		}
		entry := Variable{Axes: variable.Axes, Shape: shape, Attributes: variable.Attributes}
		if variable.Imag == nil {
			entry.Real = toFloats(variable.Real)
		} else {
			if len(variable.Imag) != len(variable.Real) {
				return nil, &Error{Kind: Internal, Message: fmt.Sprintf("internal error: %s has %d real and %d imaginary parts", name, len(variable.Real), len(variable.Imag))}
			}
			entry.Complex = make([]complex128, len(variable.Real))
			for i := range variable.Real {
				entry.Complex[i] = complex(float64(variable.Real[i]), float64(variable.Imag[i]))
			}
		}
		dataset.Variables[name] = entry
	}
	return dataset, nil
}
