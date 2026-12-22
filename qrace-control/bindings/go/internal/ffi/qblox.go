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
	"maps"
	"runtime"
	"slices"
	"unsafe"

	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/input"
)

// Sequence is a sequence the library has checked. Its cleanup frees the library's handle.
type Sequence struct{ pointer *C.RfqSequence }

// Waveform is a waveform or a weight of a sequence.
type Waveform struct {
	Data  []float64
	Index *uint32
}

// AcquisitionSpec is room for what a program acquires.
type AcquisitionSpec struct {
	NumBins uint32
	Index   *uint32
}

// NewSequence has the library check and hold a sequence.
func NewSequence(
	program string, waveforms, weights map[string]Waveform, acquisitions map[string]AcquisitionSpec,
) (*Sequence, error) {
	var memory arena
	defer memory.free()
	cProgram, err := memory.text("program", program)
	if err != nil {
		return nil, err
	}
	cWaveforms, err := newWaveforms(&memory, waveforms)
	if err != nil {
		return nil, err
	}
	cWeights, err := newWaveforms(&memory, weights)
	if err != nil {
		return nil, err
	}
	cAcquisitions := newArray[C.RfqAcquisitionSpec](&memory, len(acquisitions))
	for position, name := range slices.Sorted(maps.Keys(acquisitions)) {
		cName, err := memory.text("name", name)
		if err != nil {
			return nil, err
		}
		spec := acquisitions[name]
		cAcquisitions[position] = C.RfqAcquisitionSpec{
			name: cName, num_bins: C.uint32_t(spec.NumBins), index: newIndex(&memory, spec.Index),
		}
	}
	sequence := &Sequence{}
	err = call(func() C.RfqStatus {
		return C.rfq_sequence_new(
			cProgram,
			unsafe.SliceData(cWaveforms), C.size_t(len(cWaveforms)),
			unsafe.SliceData(cWeights), C.size_t(len(cWeights)),
			unsafe.SliceData(cAcquisitions), C.size_t(len(cAcquisitions)),
			&sequence.pointer,
		)
	})
	if err != nil {
		return nil, err
	}
	runtime.AddCleanup(sequence, func(pointer *C.RfqSequence) { C.rfq_sequence_free(pointer) }, sequence.pointer)
	return sequence, nil
}

func newWaveforms(memory *arena, waveforms map[string]Waveform) ([]C.RfqWaveform, error) {
	written := newArray[C.RfqWaveform](memory, len(waveforms))
	for position, name := range slices.Sorted(maps.Keys(waveforms)) {
		cName, err := memory.text("name", name)
		if err != nil {
			return nil, err
		}
		waveform := waveforms[name]
		written[position] = C.RfqWaveform{
			name:   cName,
			data:   newCopy[C.double](memory, waveform.Data),
			length: C.size_t(len(waveform.Data)),
			index:  newIndex(memory, waveform.Index),
		}
	}
	return written, nil
}

func newIndex(memory *arena, index *uint32) *C.uint32_t {
	if index == nil {
		return nil
	}
	return newCopy[C.uint32_t](memory, []uint32{*index})
}

// UploadSequence replaces the sequence of a sequencer. A nil sequence holds none.
func (c *QbloxCluster) UploadSequence(slot, sequencer uint32, sequence *Sequence) error {
	if sequence == nil {
		return input.Invalid("the zero qblox.Sequence holds none: make one with NewSequence")
	}
	defer runtime.KeepAlive(sequence)
	return call(func() C.RfqStatus {
		return C.rfq_qblox_upload_sequence(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), sequence.pointer)
	})
}

// Identity is a cluster's answer to *IDN?. Serial and FirmwareVersion are empty if it did not
// report them.
type Identity struct {
	Manufacturer, Model, Serial, FirmwareVersion string
	ScpiMajor, ScpiMinor                         uint32
}

func (c *QbloxCluster) GetIdentity() (Identity, error) {
	var identity C.RfqIdentity
	if err := call(func() C.RfqStatus { return C.rfq_qblox_get_identity(c.handle, &identity) }); err != nil {
		return Identity{}, err
	}
	return Identity{
		Manufacturer:    C.GoString(identity.manufacturer),
		Model:           C.GoString(identity.model),
		Serial:          getString(identity.serial),
		FirmwareVersion: getString(identity.firmware_version),
		ScpiMajor:       uint32(identity.scpi_major),
		ScpiMinor:       uint32(identity.scpi_minor),
	}, nil
}

// getString is the library's string, or empty for none.
func getString(text *C.char) string {
	if text == nil {
		return ""
	}
	return C.GoString(text)
}

