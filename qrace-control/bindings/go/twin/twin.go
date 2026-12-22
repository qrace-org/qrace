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

// Package twin starts the twin of rfqontrol: a chip behind an emulated cluster and SPI racks,
// which a test connects to as to real instruments.
//
// It links the shared library of the twin's C ABI; build it first:
// cargo build --release -p rfqontrol-twin-ffi
package twin

/*
#cgo CFLAGS: -I${SRCDIR}/../../../crates/rfqontrol-twin-ffi/include
#cgo LDFLAGS: -L${SRCDIR}/../../../target/release -lrfqontrol_twin_ffi -Wl,-rpath,${SRCDIR}/../../../target/release
#include <stdlib.h>
#include "rfqontrol_twin.h"
*/
import "C"

import (
	"runtime"
	"strings"
	"sync"
	"unsafe"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/input"
)

// Options says how a twin is started. Every field may be left at its zero value.
type Options struct {
	// Cluster is the name the wiring gives the cluster; "cluster" by default.
	Cluster string
	// Port is the cluster's local port; 0 picks a free one.
	Port uint16
	// Seed is what the noise starts from, in place of the chip's NoiseSeed.
	Seed *uint64
	// Modules gives a module type by slot. Each other slot the wiring names gets the module it
	// needs.
	Modules map[uint32]ModuleType
	// IDN is the answer to *IDN?.
	IDN string
}

// Addresses are where a twin's instruments listen.
type Addresses struct {
	// Cluster is HOST:PORT, which qblox.Connect takes.
	Cluster string `json:"cluster"`
	// Racks are by name, each socket://HOST:PORT, which spirack.Connect takes.
	Racks map[string]string `json:"racks"`
}

// Twin is a running twin. Its methods are safe for use by several goroutines at once.
type Twin struct {
	mutex   sync.Mutex
	handle  *C.RfqTwin
	cleanup runtime.Cleanup
}

// Start starts a twin of a chip and the wiring of the instruments to it, on free local ports.
// It refuses a chip or a wiring that Validate refuses, and one that do not fit each other.
func Start(chip Chip, wiring Wiring, settings Options) (*Twin, error) {
	cChip, err := newChip(chip)
	if err != nil {
		return nil, err
	}
	defer C.rfq_twin_chip_free(cChip)
	cWiring, err := newWiring(wiring)
	if err != nil {
		return nil, err
	}
	defer C.rfq_twin_wiring_free(cWiring)
	options, err := newOptions(settings)
	if err != nil {
		return nil, err
	}
	defer options.free()

	var handle *C.RfqTwin
	err = call(func() C.RfqTwinStatus { return C.rfq_twin_start(cChip, cWiring, options.options, &handle) })
	if err != nil {
		return nil, err
	}
	started := &Twin{handle: handle}
	started.cleanup = runtime.AddCleanup(started, func(handle *C.RfqTwin) { C.rfq_twin_stop(handle) }, handle)
	return started, nil
}

// cOptions are options in C memory, as the library takes them: a C struct may not point to Go
// memory.
type cOptions struct {
	options *C.RfqTwinOptions
	frees   []unsafe.Pointer
}

func newOptions(settings Options) (*cOptions, error) {
	types := map[ModuleType]C.RfqTwinModuleType{
		QCM: C.RFQ_TWIN_QCM, QCMRF: C.RFQ_TWIN_QCM_RF, QRM: C.RFQ_TWIN_QRM, QRMRF: C.RFQ_TWIN_QRM_RF, QTM: C.RFQ_TWIN_QTM,
	}
	made := &cOptions{}
	allocate := func(size C.size_t) unsafe.Pointer {
		memory := C.calloc(1, size)
		made.frees = append(made.frees, memory)
		return memory
	}
	made.options = (*C.RfqTwinOptions)(allocate(C.sizeof_RfqTwinOptions))
	made.options.port = C.uint16_t(settings.Port)
	if settings.Seed != nil {
		made.options.seed = (*C.uint64_t)(allocate(C.sizeof_uint64_t))
		*made.options.seed = C.uint64_t(*settings.Seed)
	}
	if len(settings.Modules) > 0 {
		modules := unsafe.Slice(
			(*C.RfqTwinModule)(allocate(C.size_t(len(settings.Modules))*C.sizeof_RfqTwinModule)),
			len(settings.Modules),
		)
		index := 0
		for slot, name := range settings.Modules {
			moduleType, ok := types[name]
			if !ok {
				made.free()
				return nil, input.Invalid("the module %q of slot %d is not one of qcm, qcm-rf, qrm, qrm-rf and qtm", name, slot)
			}
			modules[index] = C.RfqTwinModule{slot: C.uint32_t(slot), module_type: uint32(moduleType)}
			index++
		}
		made.options.modules = &modules[0]
		made.options.module_count = C.size_t(len(modules))
	}
	for _, text := range []struct {
		name, value string
		target      **C.char
	}{{"cluster", settings.Cluster, &made.options.cluster}, {"idn", settings.IDN, &made.options.idn}} {
		if text.value == "" {
			continue
		}
		cText, err := newText(text.name, text.value)
		if err != nil {
			made.free()
			return nil, err
		}
		made.frees = append(made.frees, unsafe.Pointer(cText))
		*text.target = cText
	}
	return made, nil
}

func (o *cOptions) free() {
	for _, memory := range o.frees {
		C.free(memory)
	}
}

// Addresses returns where its instruments listen.
func (t *Twin) Addresses() (Addresses, error) {
	t.mutex.Lock()
	defer t.mutex.Unlock()
	if t.handle == nil {
		return Addresses{}, input.Invalid("the twin is stopped")
	}
	return parse[Addresses](getText(func(json **C.char) C.RfqTwinStatus {
		return C.rfq_twin_get_addresses(t.handle, json)
	}))
}

// Stop stops its instruments. Stopping twice, or a nil twin, does nothing. A twin that is not
// stopped is stopped once nothing refers to it.
func (t *Twin) Stop() {
	if t == nil {
		return
	}
	t.mutex.Lock()
	defer t.mutex.Unlock()
	if t.handle != nil {
		t.cleanup.Stop()
		C.rfq_twin_stop(t.handle)
		t.handle = nil
	}
}

// call runs a function of the C ABI and turns its failure into an *rfqontrol.Error.
func call(action func() C.RfqTwinStatus) error {
	// The message of a failure is kept per thread, and a goroutine may change threads
	// between two calls into C.
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()

	status := action()
	if status == C.RFQ_TWIN_OK {
		return nil
	}
	kind := rfqontrol.Internal
	switch status {
	case C.RFQ_TWIN_INVALID_INPUT:
		kind = rfqontrol.InvalidInput
	case C.RFQ_TWIN_LISTEN_ERROR:
		kind = rfqontrol.Connection
	}
	return &rfqontrol.Error{Kind: kind, Message: C.GoString(C.rfq_twin_last_error_message())}
}

// newText copies text for C, refusing a zero byte, where C would end it early.
func newText(name, text string) (*C.char, error) {
	if strings.ContainsRune(text, 0) {
		return nil, input.Invalid("'%s' holds a zero byte", name)
	}
	return C.CString(text), nil
}
