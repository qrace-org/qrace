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

// Package input is what the packages share to read what they are given and what the libraries
// return: files of documents, JSON, and the errors of each. It calls no C.
package input

import (
	"bytes"
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"strings"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
)

// Invalid is an rfqontrol.InvalidInput, whose message starts with its kind as the library's do.
func Invalid(format string, arguments ...any) error {
	return &rfqontrol.Error{
		Kind:    rfqontrol.InvalidInput,
		Message: "invalid input: " + fmt.Sprintf(format, arguments...),
	}
}

// Internal is an rfqontrol.Internal, a fault in rfqontrol itself.
func Internal(format string, arguments ...any) error {
	return &rfqontrol.Error{
		Kind:    rfqontrol.Internal,
		Message: "internal error: " + fmt.Sprintf(format, arguments...),
	}
}

// ReadFile reads the text of a document and its format, by the extension of its path: .json,
// .yaml, .yml or .toml. The library refuses a format a document is not read from.
func ReadFile(path string) (string, rfqontrol.Format, error) {
	formats := map[string]rfqontrol.Format{
		".json": rfqontrol.JSON, ".yaml": rfqontrol.YAML, ".yml": rfqontrol.YAML, ".toml": rfqontrol.TOML,
	}
	format, ok := formats[strings.ToLower(filepath.Ext(path))]
	if !ok {
		return "", 0, Invalid("%s: %q is none of .json, .yaml, .yml and .toml", path, filepath.Ext(path))
	}
	text, err := os.ReadFile(path)
	if err != nil {
		return "", 0, Invalid("%s", err)
	}
	return string(text), format, nil
}

// Marshal writes a value as the JSON text the library reads.
func Marshal(what string, value any) (string, error) {
	text, err := json.Marshal(value)
	if err != nil {
		return "", Invalid("the %s cannot be written as JSON: %s", what, err)
	}
	return string(text), nil
}

// Decode reads JSON that the library wrote into a T, refusing an attribute that T lacks, so that a
// Go type that has fallen behind the library's is found, not ignored.
func Decode[T any](text []byte) (T, error) {
	var value T
	if err := DecodeInto(text, &value); err != nil {
		return value, Internal("the library returned JSON that cannot be read: %s", err)
	}
	return value, nil
}

// DecodeInto reads JSON into a value, refusing an attribute it lacks. It is for an UnmarshalJSON
// of one's own, whose decoder does not pass on DisallowUnknownFields.
func DecodeInto(text []byte, value any) error {
	decoder := json.NewDecoder(bytes.NewReader(text))
	decoder.DisallowUnknownFields()
	return decoder.Decode(value)
}
