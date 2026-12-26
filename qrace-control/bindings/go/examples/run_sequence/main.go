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

// Runs a sequence file on one sequencer of a cluster and prints what it acquired.
//
//	go run ./examples/run_sequence 127.0.0.1:5025 4 0 ../../crates/interface/rust/examples/data/sequence.json
package main

import (
	"encoding/json"
	"fmt"
	"maps"
	"os"
	"slices"
	"strconv"
	"strings"
	"time"

	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
)

const (
	timeout = 10 * time.Second
	usage   = "usage: run_sequence <address> <slot> <sequencer> <sequence file>"
)

func main() {
	if err := run(os.Args[1:]); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

func run(arguments []string) error {
	if len(arguments) != 4 {
		return fmt.Errorf("invalid input: %s", usage)
	}
	slot, err := parseNumber(arguments[1])
	if err != nil {
		return err
	}
	sequencer, err := parseNumber(arguments[2])
	if err != nil {
		return err
	}
	sequence, err := readSequence(arguments[3])
	if err != nil {
		return err
	}

	cluster, err := qblox.Connect(arguments[0], timeout)
	if err != nil {
		return err
	}
	defer cluster.Close()
	modules, err := printCluster(cluster)
	if err != nil {
		return err
	}
	status, err := runSequence(cluster, slot, sequencer, sequence)
	if err != nil {
		return err
	}
	printStatus(slot, sequencer, status)
	if modules[slot].Model != "cluster_qrm" {
		return nil
	}
	return printAcquisitions(cluster, slot, sequencer)
}

// printCluster prints what the cluster is and holds, and returns its modules by slot.
func printCluster(cluster *qblox.Cluster) (map[uint32]qblox.Module, error) {
	identity, err := cluster.GetIdentity()
	if err != nil {
		return nil, err
	}
	modules, err := cluster.GetModules()
	if err != nil {
		return nil, err
	}
	fmt.Printf("Connected to %s %s (firmware %s)\n", identity.Manufacturer, identity.Model, identity.FirmwareVersion)
	for _, slot := range slices.Sorted(maps.Keys(modules)) {
		fmt.Printf("  slot %d: %s\n", slot, modules[slot].Model)
	}
	return modules, nil
}

// runSequence runs a sequence on one sequencer, and returns its status once it has stopped.
func runSequence(
	cluster *qblox.Cluster, slot, sequencer uint32, sequence qblox.Sequence,
) (qblox.SequencerStatus, error) {
	var none qblox.SequencerStatus
	if err := cluster.UploadSequence(slot, sequencer, sequence); err != nil {
		return none, err
	}
	if err := cluster.ArmSequencer(slot, sequencer); err != nil {
		return none, err
	}
	if err := cluster.StartSequencer(slot, sequencer); err != nil {
		return none, err
	}
	return cluster.WaitForSequencer(slot, sequencer, timeout)
}

// printStatus prints a sequencer's state and flags.
func printStatus(slot, sequencer uint32, status qblox.SequencerStatus) {
	flags := slices.Concat(status.InfoFlags, status.WarnFlags, status.ErrFlags)
	fmt.Printf("Sequencer %d in slot %d: %s (%s), flags: %s\n",
		sequencer, slot, status.State, status.Status, strings.Join(flags, ", "))
}

// printAcquisitions prints the integrated bins of what a sequencer acquired.
func printAcquisitions(cluster *qblox.Cluster, slot, sequencer uint32) error {
	acquisitions, err := cluster.GetAcquisitions(slot, sequencer)
	if err != nil {
		return err
	}
	for name, acquisition := range acquisitions {
		bins := acquisition.Acquisition.Bins
		fmt.Printf("%s (index %d): %d bins\n", name, acquisition.Index, len(bins.AvgCnt))
		fmt.Printf("  integration path0: %v\n", bins.Integration.Path0)
		fmt.Printf("  integration path1: %v\n", bins.Integration.Path1)
		fmt.Printf("  avg_cnt: %v\n", bins.AvgCnt)
	}
	return nil
}

func parseNumber(text string) (uint32, error) {
	number, err := strconv.ParseUint(text, 10, 32)
	if err != nil {
		return 0, fmt.Errorf("invalid input: '%s' is not a number; %s", text, usage)
	}
	return uint32(number), nil
}

// readSequence reads a sequence file of qblox-instruments.
func readSequence(path string) (qblox.Sequence, error) {
	var file qblox.SequenceView
	text, err := os.ReadFile(path)
	if err != nil {
		return qblox.Sequence{}, fmt.Errorf("invalid input: could not read '%s': %w", path, err)
	}
	if err := json.Unmarshal(text, &file); err != nil {
		return qblox.Sequence{}, fmt.Errorf("invalid input: '%s' is not a sequence file: %w", path, err)
	}
	return qblox.NewSequence(file.Program, file.Waveforms, file.Weights, file.Acquisitions)
}
