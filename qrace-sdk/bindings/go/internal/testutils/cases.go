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
//

package testutils

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

// CasesFolder has the cases that every wrapper passes, as it is seen from the tests that read them.
const CasesFolder = "../cases"

// Case is one of the cases that every wrapper passes: a circuit, and what is asked of it. A field that is not here
// fails the test that reads it, so that nothing of a case is left out.
type Case struct {
	Name string

	Circuit   struct{ Qubits, Clbits int }
	QASM      *string
	QASMFile  *string `json:"qasm_file"`
	Algorithm *Algorithm
	Search    *struct {
		NumSolutions int `json:"num_solutions"`
		NumQubits    int `json:"num_qubits"`
	}
	Calls        []Call
	CallsOnCopy  []Call `json:"calls_on_copy"`
	Combinations []Combination
	Values       map[string]float64
	Drawings     []Drawing
	Run          *Run
	Fit          *Fit
	Measured     map[string][]float64
	Counts       []Entry
	Histogram    Drawing
	Observable   []Entry

	IsFormatted         bool `json:"is_formatted"`
	IsConverted         bool `json:"is_converted"`
	HasState            bool `json:"has_state"`
	HasExpectationValue bool `json:"has_expectation_value"`
	HasGradient         bool `json:"has_gradient"`
}

// Algorithm is a ready-made circuit that a case starts from.
type Algorithm struct {
	Name             string
	NumQubits        int `json:"num_qubits"`
	Unitary          string
	MarkedStates     []string `json:"marked_states"`
	Oracle           string
	StatePreparation *string `json:"state_preparation"`
	Entanglement     string
	Reps             *int
	CostOperator     []Entry `json:"cost_operator"`
	Amplitudes       [][2]float64
}

// Call is a call of a method that adds to a circuit.
type Call struct {
	Method string
	Params []float64
	Qubits []int
	Clbits []int
	Unit   string
	Size   int
	Name   string
}

// Combination is a circuit made of the one of the case.
type Combination struct {
	Method        string
	QASM          string
	Qubits        []int
	Clbits        []int
	NumCtrlQubits int `json:"num_ctrl_qubits"`
	Exponent      int
}

// Drawing is how a circuit, or its counts, are drawn.
type Drawing struct {
	Output                  string
	Fold                    int
	Width                   float64
	Scale                   float64
	Theme                   string
	ShouldShowProbabilities bool `json:"should_show_probabilities"`
}

// Run is how a circuit is simulated.
type Run struct {
	Shots     int
	Seed      *uint64
	MaxQubits int `json:"max_qubits"`
	Noise     *struct {
		BitFlip              float64 `json:"bit_flip"`
		PhaseFlip            float64 `json:"phase_flip"`
		Depolarizing         float64
		DepolarizingTwoQubit float64 `json:"depolarizing_two_qubit"`
		Readout0As1          float64 `json:"readout_0_as_1"`
		Readout1As0          float64 `json:"readout_1_as_0"`
		Relaxation           *struct {
			T1, T2      float64
			GateSeconds float64 `json:"gate_seconds"`
		}
	}
}

// Fit is a device, and how a circuit is fitted to it.
type Fit struct {
	NumQubits         int      `json:"num_qubits"`
	CouplingMap       [][2]int `json:"coupling_map"`
	BasisGates        []string `json:"basis_gates"`
	DeviceConfig      *string  `json:"device_config"`
	OptimizationLevel *int     `json:"optimization_level"`
	InitialLayout     []int    `json:"initial_layout"`
	ShouldResetQubits *bool    `json:"should_reset_qubits"`
}

// Entry is a name and its number, which is a list of the two in JSON.
type Entry struct {
	Name   string
	Number float64
}

// UnmarshalJSON reads the list.
func (e *Entry) UnmarshalJSON(text []byte) error {
	return json.Unmarshal(text, &[]any{&e.Name, &e.Number})
}

// MarshalJSON writes the list.
func (e Entry) MarshalJSON() ([]byte, error) {
	return json.Marshal([]any{e.Name, e.Number})
}

// ReadCases reads the cases, and what Rust gives for each, by its name.
func ReadCases(t *testing.T) (cases []Case, expected map[string]any) {
	t.Helper()
	file := Must(os.Open(filepath.Join(CasesFolder, "cases.json")))
	defer file.Close()
	decoder := json.NewDecoder(file)
	decoder.DisallowUnknownFields()
	if err := decoder.Decode(&cases); err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(Must(os.ReadFile(filepath.Join(CasesFolder, "expected.json"))), &expected); err != nil {
		t.Fatal(err)
	}
	return cases, expected
}

// ToEntries lists the numbers of a map in the order of their names.
func ToEntries[Number int | float64](numbers map[string]Number) []Entry {
	entries := []Entry{}
	for name, number := range numbers {
		entries = append(entries, Entry{name, float64(number)})
	}
	slices.SortFunc(entries, func(a, b Entry) int { return strings.Compare(a.Name, b.Name) })
	return entries
}

// FindDifference says where a value, as it is in JSON, is not what is expected, or gives "". The last digits of a
// number may differ, as they do between processors.
func FindDifference(value, expected any) string {
	var read any
	if err := json.Unmarshal(Must(json.Marshal(value)), &read); err != nil {
		return err.Error()
	}
	return findDifference("", read, expected)
}

func findDifference(place string, value, expected any) string {
	switch expected := expected.(type) {
	case map[string]any:
		fields, isObject := value.(map[string]any)
		if !isObject {
			break
		}
		for name := range fields {
			if _, isExpected := expected[name]; !isExpected {
				return fmt.Sprintf("%s.%s is %v, and not expected", place, name, fields[name])
			}
		}
		for name, field := range expected {
			if difference := findDifference(place+"."+name, fields[name], field); difference != "" {
				return difference
			}
		}
		return ""
	case []any:
		items, isList := value.([]any)
		if !isList || len(items) != len(expected) {
			break
		}
		for index, item := range expected {
			place := fmt.Sprintf("%s[%d]", place, index)
			if difference := findDifference(place, items[index], item); difference != "" {
				return difference
			}
		}
		return ""
	case float64:
		if number, isNumber := value.(float64); isNumber && IsNear(number, expected) {
			return ""
		}
	default:
		if value == expected {
			return ""
		}
	}
	return fmt.Sprintf("%s is %v, and not %v", place, value, expected)
}
