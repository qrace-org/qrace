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

// Compiles an OpenQASM 3 program for a cluster, runs it and counts what each bit measured.
//
//	go run ./examples/run_program 127.0.0.1:5025 \
//	    ../../crates/interface/rust/examples/data/program.qasm \
//	    ../../crates/interface/rust/examples/data/device_config.yaml \
//	    ../../crates/interface/rust/examples/data/hardware_config.json 1024
//
// The last argument is how many times the program is run; 1024 if left out.
package main

import (
	"errors"
	"fmt"
	"maps"
	"os"
	"slices"
	"strconv"
	"time"

	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
)

const (
	timeout      = 10 * time.Second
	defaultShots = 1024
	usage        = "usage: run_program <address> <program file> <device configuration file> " +
		"<hardware configuration file> [shots]"
)

func main() {
	if err := run(os.Args[1:]); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

func run(arguments []string) error {
	if len(arguments) != 4 && len(arguments) != 5 {
		return errors.New(usage)
	}
	shots := uint64(defaultShots)
	if len(arguments) == 5 {
		var err error
		if shots, err = strconv.ParseUint(arguments[4], 10, 32); err != nil {
			return errors.New(usage)
		}
	}
	address := arguments[0]
	program, err := os.ReadFile(arguments[1])
	if err != nil {
		return err
	}
	device, err := schedule.ReadDeviceConfig(arguments[2])
	if err != nil {
		return err
	}
	hardware, err := qblox.ReadHardwareConfig(arguments[3])
	if err != nil {
		return err
	}

	compiled, err := qblox.CompileProgram(string(program), device, hardware, uint32(shots))
	if err != nil {
		return err
	}
	if len(compiled.Clusters) != 1 {
		return errors.New("this example runs a program that uses exactly one cluster")
	}
	name := slices.Collect(maps.Keys(compiled.Clusters))[0]
	instructions := compiled.Clusters[name]
	fmt.Printf("%d shots on %s\n", shots, name)

	cluster, err := qblox.Connect(address, timeout)
	if err != nil {
		return err
	}
	defer cluster.Close()
	if err := cluster.Prepare(instructions); err != nil {
		return err
	}
	if err := cluster.Start(instructions); err != nil {
		return err
	}
	if err := cluster.WaitDone(instructions, timeout); err != nil {
		return err
	}
	results, err := cluster.GetResults(instructions)
	if err != nil {
		return err
	}
	for _, label := range slices.Sorted(maps.Keys(results)) {
		result := results[label]
		if result.Protocol != qblox.ThresholdedIQIntegration {
			fmt.Printf("%s: not a bit\n", label)
			continue
		}
		// A bit is 0 or 1 in each shot; a shot nothing was acquired in is NaN.
		zeros, ones := 0, 0
		for _, value := range result.Thresholded {
			switch value {
			case 0:
				zeros++
			case 1:
				ones++
			}
		}
		missing := len(result.Thresholded) - zeros - ones
		fmt.Printf("%s: %d zeros, %d ones, %d not measured\n", label, zeros, ones, missing)
	}
	return nil
}
