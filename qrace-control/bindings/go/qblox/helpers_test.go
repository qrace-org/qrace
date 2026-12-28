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

package qblox_test

import (
	"encoding/json"
	"strings"
	"testing"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
	sched "github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
)

// formatOf is the format of the text of a document in these tests: JSON if it is an object.
func formatOf(text string) rfqontrol.Format {
	if strings.HasPrefix(strings.TrimSpace(text), "{") {
		return rfqontrol.JSON
	}
	return rfqontrol.YAML
}

// compileTexts compiles the JSON text of a timed schedule for the JSON or YAML text of a
// hardware configuration, as the typed documents the library takes: what cannot be read is the
// error of reading it.
func compileTexts(timed, hardware string) (qblox.CompiledInstructions, error) {
	schedule, err := sched.ParseTimedSchedule(timed, rfqontrol.JSON)
	if err != nil {
		return qblox.CompiledInstructions{}, err
	}
	config, err := qblox.ParseHardwareConfig(hardware, formatOf(hardware))
	if err != nil {
		return qblox.CompiledInstructions{}, err
	}
	return qblox.Compile(schedule, config)
}

// sameInstructions is whether the library writes two compiled instructions alike.
func sameInstructions(t *testing.T, a, b qblox.CompiledInstructions) bool {
	t.Helper()
	first, err := json.Marshal(a)
	if err != nil {
		t.Fatal(err)
	}
	second, err := json.Marshal(b)
	if err != nil {
		t.Fatal(err)
	}
	return string(first) == string(second)
}

// getResults gets the results of a run.
func getResults(t *testing.T, cluster *qblox.Cluster, instructions qblox.ClusterInstructions) map[string]qblox.AcquisitionResult {
	t.Helper()
	results, err := cluster.GetResults(instructions)
	if err != nil {
		t.Fatalf("GetResults: %v", err)
	}
	return results
}
