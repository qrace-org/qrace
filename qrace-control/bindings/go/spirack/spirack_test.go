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

package spirack_test

import (
	"context"
	"errors"
	"math"
	"strings"
	"testing"
	"time"

	"github.com/qrace-org/qrace-go/control"
	"github.com/qrace-org/qrace-go/control/internal/testutils"
	"github.com/qrace-org/qrace-go/control/spirack"
)

const (
	s4g     = 2
	d5a     = 4
	timeout = 5 * time.Second
)

// connect returns a rack with both modules added, closed when the test ends.
func connect(t *testing.T) *spirack.SpiRack {
	t.Helper()
	rack, err := spirack.Connect(t.Context(), testutils.StartSpiRackEmulator(t), timeout)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(rack.Close)
	if err := rack.AddSpiModule(t.Context(), s4g, spirack.S4g); err != nil {
		t.Fatal(err)
	}
	if err := rack.AddSpiModule(t.Context(), d5a, spirack.D5a); err != nil {
		t.Fatal(err)
	}
	return rack
}

func check(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func TestACurrentAndAVoltageAreSetAndReadBack(t *testing.T) {
	rack := connect(t)

	check(t, rack.SetCurrent(t.Context(), s4g, 1, 12.5e-3))
	check(t, rack.SetVoltage(t.Context(), d5a, 9, -1.0))

	current, err := rack.GetCurrent(t.Context(), s4g, 1)
	check(t, err)
	voltage, err := rack.GetVoltage(t.Context(), d5a, 9)
	check(t, err)
	untouched, err := rack.GetCurrent(t.Context(), s4g, 0)
	check(t, err)
	if math.Abs(current-12.5e-3) > 1e-12 || voltage != -1.0 || untouched != 0 {
		t.Errorf("current %v, voltage %v, another dac %v", current, voltage, untouched)
	}
	modules, err := rack.GetModules()
	check(t, err)
	if len(modules) != 2 || modules[s4g] != spirack.S4g || modules[d5a] != spirack.D5a {
		t.Errorf("the modules are %v", modules)
	}
}

// spiConfig has one coupler, on the S4g, with a quick ramp.
const spiConfig = `
[q0_q1]
spi_module_number = 2
dac_name = "dac1"
ramp_rate = 1.0
ramp_max_step = 1e-3
`

func TestACouplersCurrentIsSetByItsName(t *testing.T) {
	rack := connect(t)
	check(t, rack.AddCouplers(t.Context(), spiConfig))

	check(t, rack.SetCouplerCurrent(t.Context(), "q0_q1", 1.5e-3))

	current, err := rack.GetCouplerCurrent(t.Context(), "q0_q1")
	check(t, err)
	onDac, err := rack.GetCurrent(t.Context(), s4g, 1)
	check(t, err)
	if math.Abs(current-1.5e-3) > 1e-6 || onDac != current {
		t.Errorf("the coupler has %v, its dac %v", current, onDac)
	}
	err = rack.SetCouplerCurrent(t.Context(), "q0_q1", 4e-3)
	if !errors.Is(err, &control.Error{Kind: control.InvalidInput}) {
		t.Errorf("more than max_current gives %v", err)
	}
}

func TestTheControllerReportsItsVersionTemperatureAndBatteries(t *testing.T) {
	rack := connect(t)

	version, err := rack.GetFirmwareVersion(t.Context())
	check(t, err)
	temperature, err := rack.GetTemperature(t.Context())
	check(t, err)
	positive, negative, err := rack.GetBatteryVoltages(t.Context())
	check(t, err)

	if version != "v1.0" || temperature != 25.0 {
		t.Errorf("version %q, temperature %v", version, temperature)
	}
	if math.Abs(positive-6) > 2e-3 || math.Abs(negative+6) > 2e-3 {
		t.Errorf("batteries %v and %v", positive, negative)
	}
}

func TestASpanChangesAndKeepsTheValue(t *testing.T) {
	rack := connect(t)
	check(t, rack.SetVoltage(t.Context(), d5a, 0, 1.5))

	check(t, rack.SetSpan(t.Context(), d5a, 0, spirack.Range2VBi))

	span, err := rack.GetSpan(t.Context(), d5a, 0)
	check(t, err)
	voltage, err := rack.GetVoltage(t.Context(), d5a, 0)
	check(t, err)
	stepsize, err := rack.GetStepsize(t.Context(), d5a, 0)
	check(t, err)
	if span != spirack.Range2VBi || voltage != 1.5 || stepsize != 4.0/262144 {
		t.Errorf("span %v, voltage %v, stepsize %v", span, voltage, stepsize)
	}
	other, err := rack.GetSpan(t.Context(), s4g, 0)
	check(t, err)
	if other != spirack.RangeMaxBi {
		t.Errorf("the span of an S4g that was not changed is %v", other)
	}
}

func TestATypeAndASpanAreNamedInAnyCase(t *testing.T) {
	rack := connect(t)
	check(t, rack.AddSpiModule(t.Context(), 9, "s4G"))
	check(t, rack.SetSpan(t.Context(), d5a, 0, "RANGE_4v_BI"))

	span, err := rack.GetSpan(t.Context(), d5a, 0)
	check(t, err)
	modules, err := rack.GetModules()
	check(t, err)
	if span != spirack.Range4VBi || modules[9] != spirack.S4g {
		t.Errorf("span %v, modules %v", span, modules)
	}
}

func TestEverySpanIsReadBackAsItIsSet(t *testing.T) {
	rack := connect(t)
	for module, spans := range map[uint8][]spirack.Span{
		s4g: {spirack.RangeMaxUni, spirack.RangeMaxBi, spirack.RangeMinBi},
		d5a: {spirack.Range4VUni, spirack.Range4VBi, spirack.Range8VUni, spirack.Range8VBi, spirack.Range2VBi},
	} {
		for _, span := range spans {
			check(t, rack.SetSpan(t.Context(), module, 0, span))
			read, err := rack.GetSpan(t.Context(), module, 0)
			check(t, err)
			if read != span {
				t.Errorf("set %v and read %v", span, read)
			}
		}
	}
}

func TestARampTakesItsTime(t *testing.T) {
	rack := connect(t)
	ramp := spirack.Ramp{Rate: 10, MaxStep: 0.1}
	check(t, rack.SetRamp(d5a, 2, &ramp))

	start := time.Now()
	check(t, rack.SetVoltage(t.Context(), d5a, 2, 3.0))
	elapsed := time.Since(start)

	// 3 V at 10 V/s.
	if elapsed < 300*time.Millisecond || elapsed > 3*time.Second {
		t.Errorf("the ramp took %v", elapsed)
	}
	voltage, err := rack.GetVoltage(t.Context(), d5a, 2)
	check(t, err)
	if voltage != 3.0 {
		t.Errorf("the voltage is %v", voltage)
	}
	set, err := rack.GetRamp(d5a, 2)
	check(t, err)
	none, err := rack.GetRamp(d5a, 3)
	check(t, err)
	if set == nil || *set != ramp || none != nil {
		t.Errorf("the ramps are %v and %v", set, none)
	}
	check(t, rack.SetRamp(d5a, 2, nil))
	cleared, err := rack.GetRamp(d5a, 2)
	check(t, err)
	if cleared != nil {
		t.Errorf("a ramp that was taken off is %v", cleared)
	}
}

func TestARampIsStoppedOnceItsContextIsDone(t *testing.T) {
	rack := connect(t)
	// 40 mA at 20 mA a second: two seconds.
	check(t, rack.SetRamp(s4g, 0, &spirack.Ramp{Rate: 20e-3, MaxStep: 1e-4}))
	if rack.IsRamping() {
		t.Errorf("a ramp is under way before one was started")
	}
	ctx, cancel := context.WithCancel(t.Context())
	go func() {
		deadline := time.Now().Add(5 * time.Second)
		for !rack.IsRamping() && time.Now().Before(deadline) {
			time.Sleep(time.Millisecond)
		}
		time.Sleep(60 * time.Millisecond)
		cancel()
	}()

	start := time.Now()
	err := rack.SetCurrent(ctx, s4g, 0, 40e-3)
	elapsed := time.Since(start)

	if !errors.Is(err, context.Canceled) {
		t.Fatalf("the ramp ended with %v", err)
	}
	if elapsed > 500*time.Millisecond || rack.IsRamping() {
		t.Errorf("the ramp took %v, and is ramping: %v", elapsed, rack.IsRamping())
	}
	current, err := rack.GetCurrent(t.Context(), s4g, 0)
	check(t, err)
	if current <= 0 || current >= 10e-3 {
		t.Errorf("the current is %v", current)
	}
	// The rack is as usable as before.
	check(t, rack.SetRamp(s4g, 0, nil))
	check(t, rack.SetCurrent(t.Context(), s4g, 0, 0))
	rack.Close()
	if rack.IsRamping() {
		t.Errorf("a closed rack is ramping")
	}
}

func TestEveryDacGoesToZero(t *testing.T) {
	rack := connect(t)
	check(t, rack.SetCurrent(t.Context(), s4g, 3, -20e-3))
	check(t, rack.SetVoltage(t.Context(), d5a, 15, 3.5))

	check(t, rack.SetDacsZero(t.Context()))

	for dac := uint8(0); dac < 4; dac++ {
		if current, err := rack.GetCurrent(t.Context(), s4g, dac); err != nil || current != 0 {
			t.Errorf("dac %d of the S4g is at %v, %v", dac, current, err)
		}
	}
	for dac := uint8(0); dac < 16; dac++ {
		if voltage, err := rack.GetVoltage(t.Context(), d5a, dac); err != nil || voltage != 0 {
			t.Errorf("dac %d of the D5a is at %v, %v", dac, voltage, err)
		}
	}
}

func TestARackKeepsWhatItWasSetToBetweenConnections(t *testing.T) {
	port := testutils.StartSpiRackEmulator(t)
	first, err := spirack.Connect(t.Context(), port, timeout)
	check(t, err)
	check(t, first.AddSpiModule(t.Context(), d5a, spirack.D5a))
	check(t, first.SetVoltage(t.Context(), d5a, 3, 1.0))
	first.Close()

	second, err := spirack.Connect(t.Context(), port, timeout)
	check(t, err)
	defer second.Close()
	check(t, second.AddSpiModule(t.Context(), d5a, spirack.D5a))

	if voltage, err := second.GetVoltage(t.Context(), d5a, 3); err != nil || voltage != 1.0 {
		t.Errorf("the voltage is %v, %v", voltage, err)
	}
}

func TestWhatCannotBeDoneIsInvalidInput(t *testing.T) {
	rack := connect(t)
	cases := []struct {
		name    string
		call    func() error
		message string
	}{
		{"outside the span", func() error { return rack.SetCurrent(t.Context(), s4g, 0, 0.06) },
			"invalid input: 0.06 A is outside the span of dac 0 of module 2, 'range_max_bi', which is -0.05 A to 0.05 A"},
		{"a voltage on an S4g", func() error { return rack.SetVoltage(t.Context(), s4g, 0, 0) },
			"invalid input: module 2 is an S4g, which outputs currents, not voltages"},
		{"no module", func() error { _, err := rack.GetCurrent(t.Context(), 9, 0); return err },
			"invalid input: no module was added at address 9; add it with 'add_spi_module'"},
		{"no such dac", func() error { return rack.SetVoltage(t.Context(), d5a, 16, 0) },
			"invalid input: a D5a has dacs 0 to 15, not 16"},
		{"no such type", func() error { return rack.AddSpiModule(t.Context(), 5, "S5k") },
			`invalid input: "S5k" is not a module type; there are S4g and D5a`},
		{"added twice", func() error { return rack.AddSpiModule(t.Context(), s4g, spirack.S4g) },
			"invalid input: module 2 was already added, as an S4g"},
		{"another module's span", func() error { return rack.SetSpan(t.Context(), s4g, 0, spirack.Range4VBi) },
			"invalid input: 'range_4V_bi' is a span of a D5a; module 2 is an S4g, which has range_max_uni, range_max_bi, range_min_bi"},
		{"a ramp with no rate", func() error { return rack.SetRamp(s4g, 0, &spirack.Ramp{MaxStep: 1e-3}) },
			"invalid input: the 'rate' of a ramp is above 0, not 0"},
		{"not a number", func() error { return rack.SetCurrent(t.Context(), s4g, 0, math.NaN()) },
			"invalid input: NaN A is outside the span of dac 0 of module 2, 'range_max_bi', which is -0.05 A to 0.05 A"},
		{"no such span", func() error { return rack.SetSpan(t.Context(), s4g, 0, "wide") },
			`invalid input: "wide" is not a span; an S4g has range_max_uni, range_max_bi, range_min_bi and a D5a has range_4V_uni, range_4V_bi, range_8V_uni, range_8V_bi, range_2V_bi`},
	}
	for _, test := range cases {
		t.Run(test.name, func(t *testing.T) {
			err := test.call()

			var failure *control.Error
			if !errors.As(err, &failure) {
				t.Fatalf("the error is %v", err)
			}
			if failure.Kind != control.InvalidInput || failure.Message != test.message {
				t.Errorf("kind %v, message %q", failure.Kind, failure.Message)
			}
		})
	}
}

func TestAPortThatIsNotThereIsAConnectionError(t *testing.T) {
	rack, err := spirack.Connect(t.Context(), "/dev/qrace-control-no-such-port", timeout)

	if rack != nil || !errors.Is(err, &control.Error{Kind: control.Connection}) {
		t.Errorf("got %v and %v", rack, err)
	}
}

func TestARackTakesOneConnectionAtATime(t *testing.T) {
	port := testutils.StartSpiRackEmulator(t)
	first, err := spirack.Connect(t.Context(), port, timeout)
	if err != nil {
		t.Fatal(err)
	}

	second, err := spirack.Connect(t.Context(), port, timeout)

	if second != nil || !errors.Is(err, &control.Error{Kind: control.Connection}) {
		t.Errorf("got %v and %v", second, err)
	}
	first.Close()
	third, err := spirack.Connect(t.Context(), port, timeout)
	if err != nil {
		t.Fatal(err)
	}
	third.Close()
}

func TestARackOnASocketIsSetAndTakesOneConnectionAtATime(t *testing.T) {
	port := testutils.StartSpiRackEmulatorOnSocket(t)
	if !strings.HasPrefix(port, "socket://127.0.0.1:") {
		t.Fatalf("the port is %q", port)
	}
	rack, err := spirack.Connect(t.Context(), port, timeout)
	if err != nil {
		t.Fatal(err)
	}
	defer rack.Close()
	check(t, rack.AddSpiModule(t.Context(), d5a, spirack.D5a))
	check(t, rack.SetRamp(d5a, 2, &spirack.Ramp{Rate: 10, MaxStep: 0.1}))
	check(t, rack.SetVoltage(t.Context(), d5a, 2, 1.0))

	second, err := spirack.Connect(t.Context(), port, timeout)

	if second != nil || !errors.Is(err, &control.Error{Kind: control.Connection}) {
		t.Fatalf("got %v and %v", second, err)
	}
	if !strings.HasSuffix(err.Error(), "a rack takes one connection at a time") {
		t.Errorf("the message is %q", err.Error())
	}
	voltage, err := rack.GetVoltage(t.Context(), d5a, 2)
	check(t, err)
	if voltage != 1.0 {
		t.Errorf("the voltage is %v", voltage)
	}
	rack.Close()
	third, err := spirack.Connect(t.Context(), port, timeout)
	if err != nil {
		t.Fatal(err)
	}
	third.Close()
}

func TestASetToAnAddressWithNoModuleIsAProtocolError(t *testing.T) {
	rack := connect(t)
	if err := rack.AddSpiModule(t.Context(), 9, spirack.S4g); err != nil {
		t.Fatal(err)
	}

	err := rack.SetCurrent(t.Context(), 9, 0, 1e-3)

	if !errors.Is(err, &control.Error{Kind: control.Protocol}) {
		t.Errorf("the error is %v", err)
	}
}

func TestACallStopsWaitingForARampOnceItsContextIsDone(t *testing.T) {
	rack := connect(t)
	check(t, rack.SetRamp(s4g, 0, &spirack.Ramp{Rate: 20e-3, MaxStep: 1e-4}))
	ramping, stopRamp := context.WithCancel(t.Context())
	ramped := make(chan error)
	go func() { ramped <- rack.SetCurrent(ramping, s4g, 0, 40e-3) }()
	for !rack.IsRamping() {
		time.Sleep(time.Millisecond)
	}
	waiting, cancel := context.WithTimeout(t.Context(), 20*time.Millisecond)
	defer cancel()

	_, err := rack.GetTemperature(waiting)

	if !errors.Is(err, context.DeadlineExceeded) || !rack.IsRamping() {
		t.Errorf("the error is %v, and is ramping: %v", err, rack.IsRamping())
	}
	stopRamp()
	if err := <-ramped; !errors.Is(err, context.Canceled) {
		t.Errorf("the ramp ended with %v", err)
	}
}

func TestAClosedRackIsRefused(t *testing.T) {
	rack := connect(t)
	rack.Close()
	rack.Close()

	_, err := rack.GetTemperature(t.Context())

	var failure *control.Error
	if !errors.As(err, &failure) || failure.Message != "invalid input: the SPI rack is closed" {
		t.Errorf("the error is %v", err)
	}
}

func TestCallsFromSeveralGoroutinesAreMadeOneAtATime(t *testing.T) {
	rack := connect(t)
	done := make(chan error)
	for dac := uint8(0); dac < 16; dac++ {
		go func() {
			err := rack.SetVoltage(t.Context(), d5a, dac, float64(dac)/8)
			if err == nil {
				_, err = rack.GetVoltage(t.Context(), d5a, dac)
			}
			done <- err
		}()
	}
	for range 16 {
		check(t, <-done)
	}

	for dac := uint8(0); dac < 16; dac++ {
		if voltage, err := rack.GetVoltage(t.Context(), d5a, dac); err != nil || voltage != float64(dac)/8 {
			t.Errorf("dac %d is at %v, %v", dac, voltage, err)
		}
	}
}
