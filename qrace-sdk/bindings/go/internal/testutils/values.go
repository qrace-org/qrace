// This code is part of alqontrol.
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
//

package testutils

import (
	"math"
	"reflect"
	"testing"
)

const tolerance = 1e-9

// RequireEqual checks that a value is what is expected.
func RequireEqual(t *testing.T, value, expected any) {
	t.Helper()
	if !reflect.DeepEqual(value, expected) {
		t.Fatalf("it is %v, and not %v", value, expected)
	}
}

// IsNear says whether two numbers differ by no more than rounding makes them.
func IsNear(number, expected float64) bool {
	return math.Abs(number-expected) <= tolerance
}
