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

package qasm_test

import (
	"errors"
	"strings"
	"testing"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qasm"
)

func TestAProgramIsConvertedToAScheduleThatRunsAsOftenAsSaid(t *testing.T) {
	program := "OPENQASM 3.0;\ninclude \"stdgates.inc\";\nqubit q;\nx q;"

	converted, err := convertToScheduleWith(program, qasm.Options{Repetitions: 7})
	if err != nil || !strings.Contains(converted, `"repetitions":7`) {
		t.Fatalf("not run 7 times: %s, %v", converted, err)
	}
	once, err := qasm.ConvertToSchedule(program)
	if err != nil {
		t.Fatal(err)
	}
	var failure *rfqontrol.Error
	if _, err := once.WithRepetitions(0); !errors.As(err, &failure) || failure.Kind != rfqontrol.InvalidInput {
		t.Fatalf("0 repetitions: %v", err)
	}
}
