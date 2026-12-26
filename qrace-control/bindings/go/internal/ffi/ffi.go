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
// Go's garbage collector does not see C. What is copied to C, with C.CString or calloc, is
// freed by hand, mostly by a defer, which runs when the function returns. A handle of the
// library's is freed by a cleanup, which Go runs once nothing refers to the value that holds
// it, so runtime.KeepAlive keeps that value until the call that uses its pointer has returned.
//
// Build the library first: cargo build --release -p rfqontrol-ffi
package ffi

/*
#cgo CFLAGS: -I${SRCDIR}/../../../../crates/interface/c/include
#cgo LDFLAGS: ${SRCDIR}/../../../../target/release/librfqontrol_ffi.a
#cgo darwin LDFLAGS: -lm
#cgo linux LDFLAGS: -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc
#include <stdlib.h>
#include "rfqontrol.h"
*/
import "C"

import (
	"encoding/json"
	"runtime"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
)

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
		Detail:  getLastDetail(),
	}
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

// getLastDetail reads what the last failure refuses a program for, or nil if it says none.
func getLastDetail() *rfqontrol.Detail {
	text := C.rfq_last_error_detail()
	if text == nil {
		return nil
	}
	detail := new(rfqontrol.Detail)
	if json.Unmarshal([]byte(C.GoString(text)), detail) != nil {
		return nil
	}
	return detail
}
