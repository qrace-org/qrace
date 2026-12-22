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

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/input"
)

// Kind is a type of document, as the type parameter of a Document.
type Kind interface{ kind() kind }

type kind int

const (
	hardwareConfig kind = iota
	deviceConfig
	schedule
	timedSchedule
	conversionOptions
	compiledInstructions
	clusterInstructions
)

// The kinds of document.
type (
	HardwareConfig       struct{}
	DeviceConfig         struct{}
	Schedule             struct{}
	TimedSchedule        struct{}
	ConversionOptions    struct{}
	CompiledInstructions struct{}
	ClusterInstructions  struct{}
)

func (HardwareConfig) kind() kind       { return hardwareConfig }
func (DeviceConfig) kind() kind         { return deviceConfig }
func (Schedule) kind() kind             { return schedule }
func (TimedSchedule) kind() kind        { return timedSchedule }
func (ConversionOptions) kind() kind    { return conversionOptions }
func (CompiledInstructions) kind() kind { return compiledInstructions }
func (ClusterInstructions) kind() kind  { return clusterInstructions }

// names are what the Go types that hold each kind are called.
var names = [...]string{
	"qblox.HardwareConfig", "schedule.DeviceConfig", "schedule.Schedule", "schedule.TimedSchedule",
	"conversion options", "compiled instructions", "qblox.ClusterInstructions",
}

// Document is a document the library has read and checked, which cannot change. Its zero value
// holds none, and is refused where one is wanted. Copies share the library's handle, which is
// freed once no copy is left.
type Document[K Kind] struct{ handle *handle }

type handle struct {
	pointer unsafe.Pointer
	kind    kind
}

// Parse has the library read and check the text of a document.
func Parse[K Kind](text string, format rfqontrol.Format) (Document[K], error) {
	var k K
	cFormat, err := getFormat(format)
	if err != nil {
		return Document[K]{}, err
	}
	cText, err := newText(names[k.kind()], text)
	if err != nil {
		return Document[K]{}, err
	}
	defer C.free(unsafe.Pointer(cText))
	return produce[K](func(output *unsafe.Pointer) C.RfqStatus {
		return read(k.kind(), cText, cFormat, output)
	})
}

// Read has the library read and check a file of a document, of the format its extension names.
func Read[K Kind](path string) (Document[K], error) {
	text, format, err := input.ReadFile(path)
	if err != nil {
		return Document[K]{}, err
	}
	return Parse[K](text, format)
}

// New has the library read and check a value that marshals to the JSON of a document.
func New[K Kind](value any) (Document[K], error) {
	var k K
	text, err := input.Marshal(names[k.kind()], value)
	if err != nil {
		return Document[K]{}, err
	}
	return Parse[K](text, rfqontrol.JSON)
}

// Document is the library's document, for the packages of rfqontrol that take one.
func (d Document[K]) Document() Document[K] { return d }

// JSON is the document as the library writes it.
func (d Document[K]) JSON() (string, error) {
	h, err := d.get()
	if err != nil {
		return "", err
	}
	defer runtime.KeepAlive(h)
	return callForJSON(func(json **C.char) C.RfqStatus { return toJSON(h, json) })
}

// MarshalJSON writes the document; the zero value is an error.
func (d Document[K]) MarshalJSON() ([]byte, error) {
	text, err := d.JSON()
	return []byte(text), err
}

// UnmarshalJSON reads and checks a document.
func (d *Document[K]) UnmarshalJSON(text []byte) error {
	read, err := Parse[K](string(text), rfqontrol.JSON)
	*d = read
	return err
}

// get is the handle, or an error for the zero value. The caller keeps the handle alive until the
// library is done with its pointer.
func (d Document[K]) get() (*handle, error) {
	if d.handle == nil {
		var k K
		return nil, input.Invalid("the zero %s holds none: make one with Parse, Read or New", names[k.kind()])
	}
	return d.handle, nil
}

// pointer is the library's pointer, or nil for the zero value, which the library takes as none.
func (d Document[K]) pointer() unsafe.Pointer {
	if d.handle == nil {
		return nil
	}
	return d.handle.pointer
}