// Module is a module in one of a cluster's slots.
type Module struct {
	Slot  uint32
	Model string
	IsRF  bool
}

func (c *QbloxCluster) GetModules() ([]Module, error) {
	var count C.size_t
	if err := call(func() C.RfqStatus { return C.rfq_qblox_get_module_count(c.handle, &count) }); err != nil {
		return nil, err
	}
	modules := make([]Module, count)
	for index := range modules {
		var module C.RfqModule
		err := call(func() C.RfqStatus { return C.rfq_qblox_get_module(c.handle, C.size_t(index), &module) })
		if err != nil {
			return nil, err
		}
		modules[index] = Module{Slot: uint32(module.slot), Model: C.GoString(module.model), IsRF: bool(module.is_rf)}
	}
	return modules, nil
}

// statuses and states are the names of the library's enums, as a cluster writes them.
var (
	statuses = map[C.RfqSequencerStatuses]string{
		C.RFQ_SEQUENCER_STATUS_OKAY:    "OKAY",
		C.RFQ_SEQUENCER_STATUS_WARNING: "WARNING",
		C.RFQ_SEQUENCER_STATUS_ERROR:   "ERROR",
	}
	states = map[C.RfqSequencerStates]string{
		C.RFQ_SEQUENCER_STATE_IDLE:       "IDLE",
		C.RFQ_SEQUENCER_STATE_ARMED:      "ARMED",
		C.RFQ_SEQUENCER_STATE_RUNNING:    "RUNNING",
		C.RFQ_SEQUENCER_STATE_Q1_STOPPED: "Q1_STOPPED",
		C.RFQ_SEQUENCER_STATE_STOPPED:    "STOPPED",
	}
)

// SequencerStatus is a sequencer's status, copied out of the library.
type SequencerStatus struct {
	Status, State                  string
	ExitCode                       int32
	InfoFlags, WarnFlags, ErrFlags []string
	Log                            string
}

func (c *QbloxCluster) GetSequencerStatus(slot, sequencer uint32) (SequencerStatus, error) {
	return getStatus(func(report **C.RfqSequencerReport) C.RfqStatus {
		return C.rfq_qblox_get_sequencer_status(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), report)
	})
}

func (c *QbloxCluster) WaitForSequencer(slot, sequencer, timeoutMs uint32) (SequencerStatus, error) {
	return getStatus(func(report **C.RfqSequencerReport) C.RfqStatus {
		return C.rfq_qblox_wait_for_sequencer(
			c.handle, C.uint32_t(slot), C.uint32_t(sequencer), C.uint32_t(timeoutMs), report)
	})
}

// getStatus runs a call that writes a sequencer's report, reads it and frees it.
func getStatus(action func(report **C.RfqSequencerReport) C.RfqStatus) (SequencerStatus, error) {
	var report *C.RfqSequencerReport
	if err := call(func() C.RfqStatus { return action(&report) }); err != nil {
		return SequencerStatus{}, err
	}
	defer C.rfq_sequencer_report_free(report)
	var status C.RfqSequencerStatus
	if err := call(func() C.RfqStatus { return C.rfq_sequencer_report_get(report, &status) }); err != nil {
		return SequencerStatus{}, err
	}
	return SequencerStatus{
		Status:    statuses[C.RfqSequencerStatuses(status.status)],
		State:     states[C.RfqSequencerStates(status.state)],
		ExitCode:  int32(status.exit_code),
		InfoFlags: getStrings(status.info_flags, status.info_flag_count),
		WarnFlags: getStrings(status.warn_flags, status.warn_flag_count),
		ErrFlags:  getStrings(status.err_flags, status.err_flag_count),
		Log:       C.GoString(status.log),
	}, nil
}

// getStrings copies the library's strings, never nil.
func getStrings(start **C.char, length C.size_t) []string {
	texts := getSlice[*C.char](start, int(length))
	copied := make([]string, len(texts))
	for index, text := range texts {
		copied[index] = C.GoString(text)
	}
	return copied
}

// ScopePath is the raw input of one path.
type ScopePath struct {
	Data         []float64
	IsOutOfRange bool
	AvgCnt       uint32
}

// Acquisition is one named acquisition of a sequencer, copied out of the library.
type Acquisition struct {
	Name                                          string
	Index                                         uint32
	ScopePath0, ScopePath1                        ScopePath
	IntegrationPath0, IntegrationPath1, Threshold []float64
	AvgCnt                                        []uint32
}

