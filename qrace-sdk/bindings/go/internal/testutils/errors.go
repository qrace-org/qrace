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
	"errors"
	"strings"
	"testing"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
)

// Must gives the value of a call that does not fail in this test: if it does, the test ends where it was.
func Must[Value any](value Value, err error) Value {
	if err != nil {
		panic(err)
	}
	return value
}

// RequireRefused checks that an error is of a kind, and that its message has these words in it.
func RequireRefused(t *testing.T, err error, kind alqontrol.ErrorKind, words string) *alqontrol.Error {
	t.Helper()
	var refused *alqontrol.Error
	if !errors.As(err, &refused) {
		t.Fatalf("%v is no error of the library", err)
	}
	if refused.Kind != kind || !strings.Contains(refused.Message, words) {
		t.Fatalf("%q is no error of the kind %q with %q in it", refused.Message, kind, words)
	}
	return refused
}
