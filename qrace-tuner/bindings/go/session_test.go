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

package tuner_test

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"testing"
	"time"

	tuner "github.com/chalmersnextlabs/rfqontrol-tuner/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol-tuner/bindings/go/twin"
)

const cluster = "cluster0"

var (
	chip      = filepath.Join("..", "..", "crates", "rfqontrol-tuner", "tests", "chips", "two_transmons")
	resonator = filepath.Join("..", "..", "crates", "rfqontrol-tuner", "tests", "data", "resonator_spectroscopy", "20240904-151511-375")
)

func read(t *testing.T, name string) string {
	t.Helper()
	text, err := os.ReadFile(filepath.Join(chip, name))
	if err != nil {
		t.Fatalf("ReadFile: %v", err)
	}
	return string(text)
}

// config starts the twin of the two-transmon test chip, and gives a session's configuration of
// its q06.
func config(t *testing.T) tuner.Config {
	t.Helper()
	config, _ := configWithRacks(t)
	return config
}

// configWithRacks is config, with the twin's SPI racks by name.
func configWithRacks(t *testing.T) (tuner.Config, map[string]string) {
	t.Helper()
	started, err := twin.Start(read(t, "chip.toml"), read(t, "wiring.toml"), twin.Options{Cluster: cluster})
	if err != nil {
		t.Fatalf("Start: %v", err)
	}
	t.Cleanup(started.Stop)
	addresses, err := started.Addresses()
	if err != nil {
		t.Fatalf("Addresses: %v", err)
	}
	return tuner.Config{
		Qubits:         []string{"q06"},
		DeviceConfig:   read(t, "device_config.toml"),
		NodeConfig:     read(t, "node_config.toml"),
		HardwareConfig: []byte(read(t, "hardware.json")),
		Clusters:       map[string]string{cluster: addresses.Cluster},
	}, addresses.Racks
}

func open(t *testing.T, config tuner.Config) *tuner.Session {
	t.Helper()
	session, err := tuner.Open(config)
	if err != nil {
		t.Fatalf("Open: %v", err)
	}
	t.Cleanup(session.Close)
	return session
}

func TestNodesGivenRunInTheirOrderCalibratedOrNot(t *testing.T) {
	session := open(t, config(t))
	if _, err := session.Tune("resonator_spectroscopy", nil); err != nil {
		t.Fatalf("Tune: %v", err)
	}
	var events []tuner.Progress

	nodes := []string{"resonator_spectroscopy", "qubit_01_spectroscopy", "resonator_spectroscopy"}
	runs, err := session.RunNodes(nodes, func(event tuner.Progress) { events = append(events, event) })

	if err != nil {
		t.Fatalf("RunNodes: %v", err)
	}
	if len(runs) != len(nodes) || len(events) != 2*len(nodes) {
		t.Fatalf("%d runs and %d events", len(runs), len(events))
	}
	for i, node := range nodes {
		if runs[i].Node != node || runs[i].Dataset == nil || events[2*i].Node != node {
			t.Errorf("run %d: %+v", i, runs[i])
		}
	}
	for _, nodes := range [][]string{nil, {"no_such_node"}} {
		_, err := session.RunNodes(nodes, nil)
		var tunerErr *tuner.Error
		if !errors.As(err, &tunerErr) || tunerErr.Kind != tuner.InvalidInput {
			t.Errorf("RunNodes(%v): %v", nodes, err)
		}
	}
}

