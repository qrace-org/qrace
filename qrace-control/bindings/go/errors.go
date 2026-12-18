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
// So far it runs hand-written sequences on a Qblox cluster: see the qblox package.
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
)

// Error is what every failing call returns. Message starts with the kind, in words.
type Error struct {
	Kind    ErrorKind
	Message string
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
