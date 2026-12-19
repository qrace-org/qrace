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

// Sets a current or a voltage on an SPI rack and reads it back.
//
//	go run ./examples/set_spi_rack /dev/ttys004 2 S4g 0 1.5e-3
//
// The arguments are the serial port, the address of the module, its type, the DAC and the
// value: amperes for an S4g, volts for a D5a.
package main

import (
	"errors"
	"fmt"
	"os"
	"strconv"
	"strings"
	"time"

	"github.com/chalmersnextlabs/rfqontrol/bindings/go/spirack"
)

const (
	timeout = time.Second
	usage   = "usage: set_spi_rack <port> <module address> <S4g or D5a> <dac> <value>"
)

func main() {
	if err := run(os.Args[1:]); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

func run(arguments []string) error {
	if len(arguments) != 5 {
		return errors.New(usage)
	}
	module, moduleErr := strconv.ParseUint(arguments[1], 10, 8)
	dac, dacErr := strconv.ParseUint(arguments[3], 10, 8)
	value, valueErr := strconv.ParseFloat(arguments[4], 64)
	if moduleErr != nil || dacErr != nil || valueErr != nil {
		return errors.New(usage)
	}
	address, number := uint8(module), uint8(dac)

	rack, err := spirack.Connect(arguments[0], timeout)
	if err != nil {
		return err
	}
	defer rack.Close()
	version, err := rack.GetFirmwareVersion()
	if err != nil {
		return err
	}
	temperature, err := rack.GetTemperature()
	if err != nil {
		return err
	}
	fmt.Printf("firmware %s, %v °C\n", version, temperature)
	if err := rack.AddSpiModule(address, spirack.ModuleType(arguments[2])); err != nil {
		return err
	}
	isCurrent := strings.EqualFold(arguments[2], string(spirack.S4g))
	get, set, unit := rack.GetVoltage, rack.SetVoltage, "V"
	if isCurrent {
		get, set, unit = rack.GetCurrent, rack.SetCurrent, "A"
	}
	span, err := rack.GetSpan(address, number)
	if err != nil {
		return err
	}
	stepsize, err := rack.GetStepsize(address, number)
	if err != nil {
		return err
	}
	fmt.Printf("span %s, in steps of %v %s\n", span, stepsize, unit)
	before, err := get(address, number)
	if err != nil {
		return err
	}
	if err := set(address, number, value); err != nil {
		return err
	}
	after, err := get(address, number)
	if err != nil {
		return err
	}
	fmt.Printf("dac %d of module %d: %v %s -> %v %s\n", number, address, before, unit, after, unit)
	return nil
}
