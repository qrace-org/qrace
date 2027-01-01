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
	"context"
	"encoding/json"
	"errors"
	"maps"
	"reflect"
	"strings"
	"testing"
	"time"

	"github.com/qrace-org/qrace-go/control"
	"github.com/qrace-org/qrace-go/control/qblox"
)

const (
	clusterName = "cluster0"
	schedule    = `{
        "name": "readout", "repetitions": 4, "clocks": {"q0.01": 5e7, "q0.ro": 3e7},
        "operations": [
            {"time": 0, "name": "DRAGPulse", "amplitude": 0.5, "beta": 1e-10, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"},
            {"time": 2e-8, "name": "SquarePulse", "amplitude": 0.25, "duration": 3e-7, "port": "q0:res", "clock": "q0.ro"},
            {"time": 1.2e-7, "name": "IQIntegration", "duration": 3e-7, "acq_label": "m0", "port": "q0:res", "clock": "q0.ro"}
        ]}`
	hardwareConfig = `{
        "hardware_description": {"cluster0": {"instrument_type": "Cluster", "ref": "internal", "modules": {
            "2": {"instrument_type": "QCM"}, "4": {"instrument_type": "QRM"}}}},
        "hardware_options": {"mixer_corrections": {"q0:mw-q0.01": {"dc_offset_i": 0.01, "amp_ratio": 1.01}}},
        "connectivity": {"graph": [
            ["cluster0.module2.complex_output_0", "q0:mw"],
            ["cluster0.module4.complex_output_0", "q0:res"],
            ["cluster0.module4.complex_input_0", "q0:res"]]}}`
	hardwareConfigYAML = `
hardware_description:
  cluster0:
    instrument_type: Cluster
    ref: internal
    modules:
      2: {instrument_type: QCM}
      4: {instrument_type: QRM}
hardware_options:
  mixer_corrections:
    q0:mw-q0.01: {dc_offset_i: 0.01, amp_ratio: 1.01}
connectivity:
  graph:
    - [cluster0.module2.complex_output_0, 'q0:mw']
    - [cluster0.module4.complex_output_0, 'q0:res']
    - [cluster0.module4.complex_input_0, 'q0:res']
`
)

func compile(t *testing.T) qblox.ClusterInstructions {
	t.Helper()
	compiled, err := compileTexts(schedule, hardwareConfig)
	if err != nil {
		t.Fatalf("Compile: %v", err)
	}
	instructions, ok := compiled.Clusters[clusterName]
	if !ok || len(compiled.Clusters) != 1 {
		t.Fatalf("compiled for %d clusters, without %s or with others", len(compiled.Clusters), clusterName)
	}
	return instructions
}

// viewOf is what instructions hold.
func viewOf(t *testing.T, instructions qblox.ClusterInstructions) qblox.ClusterView {
	t.Helper()
	view, err := instructions.View()
	if err != nil {
		t.Fatalf("View: %v", err)
	}
	return view
}

func TestAMarkerPulseSetsTheMarkerOfItsDigitalOutput(t *testing.T) {
	markers := `{"name": "markers", "repetitions": 2, "operations": [
        {"time": 0, "name": "MarkerPulse", "duration": 1e-6, "port": "q0:switch"}]}`
	config := `{
        "hardware_description": {"cluster0": {"instrument_type": "Cluster", "ref": "internal", "modules": {
            "2": {"instrument_type": "QCM"}}}},
        "hardware_options": {},
        "connectivity": {"graph": [["cluster0.module2.CHANNEL", "q0:switch"]]}
    }`

	compiled, err := compileTexts(markers, strings.Replace(config, "CHANNEL", "digital_output_1", 1))

	if err != nil {
		t.Fatalf("Compile: %v", err)
	}
	sequencer := viewOf(t, compiled.Clusters[clusterName]).Modules[qcmSlot].Sequencers[0]
	if sequencer.Settings.ChannelName != "digital_output_1" || sequencer.Settings.NcoEn {
		t.Errorf("settings %+v", sequencer.Settings)
	}
	wanted := " set_mrk 2 # set markers to 2 (marker pulse)\n upd_param 1000 \n set_mrk 0 # set markers to 0 (default, marker pulse)\n"
	if !strings.Contains(sequencer.Sequence.Program, wanted) {
		t.Errorf("program:\n%s", sequencer.Sequence.Program)
	}
	_, err = compileTexts(markers, strings.Replace(config, "CHANNEL", "complex_output_0", 1))
	requireKind(t, err, control.InvalidInput)
	if !strings.Contains(err.Error(), "a MarkerPulse is for a port on a digital output") {
		t.Errorf("error %v", err)
	}
}

