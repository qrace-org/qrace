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
#include <stdlib.h>
#include "rfqontrol_tuner.h"
*/
import "C"

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"unsafe"
)

// kind is a type of document the library reads.
type kind int

const (
	deviceConfigKind kind = iota
	nodeConfigKind
	spiConfigKind
	hardwareConfigKind
	deviceStateKind
)

// names are what the Go types that hold each kind are called.
var names = [...]string{"DeviceConfig", "NodeConfig", "SPIConfig", "HardwareConfig", "DeviceState"}

// document is a document the library has read and checked, which cannot change. Its zero value
// holds none. Copies share the library's handle, which is freed once no copy is left.
type document struct{ handle *handle }

type handle struct {
	pointer unsafe.Pointer
	kind    kind
}

// parse has the library read and check the text of a document.
func parse(k kind, text string, format Format) (document, error) {
	var cFormat C.RfqFormat
	switch format {
	case JSON:
		cFormat = C.RFQ_FORMAT_JSON
	case YAML:
		cFormat = C.RFQ_FORMAT_YAML
	case TOML:
		cFormat = C.RFQ_FORMAT_TOML
	default:
		return document{}, invalid("the format is %d, and must be tuner.JSON, YAML or TOML", int(format))
	}
	cText, err := toCString(text, "the "+names[k])
	if err != nil {
		return document{}, err
	}
	defer C.free(unsafe.Pointer(cText))
	var pointer unsafe.Pointer
	if err := call(func() C.RfqTunerStatus { return read(k, cText, cFormat, &pointer) }); err != nil {
		return document{}, err
	}
	return hold(k, pointer), nil
}

// hold holds a handle the library made, and frees it once nothing refers to it.
func hold(k kind, pointer unsafe.Pointer) document {
	h := &handle{pointer: pointer, kind: k}
	runtime.AddCleanup(h, free, handle{pointer: pointer, kind: k})
	return document{h}
}

// readFile has the library read and check a file of a document, of the format its extension
// names: .json, .yaml, .yml or .toml.
func readFile(k kind, path string) (document, error) {
	formats := map[string]Format{".json": JSON, ".yaml": YAML, ".yml": YAML, ".toml": TOML}
	format, ok := formats[strings.ToLower(filepath.Ext(path))]
	if !ok {
		return document{}, invalid("%s: %q is none of .json, .yaml, .yml and .toml", path, filepath.Ext(path))
	}
	text, err := os.ReadFile(path)
	if err != nil {
		return document{}, &Error{Kind: IO, Message: fmt.Sprintf("io error: %v", err)}
	}
	return parse(k, string(text), format)
}

// newDocument has the library read and check a value that marshals to the JSON of a document.
func newDocument(k kind, value any) (document, error) {
	text, err := json.Marshal(value)
	if err != nil {
		return document{}, invalid("the %s cannot be written as JSON: %v", names[k], err)
	}
	return parse(k, string(text), JSON)
}

// JSON is the document as the library writes it.
func (d document) JSON() (string, error) {
	if d.handle == nil {
		return "", invalid("the zero value holds no document: make one with Parse, Read or New")
	}
	defer runtime.KeepAlive(d.handle)
	var text *C.char
	if err := call(func() C.RfqTunerStatus { return toJSON(d.handle, &text) }); err != nil {
		return "", err
	}
	return takeString(text), nil
}

// MarshalJSON writes the document; the zero value is an error.
func (d document) MarshalJSON() ([]byte, error) {
	text, err := d.JSON()
	return []byte(text), err
}

// pointer is the library's pointer, or nil for the zero value, which the library takes as none.
// The caller keeps d alive until the library is done with it.
func (d document) pointer() unsafe.Pointer {
	if d.handle == nil {
		return nil
	}
	return d.handle.pointer
}

func read(k kind, text *C.char, format C.RfqFormat, output *unsafe.Pointer) C.RfqTunerStatus {
	switch k {
	case deviceConfigKind:
		return C.rfq_tuner_device_config_read(text, format, (**C.RfqTunerDeviceConfig)(unsafe.Pointer(output)))
	case nodeConfigKind:
		return C.rfq_tuner_node_config_read(text, format, (**C.RfqTunerNodeConfig)(unsafe.Pointer(output)))
	case spiConfigKind:
		return C.rfq_tuner_spi_config_read(text, format, (**C.RfqTunerSpiConfig)(unsafe.Pointer(output)))
	case hardwareConfigKind:
		return C.rfq_tuner_hardware_config_read(text, format, (**C.RfqTunerHardwareConfig)(unsafe.Pointer(output)))
	default:
		return C.rfq_tuner_device_state_read(text, format, (**C.RfqTunerDeviceState)(unsafe.Pointer(output)))
	}
}