// produce runs a call that writes a handle, and holds what it wrote.
func produce[K Kind](action func(output *unsafe.Pointer) C.RfqStatus) (Document[K], error) {
	var k K
	var pointer unsafe.Pointer
	if err := call(func() C.RfqStatus { return action(&pointer) }); err != nil {
		return Document[K]{}, err
	}
	h := &handle{pointer: pointer, kind: k.kind()}
	runtime.AddCleanup(h, free, handle{pointer: pointer, kind: k.kind()})
	return Document[K]{h}, nil
}

func getFormat(format rfqontrol.Format) (C.RfqFormat, error) {
	switch format {
	case rfqontrol.JSON:
		return C.RFQ_FORMAT_JSON, nil
	case rfqontrol.YAML:
		return C.RFQ_FORMAT_YAML, nil
	case rfqontrol.TOML:
		return C.RFQ_FORMAT_TOML, nil
	}
	return 0, input.Invalid("the format is %d, and must be rfqontrol.JSON, YAML or TOML", int(format))
}

func read(k kind, text *C.char, format C.RfqFormat, output *unsafe.Pointer) C.RfqStatus {
	switch k {
	case hardwareConfig:
		return C.rfq_hardware_config_read(text, format, (**C.RfqHardwareConfig)(unsafe.Pointer(output)))
	case deviceConfig:
		return C.rfq_device_config_read(text, format, (**C.RfqDeviceConfig)(unsafe.Pointer(output)))
	case schedule:
		return C.rfq_schedule_read(text, format, (**C.RfqSchedule)(unsafe.Pointer(output)))
	case timedSchedule:
		return C.rfq_timed_schedule_read(text, format, (**C.RfqTimedSchedule)(unsafe.Pointer(output)))
	case conversionOptions:
		return C.rfq_conversion_options_read(text, format, (**C.RfqConversionOptions)(unsafe.Pointer(output)))
	case clusterInstructions:
		return C.rfq_cluster_instructions_read(text, format, (**C.RfqClusterInstructions)(unsafe.Pointer(output)))
	}
	panic("compiled instructions are made by compiling, not read")
}

func toJSON(h *handle, json **C.char) C.RfqStatus {
	switch h.kind {
	case hardwareConfig:
		return C.rfq_hardware_config_to_json((*C.RfqHardwareConfig)(h.pointer), json)
	case deviceConfig:
		return C.rfq_device_config_to_json((*C.RfqDeviceConfig)(h.pointer), json)
	case schedule:
		return C.rfq_schedule_to_json((*C.RfqSchedule)(h.pointer), json)
	case timedSchedule:
		return C.rfq_timed_schedule_to_json((*C.RfqTimedSchedule)(h.pointer), json)
	case conversionOptions:
		return C.rfq_conversion_options_to_json((*C.RfqConversionOptions)(h.pointer), json)
	case compiledInstructions:
		return C.rfq_compiled_instructions_to_json((*C.RfqCompiledInstructions)(h.pointer), json)
	default:
		return C.rfq_cluster_instructions_to_json((*C.RfqClusterInstructions)(h.pointer), json)
	}
}

func free(h handle) {
	switch h.kind {
	case hardwareConfig:
		C.rfq_hardware_config_free((*C.RfqHardwareConfig)(h.pointer))
	case deviceConfig:
		C.rfq_device_config_free((*C.RfqDeviceConfig)(h.pointer))
	case schedule:
		C.rfq_schedule_free((*C.RfqSchedule)(h.pointer))
	case timedSchedule:
		C.rfq_timed_schedule_free((*C.RfqTimedSchedule)(h.pointer))
	case conversionOptions:
		C.rfq_conversion_options_free((*C.RfqConversionOptions)(h.pointer))
	case compiledInstructions:
		C.rfq_compiled_instructions_free((*C.RfqCompiledInstructions)(h.pointer))
	default:
		C.rfq_cluster_instructions_free((*C.RfqClusterInstructions)(h.pointer))
	}
}

