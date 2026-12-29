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

package twin

/*
#cgo CFLAGS: -I${SRCDIR}/../../../crates/interface/c/include -DQRACE_TUNER_TWIN
#include <stdlib.h>
#include "qrace_tuner.h"
*/
import "C"

import (
	"strings"
	"unsafe"
)

// cMemory is what C memory a call is given, freed once the call returns: a C struct may not
// point to Go memory.
type cMemory struct {
	pointers []unsafe.Pointer
}

// newOptions is the options as the library takes them.
func (m *cMemory) newOptions(options Options) (*C.QraceTunerTwinOptions, error) {
	cOptions := (*C.QraceTunerTwinOptions)(m.alloc(unsafe.Sizeof(C.QraceTunerTwinOptions{})))
	var err error
	if cOptions.cluster, err = m.copyOptionalText(options.Cluster, "cluster"); err != nil {
		return nil, err
	}
	if cOptions.idn, err = m.copyOptionalText(options.IDN, "IDN"); err != nil {
		return nil, err
	}
	cOptions.port = C.uint16_t(options.Port)
	if options.Seed != nil {
		seed := (*C.uint64_t)(m.alloc(unsafe.Sizeof(C.uint64_t(0))))
		*seed = C.uint64_t(*options.Seed)
		cOptions.seed = seed
	}
	if cOptions.modules, cOptions.module_count, err = m.copyModules(options.Modules); err != nil {
		return nil, err
	}
	return cOptions, nil
}

// copyModules is an array of each slot's module type, or null if there are none.
func (m *cMemory) copyModules(types map[uint32]ModuleType) (*C.QraceTunerModule, C.size_t, error) {
	if len(types) == 0 {
		return nil, 0, nil
	}
	size := uintptr(len(types)) * unsafe.Sizeof(C.QraceTunerModule{})
	modules := unsafe.Slice((*C.QraceTunerModule)(m.alloc(size)), len(types))
	i := 0
	for slot, moduleType := range types {
		cType, ok := moduleTypes[moduleType]
		if !ok {
			return nil, 0, invalid("the module of slot %d is %q, none of qcm, qcm-rf, qrm, qrm-rf and qtm", slot, string(moduleType))
		}
		modules[i] = C.QraceTunerModule{slot: C.uint32_t(slot), module_type: uint32(cType)}
		i++
	}
	return &modules[0], C.size_t(len(modules)), nil
}

// alloc gives zeroed C memory, which free frees.
func (m *cMemory) alloc(size uintptr) unsafe.Pointer {
	pointer := C.calloc(1, C.size_t(max(size, 1)))
	m.pointers = append(m.pointers, pointer)
	return pointer
}

// copyOptionalText is text as a C string, or null if it is empty.
func (m *cMemory) copyOptionalText(text, name string) (*C.char, error) {
	if text == "" {
		return nil, nil
	}
	if strings.ContainsRune(text, 0) {
		return nil, invalid("the %s holds a zero byte", name)
	}
	converted := C.CString(text)
	m.pointers = append(m.pointers, unsafe.Pointer(converted))
	return converted, nil
}

// free releases the C memory that m has handed out, which must not be used after.
func (m *cMemory) free() {
	for _, pointer := range m.pointers {
		C.free(pointer)
	}
}
