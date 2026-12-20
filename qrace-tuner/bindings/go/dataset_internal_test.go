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

import (
	"encoding/json"
	"math"
	"testing"
)

func TestANumberThatIsNotFiniteIsReadFromItsName(t *testing.T) {
	dataset, err := toDataset(`{"attributes": {}, "axes": {"p": {"values": [0, 1, 2], "attributes": {}}},
		"variables": {"y": {"axes": ["p"], "real": ["NaN", "Infinity", 1.5], "imag": ["-Infinity", 0, 2],
		"attributes": {}}}}`)
	if err != nil {
		t.Fatalf("toDataset: %v", err)
	}
	values := dataset.Variables["y"].Complex
	if !math.IsNaN(real(values[0])) || !math.IsInf(imag(values[0]), -1) || !math.IsInf(real(values[1]), 1) || values[2] != complex(1.5, 2) {
		t.Errorf("values: %v", values)
	}

	var fits Fits
	if err := json.Unmarshal([]byte(`{"a": {"value": "NaN", "error": null}, "b": {"value": 1, "error": "Infinity"}}`), &fits); err != nil {
		t.Fatalf("Unmarshal: %v", err)
	}
	if !math.IsNaN(fits["a"].Value) || fits["a"].Error != nil || !math.IsInf(*fits["b"].Error, 1) {
		t.Errorf("fits: %+v", fits)
	}

	if _, err := toDataset(`{"axes": {}, "variables": {"y": {"axes": [], "real": ["nan"]}}}`); err == nil {
		t.Error("a name that is not a number was read")
	}
}
