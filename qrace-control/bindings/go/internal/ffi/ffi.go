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
	cAddress := C.CString(address)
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
	cSequence := C.CString(sequenceJSON)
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

func QasmParse(program string) (string, error) {
	cProgram := C.CString(program)
	defer C.free(unsafe.Pointer(cProgram))
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qasm_parse(cProgram, json)
	})
}

func ConvertToSchedule(program string) (string, error) {
	cProgram := C.CString(program)
	defer C.free(unsafe.Pointer(cProgram))
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_convert_to_schedule(cProgram, json)
	})
}

func Compile(program, deviceConfig, hardwareConfig string, repetitions uint32) (string, error) {
	cProgram := C.CString(program)
	defer C.free(unsafe.Pointer(cProgram))
	cDevice := C.CString(deviceConfig)
	defer C.free(unsafe.Pointer(cDevice))
	cHardware := C.CString(hardwareConfig)
	defer C.free(unsafe.Pointer(cHardware))
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_compile(cProgram, cDevice, cHardware, C.uint32_t(repetitions), json)
	})
}

func QbloxCompile(scheduleJSON, hardwareConfig string) (string, error) {
	cSchedule := C.CString(scheduleJSON)
	defer C.free(unsafe.Pointer(cSchedule))
	cConfig := C.CString(hardwareConfig)
	defer C.free(unsafe.Pointer(cConfig))
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qblox_compile(cSchedule, cConfig, json)
	})
}

func CompileToDevice(scheduleJSON, deviceConfig string) (string, error) {
	cSchedule := C.CString(scheduleJSON)
	defer C.free(unsafe.Pointer(cSchedule))
	cDevice := C.CString(deviceConfig)
	defer C.free(unsafe.Pointer(cDevice))
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_compile_to_device(cSchedule, cDevice, json)
	})
}

func (c *QbloxCluster) Prepare(instructionsJSON string) error {
	cInstructions := C.CString(instructionsJSON)
	defer C.free(unsafe.Pointer(cInstructions))
	return call(func() C.RfqStatus { return C.rfq_qblox_prepare(c.handle, cInstructions) })
}

func (c *QbloxCluster) Start(instructionsJSON string) error {
	cInstructions := C.CString(instructionsJSON)
	defer C.free(unsafe.Pointer(cInstructions))
	return call(func() C.RfqStatus { return C.rfq_qblox_start(c.handle, cInstructions) })
}

func (c *QbloxCluster) WaitDone(instructionsJSON string, timeoutMs uint32) error {
	cInstructions := C.CString(instructionsJSON)
	defer C.free(unsafe.Pointer(cInstructions))
	return call(func() C.RfqStatus {
		return C.rfq_qblox_wait_done(c.handle, cInstructions, C.uint32_t(timeoutMs))
	})
}

func (c *QbloxCluster) GetResults(instructionsJSON string) (string, error) {
	cInstructions := C.CString(instructionsJSON)
	defer C.free(unsafe.Pointer(cInstructions))
	return callForJSON(func(json **C.char) C.RfqStatus {
		return C.rfq_qblox_get_results(c.handle, cInstructions, json)
	})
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
	}
}
