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

// Compiles a timed schedule for a cluster, runs it and prints what each acquisition measured.
//
//	go run ./examples/run_schedule 127.0.0.1:5025 \
//	    ../../crates/rfqontrol/examples/data/schedule.json \
//	    ../../crates/rfqontrol/examples/data/hardware_config.json
package main

import (
	"errors"
	"fmt"
	"maps"
	"math"
	"os"
	"slices"
	"strings"
	"time"

	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
)

const (
	timeout = 10 * time.Second
	usage   = "usage: run_schedule <address> <schedule file> <hardware configuration file>"
)

func main() {
	if err := run(os.Args[1:]); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

func run(arguments []string) error {
	if len(arguments) != 3 {
		return errors.New(usage)
	}
	address := arguments[0]
	schedule, err := os.ReadFile(arguments[1])
	if err != nil {
		return err
	}
	config, err := os.ReadFile(arguments[2])
	if err != nil {
		return err
	}

	compiled, err := qblox.Compile(string(schedule), string(config))
	if err != nil {
		return err
	}
	if len(compiled) != 1 {
		return errors.New("this example runs a schedule that uses exactly one cluster")
	}
	name := slices.Collect(maps.Keys(compiled))[0]
	instructions := compiled[name]
	for _, slot := range slices.Sorted(maps.Keys(instructions.Modules)) {
		sequencers := instructions.Modules[slot].Sequencers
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
	return printAcquisitions(cluster, instructions)
}

// printAcquisitions prints the first bin of each acquisition. A bin nothing was acquired into
// is NaN.
func printAcquisitions(cluster *qblox.Cluster, instructions qblox.ClusterInstructions) error {
	for _, slot := range slices.Sorted(maps.Keys(instructions.Modules)) {
		sequencers := instructions.Modules[slot].Sequencers
		for _, index := range slices.Sorted(maps.Keys(sequencers)) {
			mappings := sequencers[index].AcqHardwareMapping
			if len(mappings) == 0 {
				continue
			}
			acquired, err := cluster.GetAcquisitions(slot, index)
			if err != nil {
				return err
			}
			for _, mapping := range mappings {
				integration := acquired[fmt.Sprint(mapping.QbloxAcqIndex)].Acquisition.Bins.Integration
				fmt.Printf("%s: I = %v, Q = %v\n", mapping.AcqLabel,
					getBin(integration.Path0, mapping.QbloxAcqBin), getBin(integration.Path1, mapping.QbloxAcqBin))
			}
		}
	}
	return nil
}

func getBin(bins []float64, index uint32) float64 {
	if int(index) >= len(bins) {
		return math.NaN()
	}
	return bins[index]
}