func (c *QbloxCluster) GetAcquisitions(slot, sequencer uint32) ([]Acquisition, error) {
	var acquisitions *C.RfqAcquisitions
	err := call(func() C.RfqStatus {
		return C.rfq_qblox_get_acquisitions(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), &acquisitions)
	})
	if err != nil {
		return nil, err
	}
	defer C.rfq_acquisitions_free(acquisitions)
	var count C.size_t
	if err := call(func() C.RfqStatus { return C.rfq_acquisitions_get_count(acquisitions, &count) }); err != nil {
		return nil, err
	}
	read := make([]Acquisition, count)
	for index := range read {
		var entry C.RfqAcquisition
		err := call(func() C.RfqStatus { return C.rfq_acquisitions_get(acquisitions, C.size_t(index), &entry) })
		if err != nil {
			return nil, err
		}
		read[index] = Acquisition{
			Name:             C.GoString(entry.name),
			Index:            uint32(entry.index),
			ScopePath0:       getScopePath(entry.scope_path0),
			ScopePath1:       getScopePath(entry.scope_path1),
			IntegrationPath0: getCopy[float64](entry.integration_path0, entry.integration_path0_length),
			IntegrationPath1: getCopy[float64](entry.integration_path1, entry.integration_path1_length),
			Threshold:        getCopy[float64](entry.threshold, entry.threshold_length),
			AvgCnt:           getCopy[uint32](entry.avg_cnt, entry.avg_cnt_length),
		}
	}
	return read, nil
}

func getScopePath(path C.RfqScopePath) ScopePath {
	return ScopePath{
		Data:         getCopy[float64](path.data, path.length),
		IsOutOfRange: bool(path.is_out_of_range),
		AvgCnt:       uint32(path.avg_cnt),
	}
}

// getCopy copies the library's array, never nil.
func getCopy[T any, P any](start *P, length C.size_t) []T {
	return slices.Clone(getSlice[T](start, int(length)))
}

func (c *QbloxCluster) SetChannelMap(slot, sequencer uint32, paths [2][]uint32) error {
	return setChannelMap(paths, func(channelMap *C.RfqChannelMap) C.RfqStatus {
		return C.rfq_qblox_set_channel_map(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), channelMap)
	})
}

func (c *QbloxCluster) SetAcquisitionChannelMap(slot, sequencer uint32, paths [2][]uint32) error {
	return setChannelMap(paths, func(channelMap *C.RfqChannelMap) C.RfqStatus {
		return C.rfq_qblox_set_acquisition_channel_map(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), channelMap)
	})
}

func setChannelMap(paths [2][]uint32, action func(channelMap *C.RfqChannelMap) C.RfqStatus) error {
	var memory arena
	defer memory.free()
	channelMap := C.RfqChannelMap{
		path0:        newCopy[C.uint32_t](&memory, paths[0]),
		path0_length: C.size_t(len(paths[0])),
		path1:        newCopy[C.uint32_t](&memory, paths[1]),
		path1_length: C.size_t(len(paths[1])),
	}
	return call(func() C.RfqStatus { return action(&channelMap) })
}

func (c *QbloxCluster) GetChannelMap(slot, sequencer uint32) ([2][]uint32, error) {
	return getChannelMap(func(channels **C.RfqChannels) C.RfqStatus {
		return C.rfq_qblox_get_channel_map(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), channels)
	})
}

func (c *QbloxCluster) GetAcquisitionChannelMap(slot, sequencer uint32) ([2][]uint32, error) {
	return getChannelMap(func(channels **C.RfqChannels) C.RfqStatus {
		return C.rfq_qblox_get_acquisition_channel_map(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), channels)
	})
}

// getChannelMap runs a call that writes a channel map, reads it and frees it.
func getChannelMap(action func(channels **C.RfqChannels) C.RfqStatus) ([2][]uint32, error) {
	var channels *C.RfqChannels
	if err := call(func() C.RfqStatus { return action(&channels) }); err != nil {
		return [2][]uint32{}, err
	}
	defer C.rfq_channels_free(channels)
	var channelMap C.RfqChannelMap
	if err := call(func() C.RfqStatus { return C.rfq_channels_get(channels, &channelMap) }); err != nil {
		return [2][]uint32{}, err
	}
	return [2][]uint32{
		getCopy[uint32](channelMap.path0, channelMap.path0_length),
		getCopy[uint32](channelMap.path1, channelMap.path1_length),
	}, nil
}

