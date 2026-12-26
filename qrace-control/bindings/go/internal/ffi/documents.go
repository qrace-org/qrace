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
	compiledInstructions
	clusterInstructions
)

// The kinds of document.
type (
	HardwareConfig       struct{}
	DeviceConfig         struct{}
	Schedule             struct{}
	TimedSchedule        struct{}
	CompiledInstructions struct{}
	ClusterInstructions  struct{}
)

func (HardwareConfig) kind() kind       { return hardwareConfig }
func (DeviceConfig) kind() kind         { return deviceConfig }
func (Schedule) kind() kind             { return schedule }
func (TimedSchedule) kind() kind        { return timedSchedule }
func (CompiledInstructions) kind() kind { return compiledInstructions }
func (ClusterInstructions) kind() kind  { return clusterInstructions }

// kindNames are what the Go types that hold each kind are called.
var kindNames = [...]string{
	"qblox.HardwareConfig", "schedule.DeviceConfig", "schedule.Schedule", "schedule.TimedSchedule",
	"compiled instructions", "qblox.ClusterInstructions",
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
	cText, err := newText(kindNames[k.kind()], text)
	if err != nil {
		return Document[K]{}, err
	}
	defer C.free(unsafe.Pointer(cText))
	return produce[K](func(output *unsafe.Pointer) C.RfqStatus {
		return readDocument(k.kind(), cText, cFormat, output)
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
	text, err := input.Marshal(kindNames[k.kind()], value)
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
	parsed, err := Parse[K](string(text), rfqontrol.JSON)
	*d = parsed
	return err
}

// get is the handle, or an error for the zero value. The caller keeps the handle alive until the
// library is done with its pointer.
func (d Document[K]) get() (*handle, error) {
	if d.handle == nil {
		var k K
		return nil, input.Invalid("the zero %s holds none: make one with Parse, Read or New", kindNames[k.kind()])
	}
	return d.handle, nil
}

// produce runs a call that writes a handle, and holds what it wrote.
func produce[K Kind](action func(output *unsafe.Pointer) C.RfqStatus) (Document[K], error) {
	var k K
	var pointer unsafe.Pointer
	if err := call(func() C.RfqStatus { return action(&pointer) }); err != nil {
		return Document[K]{}, err
	}
	h := &handle{pointer: pointer, kind: k.kind()}
	// The cleanup is given a copy of the handle: one that refers to h would keep h alive.
	runtime.AddCleanup(h, freeHandle, handle{pointer: pointer, kind: k.kind()})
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

// readDocument has the library parse text as a document of a kind.
func readDocument(k kind, text *C.char, format C.RfqFormat, output *unsafe.Pointer) C.RfqStatus {
	switch k {
	case hardwareConfig:
		return C.rfq_hardware_config_read(text, format, (**C.RfqHardwareConfig)(unsafe.Pointer(output)))
	case deviceConfig:
		return C.rfq_device_config_read(text, format, (**C.RfqDeviceConfig)(unsafe.Pointer(output)))
	case schedule:
		return C.rfq_schedule_read(text, format, (**C.RfqSchedule)(unsafe.Pointer(output)))
	case timedSchedule:
		return C.rfq_timed_schedule_read(text, format, (**C.RfqTimedSchedule)(unsafe.Pointer(output)))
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
	case compiledInstructions:
		return C.rfq_compiled_instructions_to_json((*C.RfqCompiledInstructions)(h.pointer), json)
	default:
		return C.rfq_cluster_instructions_to_json((*C.RfqClusterInstructions)(h.pointer), json)
	}
}

// freeHandle frees a document, by the function of its kind.
func freeHandle(h handle) {
	switch h.kind {
	case hardwareConfig:
		C.rfq_hardware_config_free((*C.RfqHardwareConfig)(h.pointer))
	case deviceConfig:
		C.rfq_device_config_free((*C.RfqDeviceConfig)(h.pointer))
	case schedule:
		C.rfq_schedule_free((*C.RfqSchedule)(h.pointer))
	case timedSchedule:
		C.rfq_timed_schedule_free((*C.RfqTimedSchedule)(h.pointer))
	case compiledInstructions:
		C.rfq_compiled_instructions_free((*C.RfqCompiledInstructions)(h.pointer))
	default:
		C.rfq_cluster_instructions_free((*C.RfqClusterInstructions)(h.pointer))
	}
}
