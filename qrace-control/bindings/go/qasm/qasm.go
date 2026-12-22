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

// Package qasm parses OpenQASM 3 programs and converts them to schedules.
package qasm

import (
	"encoding/json"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/ffi"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
)

// Options is what a program is given when it is converted.
type Options struct {
	// Inputs is the value of each input of the program, by its name: a whole number, a
	// float or a bool, or a slice of these for an array, with a slice in it for each
	// dimension after the first. A duration is a number of seconds.
	Inputs map[string]any `json:"inputs,omitempty"`
	// Includes is the text of each file the program includes, by the name it is included
	// as. The gate libraries stdgates.inc and qelib1.inc are known without being given.
	Includes map[string]string `json:"includes,omitempty"`
	// TimeStep is how long 1dt is, in seconds: the time step of the hardware the program
	// is for. At 0, a program that uses dt is rfqontrol.Unsupported.
	TimeStep float64 `json:"time_step,omitempty"`
}

// JSON is the options as the JSON text the library takes.
//
// It fails with rfqontrol.InvalidInput if an input is not a value JSON has.
func (options Options) JSON() (string, error) {
	text, err := json.Marshal(options)
	if err != nil {
		return "", &rfqontrol.Error{
			Kind:    rfqontrol.InvalidInput,
			Message: "invalid input: the options cannot be written: " + err.Error(),
		}
	}
	return string(text), nil
}

// Parse parses an OpenQASM 3 program and returns its syntax tree as JSON text, in the shape
// of the Python package openqasm3: each node an object with its type under "node".
//
// It fails with rfqontrol.InvalidInput, naming the line and the column, if the text is not a
// program.
func Parse(program string) (string, error) {
	if err := ffi.CheckTexts("program", program); err != nil {
		return "", err
	}
	return ffi.QasmParse(program)
}

// ConvertToSchedule converts an OpenQASM 3 program to a schedule of gates that is run once,
// which schedule.CompileToDevice takes.
//
// It fails with rfqontrol.InvalidInput if the program does not make sense, and with
// rfqontrol.Unsupported if it has what is not converted yet. Either names the line and the
// column.
func ConvertToSchedule(program string) (schedule.Schedule, error) {
	if err := ffi.CheckTexts("program", program); err != nil {
		return schedule.Schedule{}, err
	}
	text, err := ffi.ConvertToSchedule(program)
	if err != nil {
		return schedule.Schedule{}, err
	}
	return schedule.ParseSchedule(text)
}

// ConvertToScheduleWith converts an OpenQASM 3 program as ConvertToSchedule does, with the
// values of its inputs and the files it includes.
//
// It fails with rfqontrol.InvalidInput too if an input of the program is given no value, a
// value is given for an input it does not have, or it includes a file that is not given.
func ConvertToScheduleWith(program string, options Options) (schedule.Schedule, error) {
	if err := ffi.CheckTexts("program", program); err != nil {
		return schedule.Schedule{}, err
	}
	given, err := options.JSON()
	if err != nil {
		return schedule.Schedule{}, err
	}
	text, err := ffi.ConvertToScheduleWith(program, given)
	if err != nil {
		return schedule.Schedule{}, err
	}
	return schedule.ParseSchedule(text)
}
