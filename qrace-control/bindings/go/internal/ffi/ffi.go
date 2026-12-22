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

// Package ffi is the one place that calls the C ABI of rfqontrol.
//
// Build the library first: cargo build --release -p rfqontrol-ffi
package ffi

/*
#cgo CFLAGS: -I${SRCDIR}/../../../../crates/rfqontrol-ffi/include
#cgo LDFLAGS: ${SRCDIR}/../../../../target/release/librfqontrol_ffi.a
#cgo darwin LDFLAGS: -lm
#cgo linux LDFLAGS: -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc
#include <stdlib.h>
#include "rfqontrol.h"
*/
import "C"

import (
	"fmt"
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"unsafe"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
)

// QbloxCluster is an open handle. It is not safe for use by several goroutines at once.
type QbloxCluster struct {
	handle *C.RfqQbloxCluster
}

func QbloxConnect(address string, timeoutMs uint32) (*QbloxCluster, error) {
	cAddress, textErr := newText("address", address)
	if textErr != nil {
		return nil, textErr
	}
	defer C.free(unsafe.Pointer(cAddress))
	cluster := &QbloxCluster{}
	err := call(func() C.RfqStatus {
		return C.rfq_qblox_connect(cAddress, C.uint32_t(timeoutMs), &cluster.handle)
	})
	if err != nil {
		return nil, err
	}
	return cluster, nil
}

// Close frees the handle. Closing twice does nothing.
func (c *QbloxCluster) Close() {
	C.rfq_qblox_close(c.handle)
	c.handle = nil
}

func (c *QbloxCluster) GetIdentity() (string, error) {
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qblox_get_identity(c.handle, json)
	})
}

func (c *QbloxCluster) GetModules() (string, error) {
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qblox_get_modules(c.handle, json)
	})
}

func (c *QbloxCluster) CheckErrorQueue() error {
	return call(func() C.RfqStatus { return C.rfq_qblox_check_error_queue(c.handle) })
}

func (c *QbloxCluster) UploadSequence(slot, sequencer uint32, sequenceJSON string) error {
	cSequence, textErr := newText("sequenceJSON", sequenceJSON)
	if textErr != nil {
		return textErr
	}
	defer C.free(unsafe.Pointer(cSequence))
	return call(func() C.RfqStatus {
		return C.rfq_qblox_upload_sequence(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), cSequence)
	})
}

func (c *QbloxCluster) ArmSequencer(slot, sequencer uint32) error {
	return call(func() C.RfqStatus {
		return C.rfq_qblox_arm_sequencer(c.handle, C.uint32_t(slot), C.uint32_t(sequencer))
	})
}

func (c *QbloxCluster) StartSequencer(slot, sequencer uint32) error {
	return call(func() C.RfqStatus {
		return C.rfq_qblox_start_sequencer(c.handle, C.uint32_t(slot), C.uint32_t(sequencer))
	})
}

func (c *QbloxCluster) StopSequencer(slot, sequencer uint32) error {
	return call(func() C.RfqStatus {
		return C.rfq_qblox_stop_sequencer(c.handle, C.uint32_t(slot), C.uint32_t(sequencer))
	})
}

func (c *QbloxCluster) StartAllSequencers() error {
	return call(func() C.RfqStatus { return C.rfq_qblox_start_all_sequencers(c.handle) })
}

func (c *QbloxCluster) StopAllSequencers() error {
	return call(func() C.RfqStatus { return C.rfq_qblox_stop_all_sequencers(c.handle) })
}

func (c *QbloxCluster) DeleteAcquisitionData(slot, sequencer uint32) error {
	return call(func() C.RfqStatus {
		return C.rfq_qblox_delete_acquisition_data(c.handle, C.uint32_t(slot), C.uint32_t(sequencer))
	})
}

