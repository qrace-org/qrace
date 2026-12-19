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

// Package rfqontrol turns OpenQASM 3 programs into instructions for radio frequency
// controllers, and runs them. It wraps the rfqontrol library through its C ABI.
//
// The qblox package compiles a program for a Qblox cluster, with
// CompileProgram, and runs it. Each stage is a function of its own: Parse and
// ConvertToSchedule in the qasm package, CompileToDevice in the schedule package and Compile
// in the qblox package.
package rfqontrol

// ErrorKind is the broad cause of an Error, for callers that react differently to each.
type ErrorKind int32

const (
	// Connection: the instrument could not be reached, or the connection broke.
	Connection ErrorKind = iota + 1
	// Timeout: the instrument did not answer in time.
	Timeout
	// Protocol: the instrument answered with something its protocol does not allow.
	Protocol
	// Instrument: the instrument reported an error of its own.
	Instrument
	// Unsupported: the instrument, or something asked of it, is not supported.
	Unsupported
	// InvalidInput: the caller passed a value that cannot be used.
	InvalidInput
	// Internal: a fault in rfqontrol itself.
	Internal
	// Stopped: the caller stopped what was being done before it was done.
	Stopped
)

// String names the kind, as in "invalid input".
func (k ErrorKind) String() string {
	switch k {
	case Connection:
		return "connection"
	case Timeout:
		return "timeout"
	case Protocol:
		return "protocol"
	case Instrument:
		return "instrument"
	case Unsupported:
		return "unsupported"
	case InvalidInput:
		return "invalid input"
	case Internal:
		return "internal"
	case Stopped:
		return "stopped"
	default:
		return "unknown"
	}
}

// Error is what every failing call returns. Message starts with the kind, in words.
//
// Line and Column are where in the text of a program the failure is, both from 1 and the
// column in characters. They are 0 for a failure that is not at a place in a program: only
// parsing and converting one give a place.
type Error struct {
	Kind    ErrorKind
	Message string
	Line    int
	Column  int
}

func (e *Error) Error() string {
	return e.Message
}

// Is reports whether target is an *Error of the same kind, so that
// errors.Is(err, &rfqontrol.Error{Kind: rfqontrol.Timeout}) works.
func (e *Error) Is(target error) bool {
	other, ok := target.(*Error)
	return ok && other.Kind == e.Kind
}
