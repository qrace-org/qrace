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

// Compiles a schedule for a cluster, runs it and prints what each acquisition measured.
//
//	go run ./examples/run_schedule 127.0.0.1:5025 \
//	    ../../crates/interface/rust/examples/data/schedule.json \
//	    ../../crates/interface/rust/examples/data/hardware_config.json
//
// The schedule is a timed schedule. With a device configuration as a last argument it is a
// schedule of gates:
//
//	go run ./examples/run_schedule 127.0.0.1:5025 \
//	    ../../crates/interface/rust/examples/data/gates.json \
//	    ../../crates/interface/rust/examples/data/hardware_config.json \
//	    ../../crates/interface/rust/examples/data/device_config.yaml
package main

import (
	"encoding/json"
	"errors"
	"fmt"
	"maps"
	"os"
	"slices"
	"strings"
	"time"

	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
)

const (
	timeout = 10 * time.Second
	usage   = "usage: run_schedule <address> <schedule file> <hardware configuration file> " +
		"[device configuration file]"
)

func main() {
	if err := run(os.Args[1:]); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

func run(arguments []string) error {
	if len(arguments) != 3 && len(arguments) != 4 {
		return errors.New(usage)
	}
	address := arguments[0]
	var timed schedule.TimedSchedule
	if len(arguments) == 4 {
		gates, err := schedule.ReadSchedule(arguments[1])
		if err != nil {
			return err
		}
		device, err := schedule.ReadDeviceConfig(arguments[3])
		if err != nil {
			return err
		}
		if timed, err = schedule.CompileToDevice(gates, device); err != nil {
			return err
		}
		if err := printOperations(timed); err != nil {
			return err
		}
	} else {
		var err error
		if timed, err = schedule.ReadTimedSchedule(arguments[1]); err != nil {
			return err
		}
	}
	config, err := qblox.ReadHardwareConfig(arguments[2])
	if err != nil {
		return err
	}

	compiled, err := qblox.Compile(timed, config)
	if err != nil {
		return err
	}
	if len(compiled.Clusters) != 1 {
		return errors.New("this example runs a schedule that uses exactly one cluster")
	}
	name := slices.Collect(maps.Keys(compiled.Clusters))[0]
	instructions := compiled.Clusters[name]
	view, err := instructions.View()
	if err != nil {
		return err
	}
	for _, slot := range slices.Sorted(maps.Keys(view.Modules)) {
		sequencers := view.Modules[slot].Sequencers
		for _, index := range slices.Sorted(maps.Keys(sequencers)) {
			sequencer := sequencers[index]
			fmt.Printf("%s, slot %d, sequencer %d: %s on %s, %d lines of Q1ASM\n",
				name, slot, index, sequencer.Settings.Port, sequencer.Settings.Clock,
				len(strings.Split(strings.TrimRight(sequencer.Sequence.Program, "\n"), "\n")))
		}
	}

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
	// A value nothing was acquired for is NaN.
	for _, label := range slices.Sorted(maps.Keys(results)) {
		if results[label].Protocol == qblox.ThresholdedIQIntegration {
			fmt.Printf("%s: %v\n", label, results[label].Thresholded)
		} else {
			fmt.Printf("%s: %v\n", label, results[label].IQ)
		}
	}
	return nil
}

// printOperations prints each operation of a timed schedule with its time.
func printOperations(schedule schedule.TimedSchedule) error {
	var timed struct {
		Operations []map[string]any `json:"operations"`
	}
	text, err := schedule.JSON()
	if err != nil {
		return err
	}
	if err := json.Unmarshal([]byte(text), &timed); err != nil {
		return err
	}
	for _, operation := range timed.Operations {
		seconds, _ := operation["time"].(float64)
		delete(operation, "time")
		fields, err := json.Marshal(operation)
		if err != nil {
			return err
		}
		fmt.Printf("%12.1f ns  %s\n", seconds*1e9, fields)
	}
	return nil
}
