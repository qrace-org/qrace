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
	"math"
	"path/filepath"
	"testing"
	"time"

	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
	sched "github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/twin"
)

const twinData = "../../../crates/rfqontrol-twin/tests/data/"

// heavySchedule is repetitions of a long numerical pulse, then readouts each acquired in a bin of
// its own every repetition, then a trace.
func heavySchedule(repetitions, readouts, samples int) map[string]any {
	wave := make([]any, samples)
	times := make([]float64, samples)
	for i := range samples {
		wave[i] = []float64{0.2 * math.Sin(float64(i)/40), 0}
		times[i] = float64(i) * 1e-9
	}
	operations := []any{map[string]any{
		"time": 0, "name": "NumericalPulse", "samples": wave, "t_samples": times,
		"port": "q0:res", "clock": "q0.ro",
	}}
	start := float64(samples)*1e-9 + 200e-9
	for k := range readouts {
		at := start + float64(k)*1.4e-6
		operations = append(operations,
			map[string]any{"time": at, "name": "SquarePulse", "amplitude": 0.05, "duration": 1.2e-6,
				"port": "q0:res", "clock": "q0.ro"},
			map[string]any{"time": at + 100e-9, "name": "IQIntegration", "duration": 1e-6, "acq_label": "m",
				"average_segment_repetitions": false, "port": "q0:res", "clock": "q0.ro"},
		)
	}
	at := start + float64(readouts)*1.4e-6
	operations = append(operations, map[string]any{
		"time": at, "name": "Trace", "duration": 16e-6, "acq_label": "trace", "port": "q0:res", "clock": "q0.tr",
	})
	return map[string]any{
		"name": "heavy", "repetitions": repetitions, "clocks": map[string]float64{"q0.ro": 6.4995e9, "q0.tr": 6.4995e9},
		"operations": operations,
	}
}

// TestTheCostOfAHeavyRunOnTheTwin times each step of a run with tens of thousands of bins and a
// trace, on the twin, and what reading the results as JSON would add. -v shows the times.
func TestTheCostOfAHeavyRunOnTheTwin(t *testing.T) {
	if testing.Short() {
		t.Skip("slow")
	}
	chip, err := twin.ReadChip(filepath.Join(twinData, "chip.toml"))
	if err != nil {
		t.Fatal(err)
	}
	wiring, err := twin.ReadWiring(filepath.Join(twinData, "wiring.toml"))
	if err != nil {
		t.Fatal(err)
	}
	seed := uint64(7)
	started, err := twin.Start(chip, wiring, twin.Options{Seed: &seed})
	if err != nil {
		t.Fatal(err)
	}
	defer started.Stop()
	addresses, err := started.Addresses()
	if err != nil {
		t.Fatal(err)
	}
	cluster, err := qblox.Connect(addresses.Cluster, time.Minute)
	if err != nil {
		t.Fatal(err)
	}
	defer cluster.Close()
	hardware, err := qblox.ReadHardwareConfig(filepath.Join(twinData, "hardware_config.json"))
	if err != nil {
		t.Fatal(err)
	}

	const repetitions, readouts = 500, 60
	steps := map[string]time.Duration{}
	timeStep := func(name string, step func() error) {
		t.Helper()
		begin := time.Now()
		if err := step(); err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		steps[name] += time.Since(begin)
	}
	var timed sched.TimedSchedule
	timeStep("read schedule", func() (err error) {
		timed, err = sched.NewTimedSchedule(heavySchedule(repetitions, readouts, 8000))
		return err
	})
	var compiled qblox.CompiledInstructions
	timeStep("compile", func() (err error) { compiled, err = qblox.Compile(timed, hardware); return err })
	instructions := compiled.Clusters["cluster"]
	timeStep("prepare", func() error { return cluster.Prepare(instructions) })
	timeStep("start", func() error { return cluster.Start(instructions) })
	timeStep("wait done", func() error { return cluster.WaitDone(instructions, 10*time.Minute) })
	var results map[string]qblox.AcquisitionResult
	timeStep("get results", func() (err error) { results, err = cluster.GetResults(instructions); return err })
	// What reading them as JSON took, before they were arrays.
	text, err := json.Marshal(results)
	if err != nil {
		t.Fatal(err)
	}
	timeStep("the same from JSON (Go)", func() (err error) { _, err = qblox.DecodeResults(string(text)); return err })

	if m := results["m"]; len(m.IQ) != repetitions*readouts || m.Repetitions != repetitions {
		t.Errorf("m holds %d values of %d repetitions", len(m.IQ), m.Repetitions)
	}
	if trace := results["trace"]; len(trace.IQ) != 16000 {
		t.Errorf("the trace holds %d values", len(trace.IQ))
	}
	for _, name := range []string{
		"read schedule", "compile", "prepare", "start", "wait done", "get results", "the same from JSON (Go)",
	} {
		t.Logf("%-24s %v", name, steps[name])
	}
	t.Logf("%d bins and a trace of %d points; %d bytes as JSON", len(results["m"].IQ), len(results["trace"].IQ), len(text))
}
