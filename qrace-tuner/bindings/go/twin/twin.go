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

// Package twin starts rfqontrol's twin: a chip behind an emulated cluster and SPI racks, which a
// tuner session connects to as to real instruments. It uses the shared library that the tuner
// package links, built with its twin feature:
//
//	cargo build --release -p rfqontrol-tuner-ffi --features twin
//
// A chip and its wiring are read and checked by the library where they are made. rfqontrol's own
// twin.Chip and twin.Wiring marshal to the JSON that NewChip and NewWiring take.
package twin

/*
#cgo CFLAGS: -I${SRCDIR}/../../../crates/rfqontrol-tuner-ffi/include -DRFQ_TUNER_TWIN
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
	"sync"
	"unsafe"

	tuner "github.com/chalmersnextlabs/rfqontrol-tuner/bindings/go"
)

// ModuleType is the type of a module of the twin's cluster.
type ModuleType string

// The types of module.
const (
	QCM   ModuleType = "qcm"
	QCMRF ModuleType = "qcm-rf"
	QRM   ModuleType = "qrm"
	QRMRF ModuleType = "qrm-rf"
	QTM   ModuleType = "qtm"
)

var moduleTypes = map[ModuleType]C.RfqTunerModuleType{
	QCM: C.RFQ_TUNER_QCM, QCMRF: C.RFQ_TUNER_QCM_RF, QRM: C.RFQ_TUNER_QRM, QRMRF: C.RFQ_TUNER_QRM_RF, QTM: C.RFQ_TUNER_QTM,
}

// Options say how a twin is started. Every field may be left at its zero value.
type Options struct {
	// Cluster is the name the wiring gives the cluster; "cluster" by default.
	Cluster string
	// Port is the cluster's local port; 0 picks a free one.
	Port uint16
	// Seed is what the noise starts from, in place of the chip's noise_seed.
	Seed *uint64
	// Modules gives a module type by slot. Each other slot the wiring names gets the module it
	// needs.
	Modules map[uint32]ModuleType
	// IDN is the answer to *IDN?.
	IDN string
}

// Addresses are where a twin's instruments listen.
type Addresses struct {
	// Cluster is HOST:PORT, for a session's Config.Clusters.
	Cluster string
	// Racks are by name, each socket://HOST:PORT, for a session's Config.SPIPort.
	Racks map[string]string
}

// Chip is the chip of a twin, read and checked by the library. It cannot change; the zero value
// holds none, and Start refuses it.
type Chip struct{ handle *chipHandle }

type chipHandle struct{ pointer *C.RfqTunerTwinChip }

// Wiring is how a twin's instruments are wired to its chip, read and checked as Chip is.
type Wiring struct{ handle *wiringHandle }

type wiringHandle struct{ pointer *C.RfqTunerTwinWiring }

// ParseChip reads the text of a chip, JSON, YAML or TOML.
func ParseChip(text string, format tuner.Format) (Chip, error) {
	var pointer *C.RfqTunerTwinChip
	err := parse(text, format, "chip", func(text *C.char, format C.RfqFormat) C.RfqTunerStatus {
		return C.rfq_tuner_twin_chip_read(text, format, &pointer)
	})
	if err != nil {
		return Chip{}, err
	}
	h := &chipHandle{pointer}
	runtime.AddCleanup(h, func(pointer *C.RfqTunerTwinChip) { C.rfq_tuner_twin_chip_free(pointer) }, pointer)
	return Chip{h}, nil
}

// ReadChip reads a chip from a file ending in .json, .yaml, .yml or .toml.
func ReadChip(path string) (Chip, error) {
	text, format, err := readFile(path)
	if err != nil {
		return Chip{}, err
	}
	return ParseChip(text, format)
}

// NewChip makes a chip of rfqontrol's own, such as its Go module's twin.Chip, which the
// library reads and checks again.
func NewChip(chip json.Marshaler) (Chip, error) {
	text, err := marshal(chip, "chip")
	if err != nil {
		return Chip{}, err
	}
	return ParseChip(text, tuner.JSON)
}

// ParseWiring reads the text of a wiring, JSON, YAML or TOML.
func ParseWiring(text string, format tuner.Format) (Wiring, error) {
	var pointer *C.RfqTunerTwinWiring
	err := parse(text, format, "wiring", func(text *C.char, format C.RfqFormat) C.RfqTunerStatus {
		return C.rfq_tuner_twin_wiring_read(text, format, &pointer)
	})
	if err != nil {
		return Wiring{}, err
	}
	h := &wiringHandle{pointer}
	runtime.AddCleanup(h, func(pointer *C.RfqTunerTwinWiring) { C.rfq_tuner_twin_wiring_free(pointer) }, pointer)
	return Wiring{h}, nil
}

// ReadWiring reads a wiring from a file ending in .json, .yaml, .yml or .toml.
func ReadWiring(path string) (Wiring, error) {
	text, format, err := readFile(path)
	if err != nil {
		return Wiring{}, err
	}
	return ParseWiring(text, format)
}

// NewWiring makes a wiring of rfqontrol's own, such as its Go module's twin.Wiring, which the
// library reads and checks again.
func NewWiring(wiring json.Marshaler) (Wiring, error) {
	text, err := marshal(wiring, "wiring")
	if err != nil {
		return Wiring{}, err
	}
	return ParseWiring(text, tuner.JSON)
}

// Twin is a running twin. Its methods are safe for use by several goroutines at once.
type Twin struct {
	mutex  sync.Mutex
	handle *C.RfqTunerTwin
}

// Start starts a twin of a chip and the wiring of the instruments to it, on free local ports.
func Start(chip Chip, wiring Wiring, options Options) (*Twin, error) {
	if chip.handle == nil || wiring.handle == nil {
		return nil, invalid("the zero Chip or Wiring holds none: make one with Parse, Read or New")
	}
	defer runtime.KeepAlive(chip.handle)
	defer runtime.KeepAlive(wiring.handle)
	var pointers []unsafe.Pointer
	defer func() {
		for _, pointer := range pointers {
			C.free(pointer)
		}
	}()
	allocate := func(size uintptr) unsafe.Pointer {
		pointer := C.calloc(1, C.size_t(max(size, 1)))
		pointers = append(pointers, pointer)
		return pointer
	}
	text := func(text, name string) (*C.char, error) {
		if text == "" {
			return nil, nil
		}
		if strings.ContainsRune(text, 0) {
			return nil, invalid("the %s holds a zero byte", name)
		}
		converted := C.CString(text)
		pointers = append(pointers, unsafe.Pointer(converted))
		return converted, nil
	}
	cOptions := (*C.RfqTunerTwinOptions)(allocate(unsafe.Sizeof(C.RfqTunerTwinOptions{})))
	var err error
	if cOptions.cluster, err = text(options.Cluster, "cluster"); err != nil {
		return nil, err
	}
	if cOptions.idn, err = text(options.IDN, "IDN"); err != nil {
		return nil, err
	}
	cOptions.port = C.uint16_t(options.Port)
	if options.Seed != nil {
		seed := (*C.uint64_t)(allocate(unsafe.Sizeof(C.uint64_t(0))))
		*seed = C.uint64_t(*options.Seed)
		cOptions.seed = seed
	}
	if len(options.Modules) > 0 {
		modules := unsafe.Slice((*C.RfqTunerModule)(allocate(uintptr(len(options.Modules))*unsafe.Sizeof(C.RfqTunerModule{}))), len(options.Modules))
		i := 0
		for slot, moduleType := range options.Modules {
			cType, ok := moduleTypes[moduleType]
			if !ok {
				return nil, invalid("the module of slot %d is %q, none of qcm, qcm-rf, qrm, qrm-rf and qtm", slot, string(moduleType))
			}
			modules[i] = C.RfqTunerModule{slot: C.uint32_t(slot), module_type: uint32(cType)}
			i++
		}
		cOptions.modules, cOptions.module_count = &modules[0], C.size_t(len(modules))
	}

	var handle *C.RfqTunerTwin
	err = call(func() C.RfqTunerStatus {
		return C.rfq_tuner_twin_start(chip.handle.pointer, wiring.handle.pointer, cOptions, &handle)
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
	if t == nil {
		return Addresses{}, invalid("the twin is nil")
	}
	t.mutex.Lock()
	defer t.mutex.Unlock()
	if t.handle == nil {
		return Addresses{}, invalid("the twin is stopped")
	}
	var cluster *C.char
	var count C.size_t
	err := call(func() C.RfqTunerStatus { return C.rfq_tuner_twin_get_cluster_address(t.handle, &cluster) })
	if err == nil {
		err = call(func() C.RfqTunerStatus { return C.rfq_tuner_twin_get_rack_count(t.handle, &count) })
	}
	if err != nil {
		return Addresses{}, err
	}
	addresses := Addresses{Cluster: C.GoString(cluster), Racks: make(map[string]string, int(count))}
	for i := C.size_t(0); i < count; i++ {
		var rack C.RfqTunerRack
		if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_twin_get_rack(t.handle, i, &rack) }); err != nil {
			return Addresses{}, err
		}
		addresses.Racks[C.GoString(rack.name)] = C.GoString(rack.port)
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
		C.rfq_tuner_twin_stop(t.handle)
		t.handle = nil
	}
}

// parse has the library read the text of a chip or a wiring.
func parse(text string, format tuner.Format, name string, read func(*C.char, C.RfqFormat) C.RfqTunerStatus) error {
	formats := map[tuner.Format]C.RfqFormat{tuner.JSON: C.RFQ_FORMAT_JSON, tuner.YAML: C.RFQ_FORMAT_YAML, tuner.TOML: C.RFQ_FORMAT_TOML}
	cFormat, ok := formats[format]
	if !ok {
		return invalid("the format is %d, and must be tuner.JSON, YAML or TOML", int(format))
	}
	if strings.ContainsRune(text, 0) {
		return invalid("the %s holds a zero byte", name)
	}
	cText := C.CString(text)
	defer C.free(unsafe.Pointer(cText))
	return call(func() C.RfqTunerStatus { return read(cText, cFormat) })
}

func readFile(path string) (string, tuner.Format, error) {
	formats := map[string]tuner.Format{".json": tuner.JSON, ".yaml": tuner.YAML, ".yml": tuner.YAML, ".toml": tuner.TOML}
	format, ok := formats[strings.ToLower(filepath.Ext(path))]
	if !ok {
		return "", 0, invalid("%s: %q is none of .json, .yaml, .yml and .toml", path, filepath.Ext(path))
	}
	text, err := os.ReadFile(path)
	if err != nil {
		return "", 0, &tuner.Error{Kind: tuner.IO, Message: fmt.Sprintf("io error: %v", err)}
	}
	return string(text), format, nil
}

func marshal(value json.Marshaler, name string) (string, error) {
	text, err := json.Marshal(value)
	if err != nil {
		return "", invalid("the %s cannot be written as JSON: %v", name, err)
	}
	return string(text), nil
}

func invalid(format string, arguments ...any) error {
	return &tuner.Error{Kind: tuner.InvalidInput, Message: "invalid input: " + fmt.Sprintf(format, arguments...)}
}

// call runs a function of the C ABI and turns its failure into a *tuner.Error.
func call(action func() C.RfqTunerStatus) error {
	// The message of a failure is kept per thread, and a goroutine may change threads between
	// two calls into C.
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()

	status := action()
	if status == C.RFQ_TUNER_OK {
		return nil
	}
	kind := tuner.ErrorKind(status)
	if kind < tuner.Connection || kind > tuner.AnalysisFailed {
		kind = tuner.Internal
	}
	return &tuner.Error{Kind: kind, Message: C.GoString(C.rfq_tuner_last_error_message())}
}