func toJSON(h *handle, json **C.char) C.RfqTunerStatus {
	switch h.kind {
	case deviceConfigKind:
		return C.rfq_tuner_device_config_to_json((*C.RfqTunerDeviceConfig)(h.pointer), json)
	case nodeConfigKind:
		return C.rfq_tuner_node_config_to_json((*C.RfqTunerNodeConfig)(h.pointer), json)
	case spiConfigKind:
		return C.rfq_tuner_spi_config_to_json((*C.RfqTunerSpiConfig)(h.pointer), json)
	case hardwareConfigKind:
		return C.rfq_tuner_hardware_config_to_json((*C.RfqTunerHardwareConfig)(h.pointer), json)
	default:
		return C.rfq_tuner_device_state_to_json((*C.RfqTunerDeviceState)(h.pointer), json)
	}
}

func free(h handle) {
	switch h.kind {
	case deviceConfigKind:
		C.rfq_tuner_device_config_free((*C.RfqTunerDeviceConfig)(h.pointer))
	case nodeConfigKind:
		C.rfq_tuner_node_config_free((*C.RfqTunerNodeConfig)(h.pointer))
	case spiConfigKind:
		C.rfq_tuner_spi_config_free((*C.RfqTunerSpiConfig)(h.pointer))
	case hardwareConfigKind:
		C.rfq_tuner_hardware_config_free((*C.RfqTunerHardwareConfig)(h.pointer))
	default:
		C.rfq_tuner_device_state_free((*C.RfqTunerDeviceState)(h.pointer))
	}
}

// DeviceConfig is tergite-tuner's device_config.toml: what is known of each resonator, qubit and
// coupler before tuning. The library reads and checks it where it is made: anything wrong in it
// is an InvalidInput. It cannot change. The zero value holds none, and Open refuses it.
type DeviceConfig struct{ document }

// ParseDeviceConfig reads the text of a device configuration, TOML or JSON.
func ParseDeviceConfig(text string, format Format) (DeviceConfig, error) {
	read, err := parse(deviceConfigKind, text, format)
	return DeviceConfig{read}, err
}

// ReadDeviceConfig reads a device configuration from a file ending in .toml or .json.
func ReadDeviceConfig(path string) (DeviceConfig, error) {
	read, err := readFile(deviceConfigKind, path)
	return DeviceConfig{read}, err
}

// NewDeviceConfig makes a device configuration of a value that marshals to its JSON.
func NewDeviceConfig(value any) (DeviceConfig, error) {
	read, err := newDocument(deviceConfigKind, value)
	return DeviceConfig{read}, err
}

// NodeConfig is tergite-tuner's node_config.toml: values laid over the device state while a node
// runs, by node, then by element or "all". It is checked and held as DeviceConfig is; the zero
// value is none, which a session may be opened with.
type NodeConfig struct{ document }

// ParseNodeConfig reads the text of a node configuration, TOML or JSON.
func ParseNodeConfig(text string, format Format) (NodeConfig, error) {
	read, err := parse(nodeConfigKind, text, format)
	return NodeConfig{read}, err
}

// ReadNodeConfig reads a node configuration from a file ending in .toml or .json.
func ReadNodeConfig(path string) (NodeConfig, error) {
	read, err := readFile(nodeConfigKind, path)
	return NodeConfig{read}, err
}

// NewNodeConfig makes a node configuration of a value that marshals to its JSON.
func NewNodeConfig(value any) (NodeConfig, error) {
	read, err := newDocument(nodeConfigKind, value)
	return NodeConfig{read}, err
}

// SPIConfig is tergite-tuner's spi_config.toml: the DAC of an SPI rack that biases each coupler,
// and how its current may change. It is checked and held as DeviceConfig is; the zero value is
// none.
type SPIConfig struct{ document }