// QbloxCompile compiles a timed schedule for the clusters of a hardware configuration.
func QbloxCompile(timed Document[TimedSchedule], hardware Document[HardwareConfig]) (Document[CompiledInstructions], error) {
	timedHandle, err := timed.get()
	if err != nil {
		return Document[CompiledInstructions]{}, err
	}
	hardwareHandle, err := hardware.get()
	if err != nil {
		return Document[CompiledInstructions]{}, err
	}
	defer runtime.KeepAlive(timedHandle)
	defer runtime.KeepAlive(hardwareHandle)
	return produce[CompiledInstructions](func(output *unsafe.Pointer) C.RfqStatus {
		return C.rfq_qblox_compile(
			(*C.RfqTimedSchedule)(timedHandle.pointer),
			(*C.RfqHardwareConfig)(hardwareHandle.pointer),
			(**C.RfqCompiledInstructions)(unsafe.Pointer(output)),
		)
	})
}

// CompileToDevice compiles a schedule of gates and pulses to a timed schedule.
func CompileToDevice(gates Document[Schedule], device Document[DeviceConfig]) (Document[TimedSchedule], error) {
	scheduleHandle, err := gates.get()
	if err != nil {
		return Document[TimedSchedule]{}, err
	}
	deviceHandle, err := device.get()
	if err != nil {
		return Document[TimedSchedule]{}, err
	}
	defer runtime.KeepAlive(scheduleHandle)
	defer runtime.KeepAlive(deviceHandle)
	return produce[TimedSchedule](func(output *unsafe.Pointer) C.RfqStatus {
		return C.rfq_compile_to_device(
			(*C.RfqSchedule)(scheduleHandle.pointer),
			(*C.RfqDeviceConfig)(deviceHandle.pointer),
			(**C.RfqTimedSchedule)(unsafe.Pointer(output)),
		)
	})
}

// ConvertToSchedule converts an OpenQASM 3 program to a schedule. Options that are the zero
// value are none.
func ConvertToSchedule(program string, options Document[ConversionOptions]) (Document[Schedule], error) {
	cProgram, err := newText("program", program)
	if err != nil {
		return Document[Schedule]{}, err
	}
	defer C.free(unsafe.Pointer(cProgram))
	defer runtime.KeepAlive(options.handle)
	return produce[Schedule](func(output *unsafe.Pointer) C.RfqStatus {
		return C.rfq_convert_to_schedule(
			cProgram, (*C.RfqConversionOptions)(options.pointer()), (**C.RfqSchedule)(unsafe.Pointer(output)),
		)
	})
}

// Compile compiles an OpenQASM 3 program to instructions. Options that are the zero value are
// none.
func Compile(
	program string,
	device Document[DeviceConfig],
	hardware Document[HardwareConfig],
	repetitions uint32,
	options Document[ConversionOptions],
) (Document[CompiledInstructions], error) {
	deviceHandle, err := device.get()
	if err != nil {
		return Document[CompiledInstructions]{}, err
	}
	hardwareHandle, err := hardware.get()
	if err != nil {
		return Document[CompiledInstructions]{}, err
	}
	cProgram, err := newText("program", program)
	if err != nil {
		return Document[CompiledInstructions]{}, err
	}
	defer C.free(unsafe.Pointer(cProgram))
	defer runtime.KeepAlive(deviceHandle)
	defer runtime.KeepAlive(hardwareHandle)
	defer runtime.KeepAlive(options.handle)
	return produce[CompiledInstructions](func(output *unsafe.Pointer) C.RfqStatus {
		return C.rfq_compile(
			cProgram,
			(*C.RfqDeviceConfig)(deviceHandle.pointer),
			(*C.RfqHardwareConfig)(hardwareHandle.pointer),
			C.uint32_t(repetitions),
			(*C.RfqConversionOptions)(options.pointer()),
			(**C.RfqCompiledInstructions)(unsafe.Pointer(output)),
		)
	})
}

// runInstructions runs a call of the cluster that takes a cluster's instructions.
func (c *QbloxCluster) runInstructions(
	instructions Document[ClusterInstructions],
	action func(cluster *C.RfqQbloxCluster, instructions *C.RfqClusterInstructions) C.RfqStatus,
) error {
	h, err := instructions.get()
	if err != nil {
		return err
	}
	defer runtime.KeepAlive(h)
	return call(func() C.RfqStatus { return action(c.handle, (*C.RfqClusterInstructions)(h.pointer)) })
}

