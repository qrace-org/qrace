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
	"reflect"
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

// getResults gets the results of a run, and checks that they are what the library writes of
// them in JSON.
func getResults(t *testing.T, cluster *qblox.Cluster, instructions qblox.ClusterInstructions) map[string]qblox.AcquisitionResult {
	t.Helper()
	results, err := cluster.GetResults(instructions)
	if err != nil {
		t.Fatalf("GetResults: %v", err)
	}
	fromJSON, err := qblox.GetResultsFromJSON(cluster, instructions)
	if err != nil {
		t.Fatalf("GetResultsFromJSON: %v", err)
	}
	// Written, as NaN cannot be compared.
	written, err := json.Marshal(results)
	if err != nil {
		t.Fatal(err)
	}
	expected, err := json.Marshal(fromJSON)
	if err != nil {
		t.Fatal(err)
	}
	if string(written) != string(expected) || !reflect.DeepEqual(nilFields(results), nilFields(fromJSON)) {
		t.Errorf("the results are\n%s\nand from JSON\n%s", written, expected)
	}
	return results
}

// nilFields is which slices of each result are nil.
func nilFields(results map[string]qblox.AcquisitionResult) map[string][6]bool {
	fields := map[string][6]bool{}
	for label, r := range results {
		fields[label] = [6]bool{r.IQ == nil, r.Thresholded == nil, r.Counts == nil, r.Distribution == nil, r.Times == nil, r.TimeTraces == nil}
	}
	return fields
}