func (c *QbloxCluster) StoreScopeAcquisition(slot, sequencer uint32, name string) error {
	cName, textErr := newText("name", name)
	if textErr != nil {
		return textErr
	}
	defer C.free(unsafe.Pointer(cName))
	return call(func() C.RfqStatus {
		return C.rfq_qblox_store_scope_acquisition(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), cName)
	})
}

func (c *QbloxCluster) GetSequencerStatus(slot, sequencer uint32) (string, error) {
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qblox_get_sequencer_status(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), json)
	})
}

func (c *QbloxCluster) WaitForSequencer(slot, sequencer, timeoutMs uint32) (string, error) {
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qblox_wait_for_sequencer(
			c.handle, C.uint32_t(slot), C.uint32_t(sequencer), C.uint32_t(timeoutMs), json)
	})
}

func (c *QbloxCluster) GetAcquisitions(slot, sequencer uint32) (string, error) {
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qblox_get_acquisitions(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), json)
	})
}

// CheckTexts fails with rfqontrol.InvalidInput if a text holds a zero byte: a C string ends
// at its first one, so the rest of the text would be cut off. It takes names and texts in turn.
func CheckTexts(namesAndTexts ...string) error {
	for index := 0; index+1 < len(namesAndTexts); index += 2 {
		if strings.ContainsRune(namesAndTexts[index+1], 0) {
			return &rfqontrol.Error{
				Kind:    rfqontrol.InvalidInput,
				Message: "invalid input: '" + namesAndTexts[index] + "' holds a zero byte",
			}
		}
	}
	return nil
}

// Document is what the library reads and checks as a whole, and writes back as the JSON that
// the compile functions take.
type Document int

const (
	HardwareConfig Document = iota
	DeviceConfig
	Schedule
	TimedSchedule
)

// ReadDocument has the library check the text of a document, JSON or, but for a schedule,
// YAML, and returns it as the JSON the compile functions take.
func ReadDocument(document Document, text string) (string, error) {
	cText, textErr := newText(
		[]string{"hardware configuration", "device configuration", "schedule", "timed schedule"}[document], text,
	)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cText))
	return callForJSON(func(json **C.char) C.RfqStatus {
		switch document {
		case HardwareConfig:
			return C.rfq_read_hardware_config(cText, json)
		case DeviceConfig:
			return C.rfq_read_device_config(cText, json)
		case Schedule:
			return C.rfq_read_schedule(cText, json)
		default:
			return C.rfq_read_timed_schedule(cText, json)
		}
	})
}

// ReadTextFile reads a file whose extension is one of those given, such as ".json".
func ReadTextFile(path string, extensions ...string) (string, error) {
	extension := strings.ToLower(filepath.Ext(path))
	for _, allowed := range extensions {
		if extension == allowed {
			text, err := os.ReadFile(path)
			if err != nil {
				return "", &rfqontrol.Error{Kind: rfqontrol.InvalidInput, Message: "invalid input: " + err.Error()}
			}
			return string(text), nil
		}
	}
	return "", &rfqontrol.Error{
		Kind: rfqontrol.InvalidInput,
		Message: fmt.Sprintf(
			"invalid input: %s: %q is none of %s", path, filepath.Ext(path), strings.Join(extensions, ", "),
		),
	}
}

func QasmParse(program string) (string, error) {
	cProgram, textErr := newText("program", program)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cProgram))
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qasm_parse(cProgram, json)
	})
}

func ConvertToSchedule(program string) (string, error) {
	cProgram, textErr := newText("program", program)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cProgram))
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_convert_to_schedule(cProgram, json)
	})
}

func Compile(program, deviceConfig, hardwareConfig string, repetitions uint32) (string, error) {
	cProgram, textErr := newText("program", program)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cProgram))
	cDevice, textErr := newText("deviceConfig", deviceConfig)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cDevice))
	cHardware, textErr := newText("hardwareConfig", hardwareConfig)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cHardware))
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_compile(cProgram, cDevice, cHardware, C.uint32_t(repetitions), json)
	})
}

