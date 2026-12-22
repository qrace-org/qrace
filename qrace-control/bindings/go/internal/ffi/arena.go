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

import "unsafe"

// arena is C memory for what a call takes that holds pointers of its own, which C cannot be
// given in Go memory. Free it once the call is done.
type arena []unsafe.Pointer

func (a *arena) free() {
	for _, pointer := range *a {
		C.free(pointer)
	}
	*a = nil
}

// text copies text for C, as newText does.
func (a *arena) text(name, text string) (*C.char, error) {
	copied, err := newText(name, text)
	if err != nil {
		return nil, err
	}
	*a = append(*a, unsafe.Pointer(copied))
	return copied, nil
}

// newArray is zeroed C memory of length values of T, as a slice over it; nil for none.
func newArray[T any](a *arena, length int) []T {
	if length == 0 {
		return nil
	}
	var value T
	pointer := C.calloc(C.size_t(length), C.size_t(unsafe.Sizeof(value)))
	*a = append(*a, pointer)
	return unsafe.Slice((*T)(pointer), length)
}

// newCopy copies values to C memory, and returns where they start; nil for none.
func newCopy[C_ any, T any](a *arena, values []T) *C_ {
	copied := newArray[T](a, len(values))
	copy(copied, values)
	return (*C_)(unsafe.Pointer(unsafe.SliceData(copied)))
}
