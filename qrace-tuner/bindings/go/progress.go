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
#include "rfqontrol_tuner.h"
*/
import "C"

import (
	"runtime/cgo"
	"unsafe"
)

// rfqTunerGoProgress is the progress callback a tune gives the library: context holds the
// handle of its tuning. A file that exports to C may only declare in its preamble, so it is here.
//
//export rfqTunerGoProgress
func rfqTunerGoProgress(event *C.RfqTunerEvent, context unsafe.Pointer) {
	state := (*(*cgo.Handle)(context)).Value().(*tuning)
	state.report(event)
}