func TestAQubitIsTunedAndEachNodeIsToldAsItStartsAndEnds(t *testing.T) {
	session := open(t, config(t))
	var events []tuner.Progress

	runs, err := session.Tune("rabi_oscillations", func(event tuner.Progress) { events = append(events, event) })

	if err != nil {
		t.Fatalf("Tune: %v", err)
	}
	nodes := []string{"resonator_spectroscopy", "qubit_01_spectroscopy", "rabi_oscillations"}
	if len(runs) != len(nodes) || len(events) != 2*len(nodes) {
		t.Fatalf("%d runs and %d events", len(runs), len(events))
	}
	for i, node := range nodes {
		if runs[i].Node != node || runs[i].Dataset == nil || len(runs[i].Failures) != 0 {
			t.Errorf("run %d: %+v", i, runs[i])
		}
		started, finished := events[2*i], events[2*i+1]
		if started.Event != "started" || finished.Event != "finished" || started.Node != node || finished.Node != node {
			t.Errorf("events of %s: %+v, %+v", node, started, finished)
		}
		if strings.Join(finished.Elements, ",") != "q06" || finished.Run != runs[i] {
			t.Errorf("finished %s: %+v", node, finished)
		}
	}
	frequency := runs[1].Fits["q06"]["frequency"].Value
	if frequency < 3e9 || frequency > 7e9 {
		t.Errorf("frequency %g", frequency)
	}
	results, err := session.Results()
	if err != nil {
		t.Fatalf("Results: %v", err)
	}
	clocks := results.Transmons["q06"]["clock_freqs"].(map[string]any)
	if clocks["f01"] != frequency || results.Statuses["q06"]["rabi_oscillations"] != "calibrated" {
		t.Errorf("results: %+v", results)
	}
	deviceFile, err := session.DeviceFile()
	if err != nil || !strings.Contains(deviceFile, "defcal") {
		t.Errorf("DeviceFile: %q, %v", deviceFile, err)
	}
}

func TestARunGivesItsDatasetOverItsAxes(t *testing.T) {
	run, err := open(t, config(t)).RunNode("resonator_spectroscopy")
	if err != nil {
		t.Fatalf("RunNode: %v", err)
	}

	variable := run.Dataset.Variables["yq06"]
	if !variable.IsComplex() || variable.Real != nil {
		t.Fatalf("yq06 is not complex: %+v", variable)
	}
	points := 1
	for i, axis := range variable.Axes {
		if variable.Shape[i] != len(run.Dataset.Axes[axis].Values) {
			t.Errorf("axis %s: shape %v", axis, variable.Shape)
		}
		points *= variable.Shape[i]
	}
	if points < 2 || len(variable.Complex) != points {
		t.Errorf("%d values of shape %v", len(variable.Complex), variable.Shape)
	}
}

func TestAnElementThatIsNotCalibratedGivesWhy(t *testing.T) {
	config := config(t)
	config.Qubits = []string{"q06", "q07"}
	config.DeviceConfig = strings.Replace(config.DeviceConfig,
		"q06 = { VNA_frequency = 6.5006e9 }", "q06 = { VNA_frequency = 6.52e9 }", 1)

	run, err := open(t, config).RunNode("resonator_spectroscopy")

	if err != nil {
		t.Fatalf("RunNode: %v", err)
	}
	if _, ok := run.Fits["q07"]; !ok || len(run.Fits) != 1 {
		t.Errorf("fits: %+v", run.Fits)
	}
	failure := run.Failures["q06"]
	if failure == nil || !errors.Is(failure, &tuner.Error{Kind: tuner.AnalysisFailed}) || failure.Message == "" {
		t.Errorf("failure: %+v", failure)
	}
}

func TestAStopFromTheProgressCallbackEndsTheTuneAfterItsNode(t *testing.T) {
	session := open(t, config(t))

	runs, err := session.Tune("rabi_oscillations", func(event tuner.Progress) {
		if event.Event == "finished" {
			session.Stop()
		}
	})

	if !errors.Is(err, &tuner.Error{Kind: tuner.Stopped}) {
		t.Fatalf("Tune: %v", err)
	}
	if len(runs) != 1 || runs[0].Node != "resonator_spectroscopy" || runs[0].Dataset == nil {
		t.Errorf("runs: %+v", runs)
	}
}