func (c *QbloxCluster) Prepare(instructions Document[ClusterInstructions]) error {
	return c.runInstructions(instructions, func(cluster *C.RfqQbloxCluster, i *C.RfqClusterInstructions) C.RfqStatus {
		return C.rfq_qblox_prepare(cluster, i)
	})
}

func (c *QbloxCluster) Start(instructions Document[ClusterInstructions]) error {
	return c.runInstructions(instructions, func(cluster *C.RfqQbloxCluster, i *C.RfqClusterInstructions) C.RfqStatus {
		return C.rfq_qblox_start(cluster, i)
	})
}

func (c *QbloxCluster) WaitDone(instructions Document[ClusterInstructions], timeoutMs uint32) error {
	return c.runInstructions(instructions, func(cluster *C.RfqQbloxCluster, i *C.RfqClusterInstructions) C.RfqStatus {
		return C.rfq_qblox_wait_done(cluster, i, C.uint32_t(timeoutMs))
	})
}

// ValuesKind is which of a Result's slices hold its values.
type ValuesKind int

const (
	ValuesIQ           ValuesKind = C.RFQ_VALUES_IQ
	ValuesThresholded  ValuesKind = C.RFQ_VALUES_THRESHOLDED
	ValuesCounts       ValuesKind = C.RFQ_VALUES_COUNTS
	ValuesDistribution ValuesKind = C.RFQ_VALUES_DISTRIBUTION
	ValuesTimes        ValuesKind = C.RFQ_VALUES_TIMES
	ValuesTimeTraces   ValuesKind = C.RFQ_VALUES_TIME_TRACES
)

// protocols and binModes are the names of the library's enums, as JSON writes them.
var (
	protocols = map[C.RfqAcquisitionProtocol]string{
		C.RFQ_SSB_INTEGRATION_COMPLEX:                  "SSBIntegrationComplex",
		C.RFQ_NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION: "NumericalSeparatedWeightedIntegration",
		C.RFQ_THRESHOLDED_IQ_INTEGRATION:               "ThresholdedIQIntegration",
		C.RFQ_TRACE:                                    "Trace",
		C.RFQ_TRIGGER_COUNT:                            "TriggerCount",
		C.RFQ_THRESHOLDED_TRIGGER_COUNT:                "ThresholdedTriggerCount",
		C.RFQ_TIMETAG:                                  "Timetag",
		C.RFQ_TIMETAG_TRACE:                            "TimetagTrace",
	}
	binModes = map[C.RfqBinMode]string{
		C.RFQ_BIN_MODE_AVERAGE:      "average",
		C.RFQ_BIN_MODE_APPEND:       "append",
		C.RFQ_BIN_MODE_DISTRIBUTION: "distribution",
	}
)

// Result is what one acquisition label measured, copied out of the library. Kind says which of
// the slices hold the values; the others are nil, and those it names are never nil.
type Result struct {
	Label       string
	Protocol    string
	BinMode     string
	Repetitions uint32
	Kind        ValuesKind
	// IQ holds points in the IQ plane.
	IQ []complex128
	// Values holds the numbers of the other kinds, those of time traces one after the other.
	Values []float64
	// Counts and Occurrences are a distribution.
	Counts, Occurrences []uint32
	// TraceEnds is where each time trace ends in Values.
	TraceEnds []int
}

// GetResults is what a run of instructions measured, read as arrays.
func (c *QbloxCluster) GetResults(instructions Document[ClusterInstructions]) ([]Result, error) {
	var results *C.RfqResults
	err := c.runInstructions(instructions, func(cluster *C.RfqQbloxCluster, i *C.RfqClusterInstructions) C.RfqStatus {
		return C.rfq_qblox_get_results(cluster, i, &results)
	})
	if err != nil {
		return nil, err
	}
	defer C.rfq_results_free(results)
	var count C.size_t
	if err := call(func() C.RfqStatus { return C.rfq_results_get_count(results, &count) }); err != nil {
		return nil, err
	}
	read := make([]Result, count)
	for index := range read {
		var result C.RfqAcquisitionResult
		if err := call(func() C.RfqStatus { return C.rfq_results_get(results, C.size_t(index), &result) }); err != nil {
			return nil, err
		}
		read[index] = getResult(&result)
	}
	return read, nil
}