func ConvertToScheduleWith(program, options string) (string, error) {
	cProgram, textErr := newText("program", program)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cProgram))
	cOptions, textErr := newText("options", options)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cOptions))
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_convert_to_schedule_with(cProgram, cOptions, json)
	})
}

func CompileWith(
	program, deviceConfig, hardwareConfig string, repetitions uint32, options string,
) (string, error) {
	cProgram, textErr := newText("program", program)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cProgram))
	cDevice, textErr := newText("deviceConfig", deviceConfig)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cDevice))
	cHardware, textErr := newText("hardwareConfig", hardwareConfig)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cHardware))
	cOptions, textErr := newText("options", options)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cOptions))
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_compile_with(
			cProgram, cDevice, cHardware, C.uint32_t(repetitions), cOptions, json,
		)
	})
}

func QbloxCompile(scheduleJSON, hardwareConfig string) (string, error) {
	cSchedule, textErr := newText("scheduleJSON", scheduleJSON)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cSchedule))
	cConfig, textErr := newText("hardwareConfig", hardwareConfig)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cConfig))
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qblox_compile(cSchedule, cConfig, json)
	})
}

func CompileToDevice(scheduleJSON, deviceConfig string) (string, error) {
	cSchedule, textErr := newText("scheduleJSON", scheduleJSON)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cSchedule))
	cDevice, textErr := newText("deviceConfig", deviceConfig)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cDevice))
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_compile_to_device(cSchedule, cDevice, json)
	})
}

func (c *QbloxCluster) Prepare(instructionsJSON string) error {
	cInstructions, textErr := newText("instructionsJSON", instructionsJSON)
	if textErr != nil {
		return textErr
	}
	defer C.free(unsafe.Pointer(cInstructions))
	return call(func() C.RfqStatus { return C.rfq_qblox_prepare(c.handle, cInstructions) })
}

func (c *QbloxCluster) Start(instructionsJSON string) error {
	cInstructions, textErr := newText("instructionsJSON", instructionsJSON)
	if textErr != nil {
		return textErr
	}
	defer C.free(unsafe.Pointer(cInstructions))
	return call(func() C.RfqStatus { return C.rfq_qblox_start(c.handle, cInstructions) })
}

func (c *QbloxCluster) WaitDone(instructionsJSON string, timeoutMs uint32) error {
	cInstructions, textErr := newText("instructionsJSON", instructionsJSON)
	if textErr != nil {
		return textErr
	}
	defer C.free(unsafe.Pointer(cInstructions))
	return call(func() C.RfqStatus {
		return C.rfq_qblox_wait_done(c.handle, cInstructions, C.uint32_t(timeoutMs))
	})
}

func (c *QbloxCluster) GetResults(instructionsJSON string) (string, error) {
	cInstructions, textErr := newText("instructionsJSON", instructionsJSON)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cInstructions))
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qblox_get_results(c.handle, cInstructions, json)
	})
}

func QbloxJoinBits(resultsJSON, register string) (string, error) {
	cResults, textErr := newText("resultsJSON", resultsJSON)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cResults))
	cRegister, textErr := newText("register", register)
	if textErr != nil {
		return "", textErr
	}
	defer C.free(unsafe.Pointer(cRegister))
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qblox_join_bits(cResults, cRegister, json)
	})
}

// SpiRack is an open handle. It is not safe for use by several goroutines at once.
type SpiRack struct {
	handle *C.RfqSpiRack
}

func SpiRackConnect(port string, timeoutMs uint32) (*SpiRack, error) {
	cPort, textErr := newText("port", port)
	if textErr != nil {
		return nil, textErr
	}
	defer C.free(unsafe.Pointer(cPort))
	rack := &SpiRack{}
	err := call(func() C.RfqStatus {
		return C.rfq_spi_rack_connect(cPort, C.uint32_t(timeoutMs), &rack.handle)
	})
	if err != nil {
		return nil, err
	}
	return rack, nil
}

