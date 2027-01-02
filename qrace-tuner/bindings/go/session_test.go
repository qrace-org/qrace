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

package tuner_test

import (
	"context"
	"encoding/json"
	"errors"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"strings"
	"sync"
	"testing"
	"time"

	"github.com/qrace-org/qrace-go/control"
	"github.com/qrace-org/qrace-go/control/qblox"
	"github.com/qrace-org/qrace-go/control/twin"
	"github.com/qrace-org/qrace-go/tuner"
)

const cluster = "cluster0"

var (
	chip      = filepath.Join("..", "..", "crates", "tuner", "tests", "chips", "two_transmons")
	resonator = filepath.Join("..", "..", "crates", "tuner", "tests", "data", "resonator_spectroscopy", "20240904-151511-375")
)

func TestNodesGivenRunInTheirOrderCalibratedOrNot(t *testing.T) {
	session := open(t, config(t))
	if _, err := session.Tune(t.Context(), "resonator_spectroscopy", nil); err != nil {
		t.Fatalf("Tune: %v", err)
	}
	var events []tuner.Progress

	nodes := []string{"resonator_spectroscopy", "qubit_01_spectroscopy", "resonator_spectroscopy"}
	runs, err := session.RunNodes(t.Context(), nodes, func(event tuner.Progress) { events = append(events, event) })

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
		_, err := session.RunNodes(t.Context(), nodes, nil)
		var tunerErr *tuner.Error
		if !errors.As(err, &tunerErr) || tunerErr.Kind != tuner.InvalidInput {
			t.Errorf("RunNodes(%v): %v", nodes, err)
		}
	}
}

