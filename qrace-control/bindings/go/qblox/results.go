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

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/ffi"
)

// The acquisition protocols, as AcquisitionMapping.Protocol and AcquisitionResult.Protocol
// name them.
const (
	SSBIntegrationComplex                 = "SSBIntegrationComplex"
	NumericalSeparatedWeightedIntegration = "NumericalSeparatedWeightedIntegration"
	ThresholdedIQIntegration              = "ThresholdedIQIntegration"
	Trace                                 = "Trace"
	TriggerCount                          = "TriggerCount"
	ThresholdedTriggerCount               = "ThresholdedTriggerCount"
	Timetag                               = "Timetag"
	TimetagTrace                          = "TimetagTrace"
)

// BinModeDistribution is the BinMode of a distribution of counts of triggers.
const BinModeDistribution = "distribution"

// AcquisitionResult is what the acquisitions of one label measured. A value nothing was
// acquired for is NaN.
type AcquisitionResult struct {
	Protocol string
	// BinMode is "average", "append" or, for a distribution of counts of triggers,
	// "distribution".
	BinMode string
	// Repetitions is how many repetitions the values hold: 1 if they were averaged into one.
	Repetitions uint32
	// IQ holds points in the IQ plane, repetition by repetition; within one, the label's
	// acquisitions in the order they come in the schedule. For a trace it holds one point per
	// nanosecond. It is nil for a thresholded acquisition and a count of triggers.
	IQ []complex128
	// Thresholded holds 0 or 1 per acquisition, in the order of IQ; averaged over
	// repetitions, the fraction that were 1. Of a ThresholdedTriggerCount that is averaged
	// it is 0 or 1 for what all repetitions counted together. It is nil unless the protocol
	// is ThresholdedIQIntegration or ThresholdedTriggerCount.
	Thresholded []float64
	// Counts holds the triggers each acquisition counted, in the order of IQ; averaged over
	// repetitions, what all of them counted together. It is nil unless the protocol is
	// TriggerCount and the bin mode is not BinModeDistribution.
	Counts []float64
	// Distribution holds how many repetitions counted each number of triggers. It is nil
	// unless the bin mode is BinModeDistribution.
	Distribution *CountDistribution
	// Times holds the time of the time tag of each acquisition, in nanoseconds, in the order
	// of IQ; averaged over repetitions, their mean. It is nil unless the protocol is Timetag.
	Times []float64
	// TimeTraces holds the times of all the triggers of each window, in nanoseconds, window
	// by window in the order of IQ. A window with no trigger has none. It is nil unless the
	// protocol is TimetagTrace.
	TimeTraces [][]float64
}

// CountDistribution is how many repetitions counted each number of triggers: Occurrences[i]
// of them counted Counts[i]. A count that none had is left out, and so is a count of no
// triggers.
type CountDistribution struct {
	Counts      []uint32 `json:"counts"`
	Occurrences []uint32 `json:"occurrences"`
}

// hasNumbers tells whether the values are one number per acquisition, not a point.
func (r *AcquisitionResult) hasNumbers() bool {
	switch r.Protocol {
	case ThresholdedIQIntegration, TriggerCount, ThresholdedTriggerCount, Timetag:
		return true
	}
	return false
}

// UnmarshalJSON reads the layout the library writes: values are [I, Q] pairs, or numbers for
// a thresholded acquisition, a count of triggers and a time tag, with null for NaN; those of
// a trace of time tags are a list of numbers for each window, and those of a distribution of
// counts are an object.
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
	if fields.BinMode == BinModeDistribution {
		var distribution CountDistribution
		if err := json.Unmarshal(fields.Values, &distribution); err != nil {
			return err
		}
		r.Distribution = &distribution
		return nil
	}
	if r.hasNumbers() {
		var values Samples
		if err := json.Unmarshal(fields.Values, &values); err != nil {
			return err
		}
		switch fields.Protocol {
		case TriggerCount:
			r.Counts = values
		case Timetag:
			r.Times = values
		default:
			r.Thresholded = values
		}
		return nil
	}
	if fields.Protocol == TimetagTrace {
		var traces []Samples
		if err := json.Unmarshal(fields.Values, &traces); err != nil {
			return err
		}
		r.TimeTraces = make([][]float64, len(traces))
		for i, trace := range traces {
			r.TimeTraces[i] = trace
		}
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

// MarshalJSON writes the layout the library reads: the one UnmarshalJSON reads.
func (r AcquisitionResult) MarshalJSON() ([]byte, error) {
	var values any
	if r.BinMode == BinModeDistribution {
		distribution := CountDistribution{Counts: []uint32{}, Occurrences: []uint32{}}
		if r.Distribution != nil {
			distribution = *r.Distribution
		}
		values = distribution
	} else if r.hasNumbers() {
		source := r.Thresholded
		switch r.Protocol {
		case TriggerCount:
			source = r.Counts
		case Timetag:
			source = r.Times
		}
		values = getPointers(source)
	} else if r.Protocol == TimetagTrace {
		traces := make([][]*float64, len(r.TimeTraces))
		for i, trace := range r.TimeTraces {
			traces[i] = getPointers(trace)
		}
		values = traces
	} else {
		points := make([][2]*float64, len(r.IQ))
		for i, point := range r.IQ {
			points[i] = [2]*float64{getPointer(real(point)), getPointer(imag(point))}
		}
		values = points
	}
	return json.Marshal(struct {
		Protocol    string `json:"protocol"`
		BinMode     string `json:"bin_mode"`
		Repetitions uint32 `json:"repetitions"`
		Values      any    `json:"values"`
	}{r.Protocol, r.BinMode, r.Repetitions, values})
}

// getPointers gives the numbers as JSON has them: null for a NaN.
func getPointers(numbers []float64) []*float64 {
	pointers := make([]*float64, len(numbers))
	for i, number := range numbers {
		pointers[i] = getPointer(number)
	}
	return pointers
}

// JoinBits joins the bits of a register into one number for each repetition: bit k of the
// number is what register[k] was measured as. A bit that was not measured into is 0, and one
// that was measured into several times in a repetition has what it was last measured as.
//
// results is what GetResults returned. register is the name of a register of bits, or of one
// bit.
func JoinBits(results map[string]AcquisitionResult, register string) ([]uint64, error) {
	if err := ffi.CheckTexts("register", register); err != nil {
		return nil, err
	}
	resultsJSON, err := json.Marshal(results)
	if err != nil {
		return nil, &rfqontrol.Error{
			Kind:    rfqontrol.InvalidInput,
			Message: "invalid input: the results cannot be written as JSON: " + err.Error(),
		}
	}
	text, err := ffi.QbloxJoinBits(string(resultsJSON), register)
	if err != nil {
		return nil, err
	}
	return readJSON[[]uint64](text)
}

// A number that is not finite is null in JSON.
func getPointer(value float64) *float64 {
	if math.IsNaN(value) || math.IsInf(value, 0) {
		return nil
	}
	return &value
}

func getNumber(value *float64) float64 {
	if value == nil {
		return math.NaN()
	}
	return *value
}
