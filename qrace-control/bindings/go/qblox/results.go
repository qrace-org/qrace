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

package qblox

import (
	"encoding/json"
	"math"
)

// The acquisition protocols, as AcquisitionMapping.Protocol and AcquisitionResult.Protocol
// name them.
const (
	SSBIntegrationComplex                 = "SSBIntegrationComplex"
	NumericalSeparatedWeightedIntegration = "NumericalSeparatedWeightedIntegration"
	ThresholdedIQIntegration              = "ThresholdedIQIntegration"
	Trace                                 = "Trace"
)

// AcquisitionResult is what the acquisitions of one label measured. A value nothing was
// acquired for is NaN.
type AcquisitionResult struct {
	Protocol string
	// BinMode is "average" or "append".
	BinMode string
	// Repetitions is how many repetitions the values hold: 1 if they were averaged into one.
	Repetitions uint32
	// IQ holds points in the IQ plane, repetition by repetition; within one, the label's
	// acquisitions in the order they come in the schedule. For a trace it holds one point per
	// nanosecond. It is nil for a thresholded acquisition.
	IQ []complex128
	// Thresholded holds 0 or 1 per acquisition, in the order of IQ; averaged over
	// repetitions, the fraction that were 1. It is nil unless the protocol is
	// ThresholdedIQIntegration.
	Thresholded []float64
}

// UnmarshalJSON reads the layout the library writes: values are [I, Q] pairs, or numbers for
// a thresholded acquisition, with null for NaN.
func (r *AcquisitionResult) UnmarshalJSON(data []byte) error {
	var fields struct {
		Protocol    string          `json:"protocol"`
		BinMode     string          `json:"bin_mode"`
		Repetitions uint32          `json:"repetitions"`
		Values      json.RawMessage `json:"values"`
	}
	if err := json.Unmarshal(data, &fields); err != nil {
		return err
	}
	*r = AcquisitionResult{Protocol: fields.Protocol, BinMode: fields.BinMode, Repetitions: fields.Repetitions}
	if fields.Protocol == ThresholdedIQIntegration {
		var values Samples
		if err := json.Unmarshal(fields.Values, &values); err != nil {
			return err
		}
		r.Thresholded = values
		return nil
	}
	var points [][2]*float64
	if err := json.Unmarshal(fields.Values, &points); err != nil {
		return err
	}
	r.IQ = make([]complex128, len(points))
	for i, point := range points {
		r.IQ[i] = complex(getNumber(point[0]), getNumber(point[1]))
	}
	return nil
}

func getNumber(value *float64) float64 {
	if value == nil {
		return math.NaN()
	}
	return *value
}