func TestAQubitIsTunedAndEachNodeIsToldAsItStartsAndEnds(t *testing.T) {
	session := open(t, config(t))
	var events []tuner.Progress

	runs, err := session.Tune(t.Context(), "rabi_oscillations", func(event tuner.Progress) { events = append(events, event) })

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
		if started.Event != tuner.Started || finished.Event != tuner.Finished || started.Node != node || finished.Node != node {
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
	state := must(session.DeviceState())
	clocks := state.Transmons()["q06"]["clock_freqs"].(map[string]any)
	if clocks["f01"] != frequency || state.Statuses()["q06"]["rabi_oscillations"] != tuner.Calibrated {
		t.Errorf("device state: %+v, %+v", state.Transmons(), state.Statuses())
	}
	deviceFile, err := session.DeviceFile()
	if err != nil || !strings.Contains(deviceFile, "defcal") {
		t.Errorf("DeviceFile: %q, %v", deviceFile, err)
	}
}

func TestARunGivesItsDatasetOverItsAxes(t *testing.T) {
	run, err := open(t, config(t)).RunNode(t.Context(), "resonator_spectroscopy")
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
	device := strings.Replace(read(t, "device_config.toml"),
		"q06 = { VNA_frequency = 6.5006e9 }", "q06 = { VNA_frequency = 6.52e9 }", 1)
	config.DeviceConfig = must(tuner.ParseDeviceConfig(device, control.TOML))

	run, err := open(t, config).RunNode(t.Context(), "resonator_spectroscopy")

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

func TestAContextCancelledByTheProgressCallbackEndsTheTuneAfterItsNode(t *testing.T) {
	session := open(t, config(t))
	ctx, cancel := context.WithCancel(t.Context())

	runs, err := session.Tune(ctx, "rabi_oscillations", func(event tuner.Progress) {
		if event.Event == tuner.Finished {
			cancel()
		}
	})

	if !errors.Is(err, context.Canceled) {
		t.Fatalf("Tune: %v", err)
	}
	if len(runs) != 1 || runs[0].Node != "resonator_spectroscopy" || runs[0].Dataset == nil {
		t.Errorf("runs: %+v", runs)
	}
}

func TestAContextCancelledByAnotherGoroutineEndsATune(t *testing.T) {
	session := open(t, config(t))
	ctx, cancel := context.WithCancel(t.Context())
	started := make(chan struct{})
	var once sync.Once
	go func() {
		<-started
		cancel()
	}()

	_, err := session.Tune(ctx, "rabi_oscillations", func(tuner.Progress) { once.Do(func() { close(started) }) })

	if !errors.Is(err, context.Canceled) {
		t.Fatalf("Tune: %v", err)
	}
	if _, err := session.RunNode(t.Context(), "resonator_spectroscopy"); err != nil {
		t.Errorf("the session after the tune: %v", err)
	}
}

func TestACallStopsWaitingForTheOneInHandOnceItsContextIsDone(t *testing.T) {
	session := open(t, config(t))
	waiting, cancel := context.WithCancel(t.Context())
	refused := make(chan error, 1)
	var once sync.Once

	_, err := session.Tune(t.Context(), "resonator_spectroscopy", func(tuner.Progress) {
		once.Do(func() {
			go func() {
				_, err := session.RunNode(waiting, "resonator_spectroscopy")
				refused <- err
			}()
			cancel()
			if err := <-refused; !errors.Is(err, context.Canceled) {
				t.Errorf("RunNode: %v", err)
			}
		})
	})

	if err != nil {
		t.Errorf("Tune: %v", err)
	}
}

func TestACallToTheSessionFromItsProgressCallbackIsRefused(t *testing.T) {
	session := open(t, config(t))
	var refused error

	_, err := session.Tune(t.Context(), "resonator_spectroscopy", func(tuner.Progress) {
		if refused == nil {
			_, refused = session.DeviceState()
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
	setup := config(t)
	setup.Output = t.TempDir()
	session := open(t, setup)
	var nodes []string
	defer func() {
		if recovered := recover(); recovered != "stop here" {
			t.Errorf("recovered %v", recovered)
		}
		// The node in hand has run, so that nothing drives the instruments any more.
		if _, err := os.Stat(filepath.Join(setup.Output, "resonator_spectroscopy")); err != nil {
			t.Errorf("the panic went on before its node had run: %v", err)
		}
		if len(nodes) != 1 {
			t.Errorf("progress after the panic: %v", nodes)
		}
		if _, err := session.RunNode(t.Context(), "resonator_spectroscopy"); err != nil {
			t.Errorf("the session after the panic: %v", err)
		}
	}()

	_, _ = session.Tune(t.Context(), "rabi_oscillations", func(event tuner.Progress) {
		nodes = append(nodes, event.Node)
		panic("stop here")
	})
	t.Error("Tune returned")
}

func TestAConfigurationThatCannotBeUsedIsInvalidInput(t *testing.T) {
	good := config(t)
	for name, change := range map[string]func(*tuner.Config){
		"unknown qubit":      func(c *tuner.Config) { c.Qubits = []string{"q99"} },
		"no qubit":           func(c *tuner.Config) { c.Qubits = nil },
		"negative timeout":   func(c *tuner.Config) { c.Timeout = -time.Second },
		"no hardware":        func(c *tuner.Config) { c.HardwareConfig = qblox.HardwareConfig{} },
		"no device":          func(c *tuner.Config) { c.DeviceConfig = tuner.DeviceConfig{} },
		"zero byte":          func(c *tuner.Config) { c.Qubits = []string{"q06\x00"} },
		"no cluster":         func(c *tuner.Config) { c.Clusters = nil },
		"SPI port, no SPI":   func(c *tuner.Config) { c.SPIPort = "socket://127.0.0.1:1" },
		"unknown dependency": func(c *tuner.Config) { c.DependsOn = map[string][]string{"no_such_node": {"t1"}} },
	} {
		config := good
		change(&config)
		session, err := tuner.Open(t.Context(), config)
		if !errors.Is(err, &tuner.Error{Kind: tuner.InvalidInput}) {
			t.Errorf("%s: %v", name, err)
		}
		if name == "no hardware" && err.Error() != "invalid input: there is no HardwareConfig: read one with qblox.ReadHardwareConfig" {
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
		_, _ = session.Tune(t.Context(), "resonator_spectroscopy", func(event tuner.Progress) {
			if event.Event != tuner.Finished {
				return
			}
			go session.Close()
			time.Sleep(200 * time.Millisecond)
			_, refused = session.DeviceState()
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
	ctx, cancel := context.WithCancel(t.Context())

	_, err := session.Tune(ctx, "rabi_oscillations", func(event tuner.Progress) {
		if event.Event == tuner.Finished {
			cancel()
			session.Close()
		}
	})

	if !errors.Is(err, context.Canceled) {
		t.Errorf("Tune: %v", err)
	}
	if _, err := session.DeviceState(); err == nil || !strings.Contains(err.Error(), "closed") {
		t.Errorf("DeviceState: %v", err)
	}
}

func TestANilSessionIsClosed(t *testing.T) {
	var session *tuner.Session
	session.Close()
	for name, call := range map[string]func() error{
		"RunNode":     func() error { _, err := session.RunNode(t.Context(), "t1"); return err },
		"Tune":        func() error { _, err := session.Tune(t.Context(), "t1", nil); return err },
		"DeviceState": func() error { _, err := session.DeviceState(); return err },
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

	_, err := session.RunNode(t.Context(), "resonator_spectroscopy")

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
	session := open(t, configWithCoupler(t))

	runs, err := session.Tune(t.Context(), "resonator_spectroscopy_vs_current", nil)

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
	state := must(session.DeviceState())
	if state.Couplers()["q06_q07"]["control_resonator_crossing_points"] == nil {
		t.Errorf("device state: %+v", state.Couplers())
	}
}

func TestAProgramAndACurrentBeyondALimitFailBeforeTheyArePlayedOrSet(t *testing.T) {
	config := configWithCoupler(t)
	runLimited := func(limit, lower, node string) (*tuner.Run, error) {
		text := strings.Replace(read(t, "limits.toml"), limit, lower, 1)
		config.Limits = must(tuner.ParseLimits(text, control.TOML))
		session := open(t, config)
		defer session.Close()
		return session.RunNode(t.Context(), node)
	}

	within, err := runLimited("readout = 1.0", "readout = 1.0", "resonator_spectroscopy")
	_, program := runLimited("readout = 1.0", "readout = 0.01", "resonator_spectroscopy")
	_, current := runLimited("max_current = 3e-3", "max_current = 1e-6", "resonator_spectroscopy_vs_current")

	if err != nil || len(within.Failures) != 0 {
		t.Errorf("a node within its limits: %v, %v", within, err)
	}
	for name, err := range map[string]error{"max_amplitude": program, "max_current": current} {
		if !errors.Is(err, &tuner.Error{Kind: tuner.InvalidInput}) || !strings.Contains(err.Error(), name) {
			t.Errorf("%s: %v", name, err)
		}
	}
}

func TestACZIsTunedAndTheSeedFileOfTheBackendHoldsIt(t *testing.T) {
	session := open(t, configWithCoupler(t))

	runs, err := session.Tune(t.Context(), "cz_local_phases", nil)

	if err != nil || runs[len(runs)-1].Node != "cz_local_phases" {
		t.Fatalf("Tune: %v, %v", runs, err)
	}
	state := must(session.DeviceState())
	if status := state.Statuses()["q06_q07"]["cz_local_phases"]; status != tuner.Calibrated {
		t.Errorf("the CZ is %s", status)
	}
	if file := must(session.DeviceFile()); !strings.Contains(file, "defcal cz") {
		t.Errorf("the device file has no CZ: %s", file)
	}
	seed := must(state.CalibrationSeed())
	if !regexp.MustCompile(`full_name = "q06_q07"[^\[]*cz_pulse_duration_constant = `).MatchString(seed) {
		t.Errorf("the seed file has no CZ: %s", seed)
	}
}

func TestASessionStartsFromAnEarlierOnesDeviceState(t *testing.T) {
	config := config(t)
	first := open(t, config)
	if _, err := first.Tune(t.Context(), "resonator_spectroscopy", nil); err != nil {
		t.Fatalf("Tune: %v", err)
	}
	state := must(first.DeviceState())
	text := must(state.JSON())
	config.Start = must(tuner.ParseDeviceState(text, control.JSON))

	second := open(t, config)
	runs, err := second.Tune(t.Context(), "resonator_spectroscopy", nil)

	if err != nil || len(runs) != 0 {
		t.Errorf("Tune: %v, %v", runs, err)
	}
	if again := must(must(second.DeviceState()).JSON()); again != text {
		t.Errorf("the device state %s is not %s", again, text)
	}
}

func TestADocumentIsCheckedAsItIsMadeAndWrittenAsJSON(t *testing.T) {
	device := must(tuner.ReadDeviceConfig(filepath.Join(chip, "device_config.toml")))
	text := must(device.JSON())
	var value map[string]any
	if err := json.Unmarshal([]byte(text), &value); err != nil {
		t.Fatalf("Unmarshal: %v", err)
	}
	var written any
	if err := json.Unmarshal([]byte(must(must(tuner.ParseDeviceConfig(text, control.JSON)).JSON())), &written); err != nil || !reflect.DeepEqual(written, any(value)) {
		t.Errorf("a device configuration is not written as it was read: %v, %v", written, err)
	}
	marshalled, err := json.Marshal(struct{ Device tuner.DeviceConfig }{device})
	if err != nil || !strings.Contains(string(marshalled), "two_transmons") {
		t.Errorf("Marshal: %s, %v", marshalled, err)
	}
	state := must(tuner.ParseDeviceState(`{"cs": {"q06": {"t1": "not_calibrated"}}}`, control.JSON))
	if state.Statuses()["q06"]["t1"] != tuner.NotCalibrated {
		t.Errorf("statuses: %v", state.Statuses())
	}

	for name, err := range map[string]error{
		"device":    second(tuner.ParseDeviceConfig("[device]\nname = 5", control.TOML)),
		"YAML":      second(tuner.ParseDeviceConfig("device: {}", control.YAML)),
		"node":      second(tuner.ParseNodeConfig("t1 = 5", control.TOML)),
		"limits":    second(tuner.ParseLimits("max_current = 1.0", control.TOML)),
		"SPI":       second(tuner.ParseSPIConfig("[c]\nspi_module_number = 16\ndac_name = \"dac0\"", control.TOML)),
		"state":     second(tuner.ParseDeviceState(`{"cs": {"q06": {"t1": "done"}}}`, control.JSON)),
		"format":    second(tuner.ParseNodeConfig("", control.Format(7))),
		"extension": second(tuner.ReadNodeConfig("node_config.ini")),
	} {
		if !errors.Is(err, &tuner.Error{Kind: tuner.InvalidInput}) {
			t.Errorf("%s: %v", name, err)
		}
	}
	if _, err := (tuner.DeviceConfig{}).JSON(); !errors.Is(err, &tuner.Error{Kind: tuner.InvalidInput}) {
		t.Errorf("the zero value: %v", err)
	}
}

// read is the text of a file of the test chip.
func read(t *testing.T, name string) string {
	t.Helper()
	text, err := os.ReadFile(filepath.Join(chip, name))
	if err != nil {
		t.Fatalf("ReadFile: %v", err)
	}
	return string(text)
}

// must is what a call gives; a call that fails panics, which fails the test.
func must[T any](value T, err error) T {
	if err != nil {
		panic(err)
	}
	return value
}

// config starts the twin of the two-transmon test chip, and gives a session's configuration of
// its q06.
func config(t *testing.T) tuner.Config {
	t.Helper()
	config, _ := configWithRacks(t)
	return config
}

// configWithCoupler is config, of two qubits and their coupler, which the twin's SPI rack biases.
func configWithCoupler(t *testing.T) tuner.Config {
	t.Helper()
	config, racks := configWithRacks(t)
	config.Qubits = []string{"q06", "q07"}
	config.Couplers = []string{"q06_q07"}
	config.SPIConfig = must(tuner.ReadSPIConfig(filepath.Join(chip, "spi_config.toml")))
	config.SPIPort = racks["spi"]
	return config
}

// configWithRacks is config, with the twin's SPI racks by name.
func configWithRacks(t *testing.T) (tuner.Config, map[string]string) {
	t.Helper()
	chipOfTwin := must(twin.ReadChip(filepath.Join(chip, "chip.toml")))
	wiring := must(twin.ReadWiring(filepath.Join(chip, "wiring.toml")))
	started := must(twin.Start(chipOfTwin, wiring, twin.Options{Cluster: cluster}))
	t.Cleanup(started.Stop)
	addresses := must(started.Addresses())
	return tuner.Config{
		Qubits:         []string{"q06"},
		DeviceConfig:   must(tuner.ReadDeviceConfig(filepath.Join(chip, "device_config.toml"))),
		NodeConfig:     must(tuner.ReadNodeConfig(filepath.Join(chip, "node_config.toml"))),
		HardwareConfig: must(qblox.ReadHardwareConfig(filepath.Join(chip, "hardware.json"))),
		Clusters:       map[string]string{cluster: addresses.Cluster},
	}, addresses.Racks
}

// open opens a session, closed when the test ends.
func open(t *testing.T, config tuner.Config) *tuner.Session {
	t.Helper()
	session, err := tuner.Open(t.Context(), config)
	if err != nil {
		t.Fatalf("Open: %v", err)
	}
	t.Cleanup(session.Close)
	return session
}

// second is the error of a call that gives a value and an error.
func second[T any](_ T, err error) error {
	return err
}