// Close frees the handle. Closing twice does nothing.
func (r *SpiRack) Close() {
	C.rfq_spi_rack_close(r.handle)
	r.handle = nil
}

func (r *SpiRack) GetFirmwareVersion() (string, error) {
	return callForJSON(func(text **C.char) C.RfqStatus {
		return C.rfq_spi_rack_get_firmware_version(r.handle, text)
	})
}

func (r *SpiRack) GetTemperature() (float64, error) {
	var temperature C.double
	err := call(func() C.RfqStatus { return C.rfq_spi_rack_get_temperature(r.handle, &temperature) })
	return float64(temperature), err
}

func (r *SpiRack) GetBatteryVoltages() (float64, float64, error) {
	var positive, negative C.double
	err := call(func() C.RfqStatus {
		return C.rfq_spi_rack_get_battery_voltages(r.handle, &positive, &negative)
	})
	return float64(positive), float64(negative), err
}

func (r *SpiRack) AddSpiModule(address uint8, moduleType string) error {
	cType, textErr := newText("moduleType", moduleType)
	if textErr != nil {
		return textErr
	}
	defer C.free(unsafe.Pointer(cType))
	return call(func() C.RfqStatus {
		return C.rfq_spi_rack_add_spi_module(r.handle, C.uint8_t(address), cType)
	})
}

func (r *SpiRack) GetModules() (string, error) {
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_spi_rack_get_modules(r.handle, json)
	})
}

func (r *SpiRack) SetCurrent(module, dac uint8, current float64) error {
	return call(func() C.RfqStatus {
		return C.rfq_spi_rack_set_current(r.handle, C.uint8_t(module), C.uint8_t(dac), C.double(current))
	})
}

func (r *SpiRack) GetCurrent(module, dac uint8) (float64, error) {
	var current C.double
	err := call(func() C.RfqStatus {
		return C.rfq_spi_rack_get_current(r.handle, C.uint8_t(module), C.uint8_t(dac), &current)
	})
	return float64(current), err
}

func (r *SpiRack) SetVoltage(module, dac uint8, voltage float64) error {
	return call(func() C.RfqStatus {
		return C.rfq_spi_rack_set_voltage(r.handle, C.uint8_t(module), C.uint8_t(dac), C.double(voltage))
	})
}

func (r *SpiRack) GetVoltage(module, dac uint8) (float64, error) {
	var voltage C.double
	err := call(func() C.RfqStatus {
		return C.rfq_spi_rack_get_voltage(r.handle, C.uint8_t(module), C.uint8_t(dac), &voltage)
	})
	return float64(voltage), err
}

func (r *SpiRack) SetSpan(module, dac uint8, span string) error {
	cSpan, textErr := newText("span", span)
	if textErr != nil {
		return textErr
	}
	defer C.free(unsafe.Pointer(cSpan))
	return call(func() C.RfqStatus {
		return C.rfq_spi_rack_set_span(r.handle, C.uint8_t(module), C.uint8_t(dac), cSpan)
	})
}

func (r *SpiRack) GetSpan(module, dac uint8) (string, error) {
	return callForJSON(func(text **C.char) C.RfqStatus {
		return C.rfq_spi_rack_get_span(r.handle, C.uint8_t(module), C.uint8_t(dac), text)
	})
}

func (r *SpiRack) GetStepsize(module, dac uint8) (float64, error) {
	var stepsize C.double
	err := call(func() C.RfqStatus {
		return C.rfq_spi_rack_get_stepsize(r.handle, C.uint8_t(module), C.uint8_t(dac), &stepsize)
	})
	return float64(stepsize), err
}

