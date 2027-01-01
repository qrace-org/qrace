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

package qblox_test

import (
	"errors"
	"reflect"
	"strings"
	"testing"

	"github.com/qrace-org/qrace-go/control"
	"github.com/qrace-org/qrace-go/control/qblox"
)

func isInvalidInput(err error) bool {
	return errors.Is(err, &control.Error{Kind: control.InvalidInput})
}

func TestASequencerConfigurationIsUpdatedInPart(t *testing.T) {
	cluster := connect(t)
	before, err := cluster.GetSequencerConfig(t.Context(), qcmSlot, sequencer)
	if err != nil {
		t.Fatal(err)
	}

	changes := map[string]any{"/seq_proc/sync_en": true, "/awg/0/nco/freq_hz": 50e6}
	if err := cluster.UpdateSequencerConfig(t.Context(), qcmSlot, sequencer, changes); err != nil {
		t.Fatal(err)
	}

	after, err := cluster.GetSequencerConfig(t.Context(), qcmSlot, sequencer)
	if err != nil {
		t.Fatal(err)
	}
	if after["seq_proc"].(map[string]any)["sync_en"] != true {
		t.Errorf("seq_proc is %v", after["seq_proc"])
	}
	getPath := func(config map[string]any) map[string]any {
		return config["awg"].([]any)[0].(map[string]any)
	}
	if getPath(after)["nco"].(map[string]any)["freq_hz"] != 50e6 {
		t.Errorf("the path is %v", getPath(after))
	}
	if !reflect.DeepEqual(getPath(after)["gain_path"], getPath(before)["gain_path"]) {
		t.Errorf("the gain changed to %v", getPath(after)["gain_path"])
	}
	err = cluster.UpdateSequencerConfig(t.Context(), qcmSlot, sequencer, map[string]any{"/awg/0/nco/frequency": 1.0})
	if !isInvalidInput(err) || !strings.Contains(err.Error(), "has no setting '/awg/0/nco/frequency'") {
		t.Errorf("a setting that is not there gave %v", err)
	}
	if err := cluster.UpdateSequencerConfig(t.Context(), qcmSlot, sequencer, nil); err != nil {
		t.Errorf("no changes gave %v", err)
	}
	if err := cluster.UpdateSequencerConfig(t.Context(), qcmSlot, sequencer, map[string]any{"/x": make(chan int)}); !isInvalidInput(err) {
		t.Errorf("a value that is not JSON gave %v", err)
	}
}

func TestChannelMapsAreSetAndReadBack(t *testing.T) {
	cluster := connect(t)

	channelMap := qblox.ChannelMap{{0}, {1}}
	if err := cluster.SetChannelMap(t.Context(), qcmSlot, sequencer, channelMap); err != nil {
		t.Fatal(err)
	}
	if read, err := cluster.GetChannelMap(t.Context(), qcmSlot, sequencer); err != nil || !reflect.DeepEqual(read, channelMap) {
		t.Errorf("the channel map is %v, %v", read, err)
	}
	// An empty map disconnects the sequencer.
	if err := cluster.SetChannelMap(t.Context(), qcmSlot, sequencer, qblox.ChannelMap{}); err != nil {
		t.Fatal(err)
	}
	if read, err := cluster.GetChannelMap(t.Context(), qcmSlot, sequencer); err != nil || len(read[0])+len(read[1]) != 0 {
		t.Errorf("the channel map is %v, %v", read, err)
	}

	inputs := qblox.ChannelMap{{1}, {0}}
	if err := cluster.SetAcquisitionChannelMap(t.Context(), qrmSlot, sequencer, inputs); err != nil {
		t.Fatal(err)
	}
	if read, err := cluster.GetAcquisitionChannelMap(t.Context(), qrmSlot, sequencer); err != nil || !reflect.DeepEqual(read, inputs) {
		t.Errorf("the acquisition channel map is %v, %v", read, err)
	}
	// A module that only plays has no inputs to connect.
	if _, err := cluster.GetAcquisitionChannelMap(t.Context(), qcmSlot, sequencer); !isInvalidInput(err) {
		t.Errorf("the inputs of a module that only plays gave %v", err)
	}
	if err := cluster.SetAcquisitionChannelMap(t.Context(), qcmSlot, sequencer, inputs); !isInvalidInput(err) {
		t.Errorf("the inputs of a module that only plays gave %v", err)
	}
}