func TestAStopFromAnotherGoroutineEndsATune(t *testing.T) {
	session := open(t, config(t))
	started := make(chan struct{})
	var once sync.Once
	go func() {
		<-started
		session.Stop()
	}()

	_, err := session.Tune("rabi_oscillations", func(tuner.Progress) { once.Do(func() { close(started) }) })

	if !errors.Is(err, &tuner.Error{Kind: tuner.Stopped}) {
		t.Fatalf("Tune: %v", err)
	}
}

func TestACallToTheSessionFromItsProgressCallbackIsRefused(t *testing.T) {
	session := open(t, config(t))
	var refused error

	_, err := session.Tune("resonator_spectroscopy", func(tuner.Progress) {
		if refused == nil {
			_, refused = session.ResultsJSON()
		}
	})

	if err != nil {
		t.Fatalf("Tune: %v", err)
	}
	if !errors.Is(refused, &tuner.Error{Kind: tuner.InvalidInput}) || !strings.Contains(refused.Error(), "progress called back") {
		t.Errorf("the call gave %v", refused)
	}
}

func TestAPanicInTheProgressCallbackStopsTheTuneAndGoesOn(t *testing.T) {
	session := open(t, config(t))
	var nodes []string
	defer func() {
		if recovered := recover(); recovered != "stop here" {
			t.Errorf("recovered %v", recovered)
		}
		if len(nodes) != 1 {
			t.Errorf("progress after the panic: %v", nodes)
		}
		if _, err := session.RunNode("resonator_spectroscopy"); err != nil {
			t.Errorf("the session after the panic: %v", err)
		}
	}()

	_, _ = session.Tune("rabi_oscillations", func(event tuner.Progress) {
		nodes = append(nodes, event.Node)
		panic("stop here")
	})
	t.Error("Tune returned")
}

func TestAConfigurationThatCannotBeUsedIsInvalidInput(t *testing.T) {
	good := config(t)
	for name, change := range map[string]func(*tuner.Config){
		"unknown qubit":    func(c *tuner.Config) { c.Qubits = []string{"q99"} },
		"negative timeout": func(c *tuner.Config) { c.Timeout = -time.Second },
		"hardware":         func(c *tuner.Config) { c.HardwareConfig = []byte("{not json") },
		"zero byte":        func(c *tuner.Config) { c.DeviceConfig += "\x00" },
	} {
		config := good
		change(&config)
		session, err := tuner.Open(config)
		if !errors.Is(err, &tuner.Error{Kind: tuner.InvalidInput}) {
			t.Errorf("%s: %v", name, err)
		}
		session.Close()
	}
}

func TestACallFromTheProgressCallbackWhileAnotherGoroutineClosesIsRefused(t *testing.T) {
	session := open(t, config(t))
	var refused error
	done := make(chan struct{})

	go func() {
		defer close(done)
		_, _ = session.Tune("resonator_spectroscopy", func(event tuner.Progress) {
			if event.Event != "finished" {
				return
			}
			go session.Close()
			time.Sleep(200 * time.Millisecond)
			_, refused = session.Results()
		})
	}()

	select {
	case <-done:
	case <-time.After(60 * time.Second):
		t.Fatal("the tune did not return")
	}
	if !errors.Is(refused, &tuner.Error{Kind: tuner.InvalidInput}) {
		t.Errorf("the call gave %v", refused)
	}
	deadline := time.Now().Add(10 * time.Second)
	for {
		_, err := session.DeviceFile()
		if err != nil && strings.Contains(err.Error(), "closed") {
			break
		}
		if time.Now().After(deadline) {
			t.Fatalf("the session is not closed: %v", err)
		}
		time.Sleep(10 * time.Millisecond)
	}
}

func TestACloseFromTheProgressCallbackClosesTheSessionAsTheTuneReturns(t *testing.T) {
	session := open(t, config(t))

	_, err := session.Tune("rabi_oscillations", func(event tuner.Progress) {
		if event.Event == "finished" {
			session.Stop()
			session.Close()
		}
	})

	if !errors.Is(err, &tuner.Error{Kind: tuner.Stopped}) {
		t.Errorf("Tune: %v", err)
	}
	if _, err := session.Results(); err == nil || !strings.Contains(err.Error(), "closed") {
		t.Errorf("Results: %v", err)
	}
}