func TestAScheduleCompilesToInstructionsBySlotAndSequencer(t *testing.T) {
	instructions := viewOf(t, compile(t))

	if instructions.Settings.ReferenceSource != "internal" {
		t.Errorf("reference source %q", instructions.Settings.ReferenceSource)
	}
	control := instructions.Modules[qcmSlot]
	if control.InstrumentType != "QCM" {
		t.Errorf("instrument type %q", control.InstrumentType)
	}
	if offset := control.Settings.OffsetCh0PathI; offset == nil || *offset != 0.01 {
		t.Errorf("offset %v", offset)
	}
	if control.Settings.OffsetCh1PathI != nil {
		t.Errorf("an output that is not used has offset %v", *control.Settings.OffsetCh1PathI)
	}
	controlSequencer := control.Sequencers[sequencer]
	if ratio := controlSequencer.Settings.MixerCorrGainRatio; ratio == nil || *ratio != 1.01 {
		t.Errorf("gain ratio %v", ratio)
	}
	if !strings.Contains(controlSequencer.Sequence.Program, "play") {
		t.Errorf("the control program plays nothing:\n%s", controlSequencer.Sequence.Program)
	}
	readout := instructions.Modules[qrmSlot].Sequencers[sequencer]
	if length := readout.Settings.IntegrationLengthAcq; length == nil || *length != 300 {
		t.Errorf("integration length %v", length)
	}
	want := []qblox.AcquisitionMapping{{
		AcqLabel: "m0", Protocol: "SSBIntegrationComplex", BinMode: "average",
	}}
	if !reflect.DeepEqual(readout.AcqHardwareMapping, want) {
		t.Errorf("mapping %+v", readout.AcqHardwareMapping)
	}
}

func TestAYAMLConfigurationCompilesToWhatAJSONOneCompilesTo(t *testing.T) {
	fromYAML, err := compileTexts(schedule, hardwareConfigYAML)
	if err != nil {
		t.Fatalf("Compile: %v", err)
	}

	if !reflect.DeepEqual(viewOf(t, fromYAML.Clusters[clusterName]), viewOf(t, compile(t))) {
		t.Errorf("the instructions differ")
	}
}

// What the library returned and what the Go types write back must be the same JSON, or
// settings would be lost on the way to the cluster.
func TestInstructionsKeepEveryFieldThroughTheGoTypes(t *testing.T) {
	instructions := viewOf(t, compile(t))
	written, err := json.Marshal(instructions)
	if err != nil {
		t.Fatalf("Marshal: %v", err)
	}
	var reread qblox.ClusterView
	if err := json.Unmarshal(written, &reread); err != nil {
		t.Fatalf("Unmarshal: %v", err)
	}
	var fields map[string]any
	if err := json.Unmarshal(written, &fields); err != nil {
		t.Fatalf("Unmarshal: %v", err)
	}

	rewritten, err := json.Marshal(reread)
	if err != nil {
		t.Fatalf("Marshal: %v", err)
	}
	if string(rewritten) != string(written) {
		t.Errorf("the instructions changed on being written and read")
	}
	sequencerSettings := fields["modules"].(map[string]any)["4"].(map[string]any)["sequencers"].(map[string]any)["0"].(map[string]any)["settings"].(map[string]any)
	if count := len(sequencerSettings); count != 29 {
		t.Errorf("%d sequencer settings are written, not 29", count)
	}
	moduleSettings := fields["modules"].(map[string]any)["4"].(map[string]any)["settings"].(map[string]any)
	if count := len(moduleSettings); count != 13 {
		t.Errorf("%d module settings are written, not 13", count)
	}
}