// ParseSPIConfig reads the text of an SPI configuration, TOML or JSON.
func ParseSPIConfig(text string, format Format) (SPIConfig, error) {
	read, err := parse(spiConfigKind, text, format)
	return SPIConfig{read}, err
}

// ReadSPIConfig reads an SPI configuration from a file ending in .toml or .json.
func ReadSPIConfig(path string) (SPIConfig, error) {
	read, err := readFile(spiConfigKind, path)
	return SPIConfig{read}, err
}

// NewSPIConfig makes an SPI configuration of a value that marshals to its JSON.
func NewSPIConfig(value any) (SPIConfig, error) {
	read, err := newDocument(spiConfigKind, value)
	return SPIConfig{read}, err
}

// HardwareConfig is qblox-scheduler's hardware configuration, as rfqontrol reads and checks it.
// It is checked and held as DeviceConfig is; the zero value holds none, and Open refuses it.
//
// rfqontrol's own qblox.HardwareConfig marshals to the JSON NewHardwareConfig takes.
type HardwareConfig struct{ document }

// ParseHardwareConfig reads the text of a hardware configuration, JSON or YAML.
func ParseHardwareConfig(text string, format Format) (HardwareConfig, error) {
	read, err := parse(hardwareConfigKind, text, format)
	return HardwareConfig{read}, err
}

// ReadHardwareConfig reads a hardware configuration from a file ending in .json, .yaml or .yml.
func ReadHardwareConfig(path string) (HardwareConfig, error) {
	read, err := readFile(hardwareConfigKind, path)
	return HardwareConfig{read}, err
}

// NewHardwareConfig makes a hardware configuration of a value that marshals to its JSON, such as
// rfqontrol's qblox.HardwareConfig or a map.
func NewHardwareConfig(value any) (HardwareConfig, error) {
	read, err := newDocument(hardwareConfigKind, value)
	return HardwareConfig{read}, err
}

// Status is whether an element is calibrated for a node.
type Status string

// The statuses of an element for a node.
const (
	Calibrated    Status = "calibrated"
	NotCalibrated Status = "not_calibrated"
)

// DeviceState is the device state, as tergite-tuner's results.json: each element's values, and
// its status for each node. A session gives it, and a later one may start from it. It is checked
// and held as DeviceConfig is; the zero value is none.
type DeviceState struct {
	document
	values stateValues
}

type stateValues struct {
	Transmons map[string]map[string]any    `json:"transmons"`
	Couplers  map[string]map[string]any    `json:"couplers"`
	Statuses  map[string]map[string]Status `json:"cs"`
}

// ParseDeviceState reads the text of a device state, JSON or TOML.
func ParseDeviceState(text string, format Format) (DeviceState, error) {
	return newState(parse(deviceStateKind, text, format))
}

// ReadDeviceState reads a device state from a file ending in .json or .toml, such as the
// results.json of a session's output.
func ReadDeviceState(path string) (DeviceState, error) {
	return newState(readFile(deviceStateKind, path))
}

// NewDeviceState makes a device state of a value that marshals to its JSON.
func NewDeviceState(value any) (DeviceState, error) {
	return newState(newDocument(deviceStateKind, value))
}

// newState holds a device state the library made, with its values as the library writes them.
func newState(read document, err error) (DeviceState, error) {
	if err != nil {
		return DeviceState{}, err
	}
	text, err := read.JSON()
	if err != nil {
		return DeviceState{}, err
	}
	state := DeviceState{document: read}
	if err := json.Unmarshal([]byte(text), &state.values); err != nil {
		return DeviceState{}, &Error{Kind: Internal, Message: fmt.Sprintf("internal error: the device state is not valid: %v", err)}
	}
	return state, nil
}

// Transmons are each qubit's values, nested by the segments of their names.
func (s DeviceState) Transmons() map[string]map[string]any { return s.values.Transmons }

// Couplers are each coupler's values.
func (s DeviceState) Couplers() map[string]map[string]any { return s.values.Couplers }

// Statuses are each element's status by node.
func (s DeviceState) Statuses() map[string]map[string]Status { return s.values.Statuses }

func invalid(format string, arguments ...any) error {
	return &Error{Kind: InvalidInput, Message: "invalid input: " + fmt.Sprintf(format, arguments...)}
}
