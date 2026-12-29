// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

// Package twin starts qrace-control's twin: a chip behind an emulated cluster and SPI racks, which a
// tuner session connects to as to real instruments. It uses the shared library that the tuner
// package links, built with its twin feature:
//
//	cargo build --release -p qrace-tuner-ffi --features twin
//
// A chip and its wiring are read and checked by the library where they are made. qrace-control's own
// twin.Chip and twin.Wiring marshal to the JSON that NewChip and NewWiring take.
package twin

/*
#cgo CFLAGS: -I${SRCDIR}/../../../crates/interface/c/include -DQRACE_TUNER_TWIN
#include <stdlib.h>
#include "qrace_tuner.h"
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

	tuner "github.com/qrace-org/qrace/qrace-tuner/bindings/go"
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

// moduleTypes are the types of module as the library names them.
var moduleTypes = map[ModuleType]C.QraceTunerModuleType{
	QCM: C.QRACE_TUNER_QCM, QCMRF: C.QRACE_TUNER_QCM_RF, QRM: C.QRACE_TUNER_QRM, QRMRF: C.QRACE_TUNER_QRM_RF, QTM: C.QRACE_TUNER_QTM,
}

// cFormats are the formats as the library names them.
var cFormats = map[tuner.Format]C.QraceControlFormat{tuner.JSON: C.QRACE_CONTROL_FORMAT_JSON, tuner.YAML: C.QRACE_CONTROL_FORMAT_YAML, tuner.TOML: C.QRACE_CONTROL_FORMAT_TOML}

// extensionFormats are the formats of files by their extensions.
var extensionFormats = map[string]tuner.Format{".json": tuner.JSON, ".yaml": tuner.YAML, ".yml": tuner.YAML, ".toml": tuner.TOML}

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

// chipHandle is the library's chip, shared by the copies of a Chip and freed with the last.
type chipHandle struct{ pointer *C.QraceTunerTwinChip }

// Wiring is how a twin's instruments are wired to its chip, read and checked as Chip is.
type Wiring struct{ handle *wiringHandle }

// wiringHandle is the library's wiring, shared as a chipHandle is.
type wiringHandle struct{ pointer *C.QraceTunerTwinWiring }

// ParseChip reads the text of a chip, JSON, YAML or TOML.
func ParseChip(text string, format tuner.Format) (Chip, error) {
	cText, cFormat, err := toCText(text, format, "chip")
	if err != nil {
		return Chip{}, err
	}
	defer C.free(unsafe.Pointer(cText))
	var pointer *C.QraceTunerTwinChip
	if err := call(func() C.QraceTunerStatus { return C.qrace_tuner_twin_chip_read(cText, cFormat, &pointer) }); err != nil {
		return Chip{}, err
	}
	h := &chipHandle{pointer}
	runtime.AddCleanup(h, func(pointer *C.QraceTunerTwinChip) { C.qrace_tuner_twin_chip_free(pointer) }, pointer)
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

// NewChip makes a chip of qrace-control's own, such as its Go module's twin.Chip, which the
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
	cText, cFormat, err := toCText(text, format, "wiring")
	if err != nil {
		return Wiring{}, err
	}
	defer C.free(unsafe.Pointer(cText))
	var pointer *C.QraceTunerTwinWiring
	if err := call(func() C.QraceTunerStatus { return C.qrace_tuner_twin_wiring_read(cText, cFormat, &pointer) }); err != nil {
		return Wiring{}, err
	}
	h := &wiringHandle{pointer}
	runtime.AddCleanup(h, func(pointer *C.QraceTunerTwinWiring) { C.qrace_tuner_twin_wiring_free(pointer) }, pointer)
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

// NewWiring makes a wiring of qrace-control's own, such as its Go module's twin.Wiring, which the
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
	handle *C.QraceTunerTwin
}

// Start starts a twin of a chip and the wiring of the instruments to it, on free local ports.
func Start(chip Chip, wiring Wiring, options Options) (*Twin, error) {
	if chip.handle == nil || wiring.handle == nil {
		return nil, invalid("the zero Chip or Wiring holds none: make one with Parse, Read or New")
	}
	defer runtime.KeepAlive(chip.handle)
	defer runtime.KeepAlive(wiring.handle)
	memory := &cMemory{}
	defer memory.free()
	cOptions, err := memory.newOptions(options)
	if err != nil {
		return nil, err
	}

	var handle *C.QraceTunerTwin
	err = call(func() C.QraceTunerStatus {
		return C.qrace_tuner_twin_start(chip.handle.pointer, wiring.handle.pointer, cOptions, &handle)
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
	if err := call(func() C.QraceTunerStatus { return C.qrace_tuner_twin_get_cluster_address(t.handle, &cluster) }); err != nil {
		return Addresses{}, err
	}
	racks, err := t.getRacks()
	if err != nil {
		return Addresses{}, err
	}
	return Addresses{Cluster: C.GoString(cluster), Racks: racks}, nil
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
		C.qrace_tuner_twin_stop(t.handle)
		t.handle = nil
	}
}

// getRacks returns the address of each SPI rack by its name. t.mutex is held.
func (t *Twin) getRacks() (map[string]string, error) {
	var count C.size_t
	if err := call(func() C.QraceTunerStatus { return C.qrace_tuner_twin_get_rack_count(t.handle, &count) }); err != nil {
		return nil, err
	}
	racks := make(map[string]string, int(count))
	for i := C.size_t(0); i < count; i++ {
		var rack C.QraceTunerRack
		if err := call(func() C.QraceTunerStatus { return C.qrace_tuner_twin_get_rack(t.handle, i, &rack) }); err != nil {
			return nil, err
		}
		racks[C.GoString(rack.name)] = C.GoString(rack.port)
	}
	return racks, nil
}

// readFile reads a file, and takes its format from its extension.
func readFile(path string) (string, tuner.Format, error) {
	format, ok := extensionFormats[strings.ToLower(filepath.Ext(path))]
	if !ok {
		return "", 0, invalid("%s: %q is none of .json, .yaml, .yml and .toml", path, filepath.Ext(path))
	}
	text, err := os.ReadFile(path)
	if err != nil {
		return "", 0, &tuner.Error{Kind: tuner.IO, Message: fmt.Sprintf("io error: %v", err)}
	}
	return string(text), format, nil
}

// toCText is the text and format of a chip or a wiring as the library takes them; the caller
// frees the text.
func toCText(text string, format tuner.Format, name string) (*C.char, C.QraceControlFormat, error) {
	cFormat, ok := cFormats[format]
	if !ok {
		return nil, 0, invalid("the format is %d, and must be tuner.JSON, YAML or TOML", int(format))
	}
	if strings.ContainsRune(text, 0) {
		return nil, 0, invalid("the %s holds a zero byte", name)
	}
	return C.CString(text), cFormat, nil
}

// marshal writes a chip or a wiring of another package as JSON.
func marshal(value json.Marshaler, name string) (string, error) {
	text, err := json.Marshal(value)
	if err != nil {
		return "", invalid("the %s cannot be written as JSON: %v", name, err)
	}
	return string(text), nil
}

// invalid is an InvalidInput error with a message of the format and arguments.
func invalid(format string, arguments ...any) error {
	return &tuner.Error{Kind: tuner.InvalidInput, Message: "invalid input: " + fmt.Sprintf(format, arguments...)}
}

// call runs a function of the C ABI and turns its failure into a *tuner.Error.
func call(action func() C.QraceTunerStatus) error {
	// The message of a failure is kept per thread, and a goroutine may change threads between
	// two calls into C.
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()

	status := action()
	if status == C.QRACE_TUNER_OK {
		return nil
	}
	kind := tuner.ErrorKind(status)
	if kind < tuner.Connection || kind > tuner.AnalysisFailed {
		kind = tuner.Internal
	}
	return &tuner.Error{Kind: kind, Message: C.GoString(C.qrace_tuner_last_error_message())}
}