// The library's RfqModuleParameter.
const (
	OutputAttenuation     uint32 = C.RFQ_OUTPUT_ATTENUATION
	InputAttenuation      uint32 = C.RFQ_INPUT_ATTENUATION
	InputGain             uint32 = C.RFQ_INPUT_GAIN
	DacOffset             uint32 = C.RFQ_DAC_OFFSET
	OutputAmplifierOffset uint32 = C.RFQ_OUTPUT_AMPLIFIER_OFFSET
	InputOffset           uint32 = C.RFQ_INPUT_OFFSET
	LoFrequency           uint32 = C.RFQ_LO_FREQUENCY
	LoEnabled             uint32 = C.RFQ_LO_ENABLED
)

func (c *QbloxCluster) SetModuleParameter(slot, parameter, index uint32, value float64) error {
	return call(func() C.RfqStatus {
		return C.rfq_qblox_set_module_parameter(
			c.handle, C.uint32_t(slot), C.uint32_t(parameter), C.uint32_t(index), C.double(value),
		)
	})
}

func (c *QbloxCluster) GetModuleParameter(slot, parameter, index uint32) (float64, error) {
	var value C.double
	err := call(func() C.RfqStatus {
		return C.rfq_qblox_get_module_parameter(
			c.handle, C.uint32_t(slot), C.uint32_t(parameter), C.uint32_t(index), &value,
		)
	})
	return float64(value), err
}

// QbloxJoinBits joins the bits of a register of results, laid out in C memory.
func QbloxJoinBits(results []Result, register string) ([]uint64, error) {
	var memory arena
	defer memory.free()
	cRegister, err := memory.text("register", register)
	if err != nil {
		return nil, err
	}
	written := newArray[C.RfqAcquisitionResult](&memory, len(results))
	for index, result := range results {
		if written[index], err = newResult(&memory, result); err != nil {
			return nil, err
		}
	}
	var numbers *C.RfqNumbers
	err = call(func() C.RfqStatus {
		return C.rfq_qblox_join_bits(unsafe.SliceData(written), C.size_t(len(written)), cRegister, &numbers)
	})
	if err != nil {
		return nil, err
	}
	defer C.rfq_numbers_free(numbers)
	var values *C.uint64_t
	var length C.size_t
	if err := call(func() C.RfqStatus { return C.rfq_numbers_get(numbers, &values, &length) }); err != nil {
		return nil, err
	}
	return getCopy[uint64](values, length), nil
}

// newResult writes a result as the library takes it.
func newResult(memory *arena, result Result) (C.RfqAcquisitionResult, error) {
	var written C.RfqAcquisitionResult
	label, err := memory.text("label", result.Label)
	if err != nil {
		return written, err
	}
	protocol, ok := findName(protocols, result.Protocol)
	if !ok {
		return written, input.Invalid("the result '%s' has no protocol '%s'", result.Label, result.Protocol)
	}
	binMode, ok := findName(binModes, result.BinMode)
	if !ok {
		return written, input.Invalid("the result '%s' has no bin mode '%s'", result.Label, result.BinMode)
	}
	// cgo names the types of the enums' fields after the C enums.
	written.label = label
	written.protocol = uint32(protocol)
	written.bin_mode = uint32(binMode)
	written.repetitions = C.uint32_t(result.Repetitions)
	written.kind = uint32(result.Kind)
	switch result.Kind {
	case ValuesIQ:
		i, q := make([]float64, len(result.IQ)), make([]float64, len(result.IQ))
		for index, point := range result.IQ {
			i[index], q[index] = real(point), imag(point)
		}
		written.values = newCopy[C.double](memory, i)
		written.imaginary = newCopy[C.double](memory, q)
		written.length = C.size_t(len(result.IQ))
	case ValuesDistribution:
		if len(result.Counts) != len(result.Occurrences) {
			return written, input.Invalid("the result '%s' has %d counts and %d occurrences; one of each",
				result.Label, len(result.Counts), len(result.Occurrences))
		}
		written.counts = newCopy[C.uint32_t](memory, result.Counts)
		written.occurrences = newCopy[C.uint32_t](memory, result.Occurrences)
		written.distribution_length = C.size_t(len(result.Counts))
	default:
		written.values = newCopy[C.double](memory, result.Values)
		written.length = C.size_t(len(result.Values))
	}
	if result.Kind == ValuesTimeTraces {
		ends := make([]C.size_t, len(result.TraceEnds))
		for index, end := range result.TraceEnds {
			ends[index] = C.size_t(end)
		}
		written.trace_ends = newCopy[C.size_t](memory, ends)
		written.trace_count = C.size_t(len(ends))
	}
	return written, nil
}

// findName is the value of an enum that has a name.
func findName[V comparable](names map[V]string, name string) (V, bool) {
	for value, known := range names {
		if known == name {
			return value, true
		}
	}
	var none V
	return none, false
}
