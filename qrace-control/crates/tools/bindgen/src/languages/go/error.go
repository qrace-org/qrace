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

package layer

import "errors"

// Error is what a call that failed returns.
type Error struct {
	Status Status
	// What the library says went wrong.
	Message string
	// Where in a program's text the failure is, from 1, or 0.
	Line, Column uint32
	// What a program is refused for, as JSON, if the library says it.
	Detail *string
}

func (e *Error) Error() string {
	return e.Message
}

func makeError(status Status, message string, line, column uint32, detail *string) error {
	return &Error{Status: status, Message: message, Line: line, Column: column, Detail: detail}
}

// makeInvalidArgument is the error of a value that the library was not given, as it cannot take it.
func makeInvalidArgument(message string) error {
	return errors.New(message)
}