// The control sequencer has no weights or acquisitions; they are written as {} all the same.
func TestInstructionsAreWrittenAsTheOtherLanguagesWriteThem(t *testing.T) {
	written, err := json.Marshal(viewOf(t, compile(t)).Modules[qcmSlot].Sequencers[sequencer].Sequence)
	if err != nil {
		t.Fatalf("Marshal: %v", err)
	}

	for _, field := range []string{`"weights":{}`, `"acquisitions":{}`, `"waveforms":{"0":`} {
		if !strings.Contains(string(written), field) {
			t.Errorf("no %s in %s", field, written)
		}
	}
	empty, err := json.Marshal(qblox.SequenceView{Program: "stop"})
	if err != nil || string(empty) != `{"program":"stop","waveforms":{},"weights":{},"acquisitions":{}}` {
		t.Errorf("an empty sequence is written as %s, error %v", empty, err)
	}
}

func TestTextWithAZeroByteIsInvalidInput(t *testing.T) {
	_, err := compileTexts(schedule+"\x00", hardwareConfig)

	controlError := requireKind(t, err, control.InvalidInput)
	if controlError.Message != "invalid input: 'schedule.TimedSchedule' holds a zero byte" {
		t.Errorf("%v: %s", controlError.Kind, controlError.Message)
	}
}

func TestInstructionsArmedWaitToBeStarted(t *testing.T) {
	cluster := connect(t)
	instructions := compile(t)

	if err := cluster.Prepare(t.Context(), instructions); err != nil {
		t.Fatalf("Prepare: %v", err)
	}
	if err := cluster.Arm(t.Context(), instructions); err != nil {
		t.Fatalf("Arm: %v", err)
	}
	status, err := cluster.GetSequencerStatus(t.Context(), qrmSlot, sequencer)
	if err != nil || status.State != qblox.StateArmed {
		t.Errorf("armed: state %q, error %v", status.State, err)
	}
	if err := cluster.StartAllSequencers(t.Context()); err != nil {
		t.Fatalf("StartAllSequencers: %v", err)
	}
	if err := cluster.WaitDone(t.Context(), instructions, timeout); err != nil {
		t.Fatalf("WaitDone: %v", err)
	}
}

func TestARunIsStoppedWhileItIsWaitedFor(t *testing.T) {
	cluster := connect(t)
	instructions := compile(t)
	if err := cluster.Prepare(t.Context(), instructions); err != nil {
		t.Fatalf("Prepare: %v", err)
	}
	if err := cluster.Arm(t.Context(), instructions); err != nil {
		t.Fatalf("Arm: %v", err)
	}
	// It runs until the sequencer that it synchronizes with, which is not started.
	if err := cluster.StartSequencer(t.Context(), qcmSlot, sequencer); err != nil {
		t.Fatalf("StartSequencer: %v", err)
	}
	ctx, cancel := context.WithTimeout(t.Context(), 50*time.Millisecond)
	defer cancel()

	err := cluster.WaitDone(ctx, instructions, timeout)

	if !errors.Is(err, context.DeadlineExceeded) {
		t.Errorf("WaitDone: %v", err)
	}
	status, err := cluster.GetSequencerStatus(t.Context(), qcmSlot, sequencer)
	if err != nil || status.State != qblox.StateStopped {
		t.Errorf("state %q, error %v", status.State, err)
	}
	if err := cluster.Start(t.Context(), instructions); err != nil {
		t.Fatalf("Start: %v", err)
	}
	if err := cluster.WaitDone(t.Context(), instructions, timeout); err != nil {
		t.Errorf("WaitDone: %v", err)
	}
}