// GetResultsJSON is what a run of instructions measured, as the library writes it in JSON.
func (c *QbloxCluster) GetResultsJSON(instructions Document[ClusterInstructions]) (string, error) {
	var results *C.RfqResults
	err := c.runInstructions(instructions, func(cluster *C.RfqQbloxCluster, i *C.RfqClusterInstructions) C.RfqStatus {
		return C.rfq_qblox_get_results(cluster, i, &results)
	})
	if err != nil {
		return "", err
	}
	defer C.rfq_results_free(results)
	return callForJSON(func(json **C.char) C.RfqStatus { return C.rfq_results_to_json(results, json) })
}

func getResult(result *C.RfqAcquisitionResult) Result {
	read := Result{
		Label:       C.GoString(result.label),
		Protocol:    protocols[C.RfqAcquisitionProtocol(result.protocol)],
		BinMode:     binModes[C.RfqBinMode(result.bin_mode)],
		Repetitions: uint32(result.repetitions),
		Kind:        ValuesKind(result.kind),
	}
	length := int(result.length)
	switch read.Kind {
	case ValuesIQ:
		i, q := getSlice[float64](result.values, length), getSlice[float64](result.imaginary, length)
		read.IQ = make([]complex128, length)
		for index := range read.IQ {
			read.IQ[index] = complex(i[index], q[index])
		}
	case ValuesDistribution:
		read.Counts = slices.Clone(getSlice[uint32](result.counts, int(result.distribution_length)))
		read.Occurrences = slices.Clone(getSlice[uint32](result.occurrences, int(result.distribution_length)))
	default:
		read.Values = slices.Clone(getSlice[float64](result.values, length))
	}
	if read.Kind == ValuesTimeTraces {
		ends := getSlice[C.size_t](result.trace_ends, int(result.trace_count))
		read.TraceEnds = make([]int, len(ends))
		for index, end := range ends {
			read.TraceEnds[index] = int(end)
		}
	}
	return read
}

// getSlice is the library's array in place, never nil: copy what is kept.
func getSlice[T any, P any](start *P, length int) []T {
	if length == 0 {
		return []T{}
	}
	return unsafe.Slice((*T)(unsafe.Pointer(start)), length)
}

// ClusterNames are the names of the clusters that instructions were compiled for, as JSON.
func ClusterNames(compiled Document[CompiledInstructions]) (string, error) {
	return compiledJSON(compiled, func(compiled *C.RfqCompiledInstructions, json **C.char) C.RfqStatus {
		return C.rfq_compiled_instructions_get_names(compiled, json)
	})
}

// Generic is what to set the local oscillators outside the clusters to, as JSON.
func Generic(compiled Document[CompiledInstructions]) (string, error) {
	return compiledJSON(compiled, func(compiled *C.RfqCompiledInstructions, json **C.char) C.RfqStatus {
		return C.rfq_compiled_instructions_get_generic(compiled, json)
	})
}

// Cluster is the instructions of the cluster of a name.
func Cluster(compiled Document[CompiledInstructions], name string) (Document[ClusterInstructions], error) {
	h, err := compiled.get()
	if err != nil {
		return Document[ClusterInstructions]{}, err
	}
	defer runtime.KeepAlive(h)
	cName, err := newText("name", name)
	if err != nil {
		return Document[ClusterInstructions]{}, err
	}
	defer C.free(unsafe.Pointer(cName))
	return produce[ClusterInstructions](func(output *unsafe.Pointer) C.RfqStatus {
		return C.rfq_compiled_instructions_get_cluster(
			(*C.RfqCompiledInstructions)(h.pointer), cName, (**C.RfqClusterInstructions)(unsafe.Pointer(output)),
		)
	})
}

func compiledJSON(
	compiled Document[CompiledInstructions], action func(*C.RfqCompiledInstructions, **C.char) C.RfqStatus,
) (string, error) {
	h, err := compiled.get()
	if err != nil {
		return "", err
	}
	defer runtime.KeepAlive(h)
	return callForJSON(func(json **C.char) C.RfqStatus { return action((*C.RfqCompiledInstructions)(h.pointer), json) })
}