func TestAModuleParameterIsSetAndReadBack(t *testing.T) {
	cluster := connect(t)

	if err := cluster.SetModuleParameter(t.Context(), qcmSlot, qblox.DacOffset, 1, 0.25); err != nil {
		t.Fatal(err)
	}
	if value, err := cluster.GetModuleParameter(t.Context(), qcmSlot, qblox.DacOffset, 1); err != nil || value != 0.25 {
		t.Errorf("the offset is %v, %v", value, err)
	}
	if err := cluster.SetModuleParameter(t.Context(), qrmSlot, qblox.InputGain, 0, 6); err != nil {
		t.Fatal(err)
	}
	if value, err := cluster.GetModuleParameter(t.Context(), qrmSlot, qblox.InputGain, 0); err != nil || value != 6 {
		t.Errorf("the gain is %v, %v", value, err)
	}

	if err := cluster.SetModuleParameter(t.Context(), qrmSlot, qblox.InputGain, 0, 6.5); !isInvalidInput(err) {
		t.Errorf("a fraction of a decibel gave %v", err)
	}
	_, err := cluster.GetModuleParameter(t.Context(), qcmSlot, qblox.ModuleParameter(0), 0)
	if !isInvalidInput(err) || !strings.Contains(err.Error(), "a module has no parameter 0") {
		t.Errorf("a parameter that is not one gave %v", err)
	}
	err = cluster.SetModuleParameter(t.Context(), qcmSlot, qblox.LoEnabled+1, 0, 1)
	if !isInvalidInput(err) || !strings.Contains(err.Error(), "a module has no parameter 9") {
		t.Errorf("a parameter past the last gave %v", err)
	}
	if err := cluster.SetModuleParameter(t.Context(), emptySlot, qblox.DacOffset, 0, 0); !isInvalidInput(err) {
		t.Errorf("an empty slot gave %v", err)
	}
}

func TestAScopeConfigurationAndTheReferenceSourceAreSet(t *testing.T) {
	cluster := connect(t)

	config, err := cluster.GetScopeConfig(t.Context(), qrmSlot)
	if err != nil || len(config) == 0 {
		t.Fatalf("the scope configuration is %v, %v", config, err)
	}
	if err := cluster.UpdateScopeConfig(t.Context(), qrmSlot, map[string]any{}); err != nil {
		t.Fatal(err)
	}
	if again, err := cluster.GetScopeConfig(t.Context(), qrmSlot); err != nil || !reflect.DeepEqual(again, config) {
		t.Errorf("the scope configuration changed to %v, %v", again, err)
	}
	if _, err := cluster.GetScopeConfig(t.Context(), qcmSlot); !isInvalidInput(err) {
		t.Errorf("the scope of a module that only plays gave %v", err)
	}
	if err := cluster.UpdateScopeConfig(t.Context(), qrmSlot, map[string]any{"/no/such": 1}); !isInvalidInput(err) {
		t.Errorf("a setting that is not there gave %v", err)
	}

	for _, isInternal := range []bool{false, true} {
		if err := cluster.SetReferenceSource(t.Context(), isInternal); err != nil {
			t.Errorf("SetReferenceSource(%v): %v", isInternal, err)
		}
	}
	cluster.Close()
	if err := cluster.SetReferenceSource(t.Context(), true); !isInvalidInput(err) {
		t.Errorf("a closed cluster gave %v", err)
	}
}