func TestCompiledInstructionsArePreparedStartedAndAcquired(t *testing.T) {
	cluster := connect(t)
	instructions := compile(t)

	if err := cluster.Prepare(t.Context(), instructions); err != nil {
		t.Fatalf("Prepare: %v", err)
	}
	if err := cluster.Start(t.Context(), instructions); err != nil {
		t.Fatalf("Start: %v", err)
	}
	if err := cluster.WaitDone(t.Context(), instructions, timeout); err != nil {
		t.Fatalf("WaitDone: %v", err)
	}

	for _, slot := range []uint32{qcmSlot, qrmSlot} {
		status, err := cluster.GetSequencerStatus(t.Context(), slot, sequencer)
		if err != nil || status.State != qblox.StateStopped {
			t.Errorf("slot %d: state %q, error %v", slot, status.State, err)
		}
	}
	acquisitions, err := cluster.GetAcquisitions(t.Context(), qrmSlot, sequencer)
	if err != nil {
		t.Fatalf("GetAcquisitions: %v", err)
	}
	if acquisition, ok := acquisitions["0"]; !ok || len(acquisition.Acquisition.Bins.AvgCnt) != 1 {
		t.Errorf("acquisitions %+v", acquisitions)
	}
}

func TestAScheduleThatCannotBeCompiledFailsWithItsKind(t *testing.T) {
	cases := []struct {
		name     string
		schedule string
		kind     control.ErrorKind
		text     string
	}{
		{"not JSON", "not json", control.InvalidInput, "timed schedule"},
		{"no repetitions", strings.Replace(schedule, `"repetitions": 4`, `"repetitions": 0`, 1), control.InvalidInput, "repetitions"},
		{"unknown port", strings.Replace(schedule, `"port": "q0:mw"`, `"port": "q9:mw"`, 1), control.InvalidInput, "q9:mw"},
		{"cubic interpolation of 3 samples", strings.Replace(schedule, `{"time": 2e-8, "name": "SquarePulse"`, `{"time": 1e-5, "name": "NumericalPulse", "samples": [0, 0.5, 0], "t_samples": [0, 1e-8, 2e-8], "interpolation": "cubic", "port": "q0:res", "clock": "q0.ro"}, {"time": 2e-8, "name": "SquarePulse"`, 1), control.InvalidInput, "4 samples or more"},
	}
	for _, testCase := range cases {
		t.Run(testCase.name, func(t *testing.T) {
			compiled, err := compileTexts(testCase.schedule, hardwareConfig)

			controlError := requireKind(t, err, testCase.kind)
			if !strings.Contains(controlError.Message, testCase.text) {
				t.Errorf("the message does not name %q: %s", testCase.text, controlError.Message)
			}
			if len(compiled.Clusters) != 0 || len(compiled.Generic) != 0 {
				t.Errorf("instructions were returned with the error")
			}
		})
	}
}

func TestAPortThroughAMixerSetsItsLocalOscillator(t *testing.T) {
	pulse := `{"name": "mixed", "clocks": {"q0.01": 5.1e9}, "operations": [
        {"time": 0, "name": "SquarePulse", "amplitude": 0.3, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"}]}`
	config := `{
        "hardware_description": {
            "cluster0": {"instrument_type": "Cluster", "ref": "internal", "modules": {"2": {"instrument_type": "QCM"}}},
            "lo0": {"instrument_type": "LocalOscillator", "power": 20},
            "iq0": {"instrument_type": "IQMixer"}},
        "hardware_options": {"modulation_frequencies": {"q0:mw-q0.01": {"interm_freq": 5e7}}},
        "connectivity": {"graph": [["cluster0.module2.complex_output_0", "iq0.if"], ["lo0.output", "iq0.lo"], ["iq0.rf", "q0:mw"]]}
    }`

	compiled, err := compileTexts(pulse, config)

	if err != nil {
		t.Fatalf("Compile: %v", err)
	}
	wanted := map[string]float64{"lo0.frequency": 5.05e9, "lo0.power": 20}
	if !reflect.DeepEqual(compiled.Generic, wanted) || len(compiled.Clusters) != 1 {
		t.Errorf("generic %v, with %d clusters", compiled.Generic, len(compiled.Clusters))
	}
	frequency := viewOf(t, compiled.Clusters[clusterName]).Modules[qcmSlot].Sequencers[0].Settings.ModulationFreq
	if frequency == nil || *frequency != 5e7 {
		t.Errorf("modulation frequency %v", frequency)
	}
	written, err := json.Marshal(compiled)
	if err != nil {
		t.Fatalf("Marshal: %v", err)
	}
	var read qblox.CompiledInstructions
	if err := json.Unmarshal(written, &read); err != nil {
		t.Fatalf("Unmarshal: %v", err)
	}
	if !sameInstructions(t, read, compiled) {
		t.Errorf("read back as %+v", read)
	}
	if plain, err := compileTexts(schedule, hardwareConfig); err != nil || len(plain.Generic) != 0 {
		t.Errorf("generic %v, error %v", plain.Generic, err)
	}
}

