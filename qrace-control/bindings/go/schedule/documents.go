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

package schedule

import (
	"encoding/json"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/ffi"
)

// The documents of this package are checked by the library where they are made, so that none
// that is wrong exists to be compiled: an attribute that a document does not have, one of the
// wrong type and one out of its range are rfqontrol.InvalidInput. They cannot change. The zero
// value of each is not a document, and is refused where one is wanted.
//
// They are the formats of qblox-scheduler, which has hundreds of attributes, so each holds what
// it read and is not a struct for every one of them. A Go value that marshals to JSON, such as
// a map or a struct of one's own, is made into one with the New function, text with Parse and a
// file with Read.

// DeviceConfig is a qblox-scheduler device configuration.
type DeviceConfig struct{ json string }

// ParseDeviceConfig reads the text of a device configuration, JSON or YAML.
func ParseDeviceConfig(text string) (DeviceConfig, error) {
	checked, err := ffi.ReadDocument(ffi.DeviceConfig, text)
	return DeviceConfig{checked}, err
}

// ReadDeviceConfig reads a device configuration from a file ending in .json, .yaml or .yml.
func ReadDeviceConfig(path string) (DeviceConfig, error) {
	text, err := ffi.ReadTextFile(path, ".json", ".yaml", ".yml")
	if err != nil {
		return DeviceConfig{}, err
	}
	return ParseDeviceConfig(text)
}

// NewDeviceConfig makes a device configuration of a value that marshals to its JSON.
func NewDeviceConfig(value any) (DeviceConfig, error) {
	text, err := marshal(value)
	if err != nil {
		return DeviceConfig{}, err
	}
	return ParseDeviceConfig(text)
}

// JSON is the configuration as JSON, or "" for the zero value.
func (config DeviceConfig) JSON() string { return config.json }

// MarshalJSON writes the configuration; the zero value is an error.
func (config DeviceConfig) MarshalJSON() ([]byte, error) { return marshalDocument(config.json) }

// UnmarshalJSON reads and checks a configuration.
func (config *DeviceConfig) UnmarshalJSON(text []byte) error {
	read, err := ParseDeviceConfig(string(text))
	*config = read
	return err
}

// Schedule is a schedule of gates and pulse-level operations: name, repetitions, clocks and
// operations.
type Schedule struct{ json string }

// ParseSchedule reads the JSON text of a schedule.
func ParseSchedule(text string) (Schedule, error) {
	checked, err := ffi.ReadDocument(ffi.Schedule, text)
	return Schedule{checked}, err
}

// ReadSchedule reads a schedule from a file ending in .json.
func ReadSchedule(path string) (Schedule, error) {
	text, err := ffi.ReadTextFile(path, ".json")
	if err != nil {
		return Schedule{}, err
	}
	return ParseSchedule(text)
}

// NewSchedule makes a schedule of a value that marshals to its JSON.
func NewSchedule(value any) (Schedule, error) {
	text, err := marshal(value)
	if err != nil {
		return Schedule{}, err
	}
	return ParseSchedule(text)
}

// JSON is the schedule as JSON, or "" for the zero value.
func (schedule Schedule) JSON() string { return schedule.json }

// MarshalJSON writes the schedule; the zero value is an error.
func (schedule Schedule) MarshalJSON() ([]byte, error) { return marshalDocument(schedule.json) }

// UnmarshalJSON reads and checks a schedule.
func (schedule *Schedule) UnmarshalJSON(text []byte) error {
	read, err := ParseSchedule(string(text))
	*schedule = read
	return err
}

// TimedSchedule is a schedule whose operations each have a time, the one a hardware
// configuration is compiled for.
type TimedSchedule struct{ json string }

// ParseTimedSchedule reads the JSON text of a timed schedule.
func ParseTimedSchedule(text string) (TimedSchedule, error) {
	checked, err := ffi.ReadDocument(ffi.TimedSchedule, text)
	return TimedSchedule{checked}, err
}

// ReadTimedSchedule reads a timed schedule from a file ending in .json.
func ReadTimedSchedule(path string) (TimedSchedule, error) {
	text, err := ffi.ReadTextFile(path, ".json")
	if err != nil {
		return TimedSchedule{}, err
	}
	return ParseTimedSchedule(text)
}

// NewTimedSchedule makes a timed schedule of a value that marshals to its JSON.
func NewTimedSchedule(value any) (TimedSchedule, error) {
	text, err := marshal(value)
	if err != nil {
		return TimedSchedule{}, err
	}
	return ParseTimedSchedule(text)
}

// JSON is the timed schedule as JSON, or "" for the zero value.
func (timed TimedSchedule) JSON() string { return timed.json }

// MarshalJSON writes the timed schedule; the zero value is an error.
func (timed TimedSchedule) MarshalJSON() ([]byte, error) { return marshalDocument(timed.json) }

// UnmarshalJSON reads and checks a timed schedule.
func (timed *TimedSchedule) UnmarshalJSON(text []byte) error {
	read, err := ParseTimedSchedule(string(text))
	*timed = read
	return err
}

func marshal(value any) (string, error) {
	text, err := json.Marshal(value)
	if err != nil {
		return "", &rfqontrol.Error{
			Kind:    rfqontrol.InvalidInput,
			Message: "invalid input: the value cannot be written as JSON: " + err.Error(),
		}
	}
	return string(text), nil
}

func marshalDocument(text string) ([]byte, error) {
	if text == "" {
		return nil, &rfqontrol.Error{
			Kind:    rfqontrol.InvalidInput,
			Message: "invalid input: the zero value is not a document: make one with Parse, Read or New",
		}
	}
	return []byte(text), nil
}