func TestANilSessionIsClosed(t *testing.T) {
	var session *tuner.Session
	session.Stop()
	session.Close()
	for name, call := range map[string]func() error{
		"RunNode":     func() error { _, err := session.RunNode("t1"); return err },
		"Tune":        func() error { _, err := session.Tune("t1", nil); return err },
		"Results":     func() error { _, err := session.Results(); return err },
		"ResultsJSON": func() error { _, err := session.ResultsJSON(); return err },
		"DeviceFile":  func() error { _, err := session.DeviceFile(); return err },
	} {
		if err := call(); !errors.Is(err, &tuner.Error{Kind: tuner.InvalidInput}) {
			t.Errorf("%s: %v", name, err)
		}
	}
}

func TestAClosedSessionRefusesCalls(t *testing.T) {
	session := open(t, config(t))
	session.Close()
	session.Close()
	session.Stop()

	_, err := session.RunNode("resonator_spectroscopy")

	if !errors.Is(err, &tuner.Error{Kind: tuner.InvalidInput}) || !strings.Contains(err.Error(), "closed") {
		t.Errorf("RunNode: %v", err)
	}
}

func TestARecordedDatasetIsReadAndAnalysed(t *testing.T) {
	dataset, err := tuner.ReadDataset(resonator)
	if err != nil {
		t.Fatalf("ReadDataset: %v", err)
	}
	if len(dataset.Variables) == 0 {
		t.Fatalf("no variables")
	}
	for name, variable := range dataset.Variables {
		points := 1
		for _, length := range variable.Shape {
			points *= length
		}
		if len(variable.Real)+len(variable.Complex) != points {
			t.Errorf("%s: shape %v", name, variable.Shape)
		}
	}

	fits, err := tuner.Analyse("resonator_spectroscopy", resonator, "q06")
	if err != nil {
		t.Fatalf("Analyse: %v", err)
	}
	if fits["frequency"].Value < 6e9 {
		t.Errorf("fits: %+v", fits)
	}

	_, err = tuner.ReadDataset(filepath.Join(t.TempDir(), "missing"))
	if !errors.Is(err, &tuner.Error{Kind: tuner.IO}) {
		t.Errorf("a missing dataset: %v", err)
	}
}

func TestACouplersCrossingsAreFound(t *testing.T) {
	config, racks := configWithRacks(t)
	config.Qubits = []string{"q06", "q07"}
	config.Couplers = []string{"q06_q07"}
	config.SPIConfig = read(t, "spi_config.toml")
	config.SPIPort = racks["spi"]
	session := open(t, config)

	runs, err := session.Tune("resonator_spectroscopy_vs_current", nil)

	if err != nil {
		t.Fatalf("Tune: %v", err)
	}
	if len(runs) != 2 || runs[1].Node != "resonator_spectroscopy_vs_current" {
		t.Fatalf("runs: %+v", runs)
	}
	fits := runs[1].Fits["q06_q07"]
	if fits["control_resonator_crossing_points[]"].Value < 1 || fits["target_resonator_crossing_points[]"].Value < 1 {
		t.Errorf("fits: %+v", fits)
	}
	variable := runs[1].Dataset.Variables["yq06_q07_q06"]
	if variable.Axes[0] != "dc_currentsq06_q07_q06" || variable.Shape[0] != len(runs[1].Dataset.Axes[variable.Axes[0]].Values) {
		t.Errorf("variable: axes %v, shape %v", variable.Axes, variable.Shape)
	}
	results, err := session.Results()
	if err != nil {
		t.Fatalf("Results: %v", err)
	}
	if results.Couplers["q06_q07"]["control_resonator_crossing_points"] == nil {
		t.Errorf("results: %+v", results.Couplers)
	}
}
