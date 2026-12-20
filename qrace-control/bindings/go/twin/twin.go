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
	"encoding/json"
	"fmt"
	"runtime"
	"strings"
	"sync"
	"unsafe"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
)

// Options says how a twin is started. Every field may be left at its zero value.
type Options struct {
	// Format of the chip and the wiring: "json", "yaml" or "toml", the default.
	Format string `json:"format,omitempty"`
	// Cluster is the name the wiring gives the cluster; "cluster" by default.
	Cluster string `json:"cluster,omitempty"`
	// Port is the cluster's local port; 0 picks a free one.
	Port uint16 `json:"port,omitempty"`
	// Seed is what the noise starts from, in place of the chip's noise_seed.
	Seed *uint64 `json:"seed,omitempty"`
	// Modules gives a module type ("qcm", "qcm-rf", "qrm", "qrm-rf" or "qtm") by slot. Each
	// other slot the wiring names gets the module it needs.
	Modules map[uint32]string `json:"modules,omitempty"`
	// IDN is the answer to *IDN?.
	IDN string `json:"idn,omitempty"`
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
	mutex  sync.Mutex
	handle *C.RfqTwin
}

// Start starts a twin on free local ports from the text of its chip and its wiring.
func Start(chip, wiring string, options Options) (*Twin, error) {
	encoded, err := json.Marshal(options)
	if err != nil {
		return nil, &rfqontrol.Error{Kind: rfqontrol.InvalidInput, Message: err.Error()}
	}
	for name, text := range map[string]string{"chip": chip, "wiring": wiring} {
		if strings.ContainsRune(text, 0) {
			return nil, &rfqontrol.Error{
				Kind:    rfqontrol.InvalidInput,
				Message: fmt.Sprintf("'%s' holds a zero byte", name),
			}
		}
	}
	cChip := C.CString(chip)
	defer C.free(unsafe.Pointer(cChip))
	cWiring := C.CString(wiring)
	defer C.free(unsafe.Pointer(cWiring))
	cOptions := C.CString(string(encoded))
	defer C.free(unsafe.Pointer(cOptions))

	var handle *C.RfqTwin
	err = call(func() C.RfqTwinStatus {
		return C.rfq_twin_start(cChip, cWiring, cOptions, &handle)
	})
	if err != nil {
		return nil, err
	}
	started := &Twin{handle: handle}
	runtime.SetFinalizer(started, (*Twin).Stop)
	return started, nil
}

// Addresses returns where its instruments listen.
func (t *Twin) Addresses() (Addresses, error) {
	t.mutex.Lock()
	defer t.mutex.Unlock()
	var addresses Addresses
	if t.handle == nil {
		return addresses, &rfqontrol.Error{Kind: rfqontrol.InvalidInput, Message: "the twin is stopped"}
	}
	var text *C.char
	err := call(func() C.RfqTwinStatus { return C.rfq_twin_get_addresses(t.handle, &text) })
	if err != nil {
		return addresses, err
	}
	defer C.rfq_twin_free_string(text)
	if err := json.Unmarshal([]byte(C.GoString(text)), &addresses); err != nil {
		return addresses, &rfqontrol.Error{Kind: rfqontrol.Internal, Message: err.Error()}
	}
	return addresses, nil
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