func (r *SpiRack) SetRamp(module, dac uint8, rate, maxStep float64) error {
	return call(func() C.RfqStatus {
		return C.rfq_spi_rack_set_ramp(
			r.handle, C.uint8_t(module), C.uint8_t(dac), C.double(rate), C.double(maxStep),
		)
	})
}

func (r *SpiRack) ClearRamp(module, dac uint8) error {
	return call(func() C.RfqStatus {
		return C.rfq_spi_rack_clear_ramp(r.handle, C.uint8_t(module), C.uint8_t(dac))
	})
}

func (r *SpiRack) GetRamp(module, dac uint8) (float64, float64, error) {
	var rate, maxStep C.double
	err := call(func() C.RfqStatus {
		return C.rfq_spi_rack_get_ramp(r.handle, C.uint8_t(module), C.uint8_t(dac), &rate, &maxStep)
	})
	return float64(rate), float64(maxStep), err
}

func (r *SpiRack) SetDacsZero() error {
	return call(func() C.RfqStatus { return C.rfq_spi_rack_set_dacs_zero(r.handle) })
}

// GetRampControl is called while nothing else uses the rack.
func (r *SpiRack) GetRampControl() (*RampControl, error) {
	control := &RampControl{}
	err := call(func() C.RfqStatus {
		return C.rfq_spi_rack_get_ramp_control(r.handle, &control.handle)
	})
	if err != nil {
		return nil, err
	}
	return control, nil
}

// RampControl stops the ramps of a rack. It is safe for use by several goroutines at once,
// but for Free, which nothing else may run beside.
type RampControl struct {
	handle *C.RfqRampControl
}

func (c *RampControl) Stop() error {
	return call(func() C.RfqStatus { return C.rfq_ramp_control_stop(c.handle) })
}

func (c *RampControl) IsRamping() (bool, error) {
	var isRamping C.bool
	err := call(func() C.RfqStatus { return C.rfq_ramp_control_is_ramping(c.handle, &isRamping) })
	return bool(isRamping), err
}

// Free frees the handle. Freeing twice does nothing.
func (c *RampControl) Free() {
	C.rfq_ramp_control_free(c.handle)
	c.handle = nil
}

// callForJSON runs a call that returns a string, and frees the library's copy of it.
func callForJSON(action func(json **C.char) C.RfqStatus) (string, error) {
	var json *C.char
	if err := call(func() C.RfqStatus { return action(&json) }); err != nil {
		return "", err
	}
	defer C.rfq_free_string(json)
	return C.GoString(json), nil
}

// call runs a call and turns a failing status into an error.
func call(action func() C.RfqStatus) error {
	// The message of a failure is kept per thread, and a goroutine may change threads
	// between two calls into C.
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()

	status := action()
	if status == C.RFQ_OK {
		return nil
	}
	return &rfqontrol.Error{
		Kind:    rfqontrol.ErrorKind(status),
		Message: C.GoString(C.rfq_last_error_message()),
		Line:    int(C.rfq_last_error_line()),
		Column:  int(C.rfq_last_error_column()),
	}
}

func (c *QbloxCluster) SetReferenceSource(isInternal bool) error {
	return call(func() C.RfqStatus {
		return C.rfq_qblox_set_reference_source(c.handle, C.bool(isInternal))
	})
}

func (c *QbloxCluster) SetModuleParameter(slot uint32, parameter string, index uint32, value float64) error {
	cParameter, textErr := newText("parameter", parameter)
	if textErr != nil {
		return textErr
	}
	defer C.free(unsafe.Pointer(cParameter))
	return call(func() C.RfqStatus {
		return C.rfq_qblox_set_module_parameter(
			c.handle, C.uint32_t(slot), cParameter, C.uint32_t(index), C.double(value),
		)
	})
}

