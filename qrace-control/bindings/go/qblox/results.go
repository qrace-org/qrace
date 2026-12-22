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
	"maps"
	"math"
	"slices"

	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/ffi"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/input"
)

// AcquisitionProtocol is how an acquisition is made, as qblox-scheduler names it.
type AcquisitionProtocol string

const (
	// SSBIntegrationComplex integrates over a square window.
	SSBIntegrationComplex                 AcquisitionProtocol = "SSBIntegrationComplex"
	NumericalSeparatedWeightedIntegration AcquisitionProtocol = "NumericalSeparatedWeightedIntegration"
	ThresholdedIQIntegration              AcquisitionProtocol = "ThresholdedIQIntegration"
	Trace                                 AcquisitionProtocol = "Trace"
	// TriggerCount counts the triggers on a real input.
	TriggerCount AcquisitionProtocol = "TriggerCount"
	// ThresholdedTriggerCount counts the triggers on a real input and compares the count with a
	// threshold.
	ThresholdedTriggerCount AcquisitionProtocol = "ThresholdedTriggerCount"
	// Timetag is the time of one trigger of a window, which a QTM records.
	Timetag AcquisitionProtocol = "Timetag"
	// TimetagTrace is the times of all the triggers of a window, which a QTM records.
	TimetagTrace AcquisitionProtocol = "TimetagTrace"
)

// BinMode is what repeating a schedule does to an acquisition.
type BinMode string

const (
	// BinModeAverage averages all repetitions into one bin.
	BinModeAverage BinMode = "average"
	// BinModeAppend gives each repetition a bin of its own.
	BinModeAppend BinMode = "append"
	// BinModeDistribution is of a count of triggers: one bin for each count, holding how many
	// times it was reached.
	BinModeDistribution BinMode = "distribution"
)

// AcquisitionResult is what the acquisitions of one label measured. A value nothing was
// acquired for is NaN.
type AcquisitionResult struct {
	Protocol AcquisitionProtocol
	BinMode  BinMode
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

// newResult is a result as the library gave it.
func newResult(read ffi.Result) AcquisitionResult {
	result := AcquisitionResult{
		Protocol:    AcquisitionProtocol(read.Protocol),
		BinMode:     BinMode(read.BinMode),
		Repetitions: read.Repetitions,
	}
	switch read.Kind {
	case ffi.ValuesIQ:
		result.IQ = read.IQ
	case ffi.ValuesThresholded:
		result.Thresholded = read.Values
	case ffi.ValuesCounts:
		result.Counts = read.Values
	case ffi.ValuesTimes:
		result.Times = read.Values
	case ffi.ValuesDistribution:
		result.Distribution = &CountDistribution{Counts: read.Counts, Occurrences: read.Occurrences}
	case ffi.ValuesTimeTraces:
		result.TimeTraces = make([][]float64, len(read.TraceEnds))
		start := 0
		for index, end := range read.TraceEnds {
			result.TimeTraces[index] = read.Values[start:end:end]
			start = end
		}
	}
	return result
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
		Protocol    AcquisitionProtocol `json:"protocol"`
		BinMode     BinMode             `json:"bin_mode"`
		Repetitions uint32              `json:"repetitions"`
		Values      json.RawMessage     `json:"values"`
	}
	if err := input.DecodeInto(data, &fields); err != nil {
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
		Protocol    AcquisitionProtocol `json:"protocol"`
		BinMode     BinMode             `json:"bin_mode"`
		Repetitions uint32              `json:"repetitions"`
		Values      any                 `json:"values"`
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
	given := make([]ffi.Result, 0, len(results))
	for _, label := range slices.Sorted(maps.Keys(results)) {
		given = append(given, writeResult(label, results[label]))
	}
	return ffi.QbloxJoinBits(given, register)
}

// writeResult is a result as the library takes it: the values are those of the field its
// protocol and bin mode have, which newResult set.
func writeResult(label string, result AcquisitionResult) ffi.Result {
	written := ffi.Result{
		Label:       label,
		Protocol:    string(result.Protocol),
		BinMode:     string(result.BinMode),
		Repetitions: result.Repetitions,
	}
	switch {
	case result.BinMode == BinModeDistribution:
		written.Kind = ffi.ValuesDistribution
		if result.Distribution != nil {
			written.Counts, written.Occurrences = result.Distribution.Counts, result.Distribution.Occurrences
		}
	case result.Protocol == ThresholdedIQIntegration || result.Protocol == ThresholdedTriggerCount:
		written.Kind, written.Values = ffi.ValuesThresholded, result.Thresholded
	case result.Protocol == TriggerCount:
		written.Kind, written.Values = ffi.ValuesCounts, result.Counts
	case result.Protocol == Timetag:
		written.Kind, written.Values = ffi.ValuesTimes, result.Times
	case result.Protocol == TimetagTrace:
		written.Kind = ffi.ValuesTimeTraces
		for _, trace := range result.TimeTraces {
			written.Values = append(written.Values, trace...)
			written.TraceEnds = append(written.TraceEnds, len(written.Values))
		}
	default:
		written.Kind, written.IQ = ffi.ValuesIQ, result.IQ
	}
	return written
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