func TestAMixerThatTheModuleCalibratesIsCompiledIntoTheSettings(t *testing.T) {
	pulse := `{"name": "calibrated", "clocks": {"q0.01": 5.1e9}, "operations": [
        {"time": 0, "name": "SquarePulse", "amplitude": 0.3, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"}]}`
	config := `{
        "hardware_description": {"cluster0": {"instrument_type": "Cluster", "ref": "internal", "modules": {
            "2": {"instrument_type": "QCM_RF"}}}},
        "hardware_options": {
            "modulation_frequencies": {"q0:mw-q0.01": {"interm_freq": 5e7}},
            "mixer_corrections": {"q0:mw-q0.01": {"auto_lo_cal": "on_lo_freq_change", "auto_sideband_cal": "on_interm_freq_change"}}},
        "connectivity": {"graph": [["cluster0.module2.complex_output_1", "q0:mw"]]}
    }`

	compiled, err := compileTexts(pulse, config)

	if err != nil {
		t.Fatalf("Compile: %v", err)
	}
	module := viewOf(t, compiled.Clusters[clusterName]).Modules[qcmSlot]
	if module.Settings.Out0LoFreqCalTypeDefault != "off" || module.Settings.Out1LoFreqCalTypeDefault != "on_lo_freq_change" {
		t.Errorf("module settings %+v", module.Settings)
	}
	if calibration := module.Sequencers[0].Settings.AutoSidebandCal; calibration != "on_interm_freq_change" {
		t.Errorf("sideband calibration %q", calibration)
	}
}

func TestInstructionsForASlotWithoutAModuleAreInvalidInput(t *testing.T) {
	cluster := connect(t)
	view := viewOf(t, compile(t))
	modules := maps.Clone(view.Modules)
	modules[emptySlot] = modules[qcmSlot]
	delete(modules, qcmSlot)
	view.Modules = modules
	instructions, err := qblox.NewClusterInstructions(view)
	if err != nil {
		t.Fatalf("NewClusterInstructions: %v", err)
	}

	err = cluster.Prepare(t.Context(), instructions)

	controlError := requireKind(t, err, control.InvalidInput)
	if !strings.Contains(controlError.Message, "slot 7") {
		t.Errorf("the message does not name the slot: %s", controlError.Message)
	}
}

func TestInstructionsAfterCloseAreInvalidInput(t *testing.T) {
	cluster := connect(t)
	instructions := compile(t)
	cluster.Close()

	for name, err := range map[string]error{
		"Prepare":  cluster.Prepare(t.Context(), instructions),
		"Start":    cluster.Start(t.Context(), instructions),
		"WaitDone": cluster.WaitDone(t.Context(), instructions, timeout),
	} {
		controlError := requireKind(t, err, control.InvalidInput)
		if !strings.Contains(controlError.Message, "closed") {
			t.Errorf("%s: %s", name, controlError.Message)
		}
	}
}