func (c *QbloxCluster) GetModuleParameter(slot uint32, parameter string, index uint32) (float64, error) {
	cParameter, textErr := newText("parameter", parameter)
	if textErr != nil {
		return 0, textErr
	}
	defer C.free(unsafe.Pointer(cParameter))
	var value C.double
	err := call(func() C.RfqStatus {
		return C.rfq_qblox_get_module_parameter(
			c.handle, C.uint32_t(slot), cParameter, C.uint32_t(index), &value,
		)
	})
	return float64(value), err
}

func (c *QbloxCluster) GetSequencerConfig(slot, sequencer uint32) (string, error) {
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qblox_get_sequencer_config(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), json)
	})
}

func (c *QbloxCluster) UpdateSequencerConfig(slot, sequencer uint32, changesJSON string) error {
	cChanges, textErr := newText("changesJSON", changesJSON)
	if textErr != nil {
		return textErr
	}
	defer C.free(unsafe.Pointer(cChanges))
	return call(func() C.RfqStatus {
		return C.rfq_qblox_update_sequencer_config(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), cChanges)
	})
}

func (c *QbloxCluster) GetChannelMap(slot, sequencer uint32) (string, error) {
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qblox_get_channel_map(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), json)
	})
}

func (c *QbloxCluster) SetChannelMap(slot, sequencer uint32, mapJSON string) error {
	cMap, textErr := newText("mapJSON", mapJSON)
	if textErr != nil {
		return textErr
	}
	defer C.free(unsafe.Pointer(cMap))
	return call(func() C.RfqStatus {
		return C.rfq_qblox_set_channel_map(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), cMap)
	})
}

func (c *QbloxCluster) GetAcquisitionChannelMap(slot, sequencer uint32) (string, error) {
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qblox_get_acquisition_channel_map(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), json)
	})
}

func (c *QbloxCluster) SetAcquisitionChannelMap(slot, sequencer uint32, mapJSON string) error {
	cMap, textErr := newText("mapJSON", mapJSON)
	if textErr != nil {
		return textErr
	}
	defer C.free(unsafe.Pointer(cMap))
	return call(func() C.RfqStatus {
		return C.rfq_qblox_set_acquisition_channel_map(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), cMap)
	})
}

func (c *QbloxCluster) GetScopeConfig(slot uint32) (string, error) {
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qblox_get_scope_config(c.handle, C.uint32_t(slot), json)
	})
}

func (c *QbloxCluster) GetIOChannelConfig(slot, channel uint32) (string, error) {
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qblox_get_io_channel_config(c.handle, C.uint32_t(slot), C.uint32_t(channel), json)
	})
}

func (c *QbloxCluster) UpdateIOChannelConfig(slot, channel uint32, changesJSON string) error {
	cChanges, textErr := newText("changesJSON", changesJSON)
	if textErr != nil {
		return textErr
	}
	defer C.free(unsafe.Pointer(cChanges))
	return call(func() C.RfqStatus {
		return C.rfq_qblox_update_io_channel_config(c.handle, C.uint32_t(slot), C.uint32_t(channel), cChanges)
	})
}

func (c *QbloxCluster) GetIOChannelScopeData(slot, channel uint32) (string, error) {
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qblox_get_io_channel_scope_data(c.handle, C.uint32_t(slot), C.uint32_t(channel), json)
	})
}

func (c *QbloxCluster) UpdateScopeConfig(slot uint32, changesJSON string) error {
	cChanges, textErr := newText("changesJSON", changesJSON)
	if textErr != nil {
		return textErr
	}
	defer C.free(unsafe.Pointer(cChanges))
	return call(func() C.RfqStatus {
		return C.rfq_qblox_update_scope_config(c.handle, C.uint32_t(slot), cChanges)
	})
}

// newText copies text for C, refusing a zero byte, where C would end it early.
func newText(name, text string) (*C.char, error) {
	if strings.ContainsRune(text, 0) {
		return nil, &rfqontrol.Error{
			Kind:    rfqontrol.InvalidInput,
			Message: fmt.Sprintf("'%s' holds a zero byte", name),
		}
	}
	return C.CString(text), nil
}
