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

package qblox

import (
	"encoding/json"

	rfqontrol "github.com/chalmersnextlabs/rfqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/ffi"
)

// ModuleParameter names a setting of a module that is one number.
type ModuleParameter string

const (
	// OutputAttenuation is in decibels, a whole even number. RF modules only.
	OutputAttenuation ModuleParameter = "output_attenuation"
	// InputAttenuation is in decibels, a whole even number. RF readout modules only.
	InputAttenuation ModuleParameter = "input_attenuation"
	// InputGain is in decibels, a whole number. Baseband readout modules only.
	InputGain ModuleParameter = "input_gain"
	// DacOffset is in volts, on a baseband module's output.
	DacOffset ModuleParameter = "dac_offset"
	// OutputAmplifierOffset is in millivolts, on one path of an RF module's output: index 0
	// and 1 are output 0.
	OutputAmplifierOffset ModuleParameter = "output_amplifier_offset"
	// InputOffset is in volts, on a readout module's input.
	InputOffset ModuleParameter = "input_offset"
	// LoFrequency is in hertz, a whole number. RF modules only. A control module has
	// oscillator 0 for output 0 and 1 for output 1; a readout module has only oscillator 1.
	LoFrequency ModuleParameter = "lo_frequency"
	// LoEnabled is 1 if the local oscillator is on, else 0. RF modules only.
	LoEnabled ModuleParameter = "lo_enabled"
)

// ChannelMap is the outputs, or the inputs, a sequencer's paths are connected to: those of
// path 0 (I), then those of path 1 (Q). They are numbered as the module's converters are: on
// an RF module, output 0 is converters 0 and 1.
type ChannelMap [2][]uint32

// SetReferenceSource takes the 10 MHz reference from the cluster's own clock, or from its
// reference input.
func (c *Cluster) SetReferenceSource(isInternal bool) error {
	return c.run(func(handle *ffi.QbloxCluster) error { return handle.SetReferenceSource(isInternal) })
}

// SetModuleParameter sets a setting of a module. The index says which output, input or
// oscillator of the module.
func (c *Cluster) SetModuleParameter(slot uint32, parameter ModuleParameter, index uint32, value float64) error {
	return c.run(func(handle *ffi.QbloxCluster) error {
		return handle.SetModuleParameter(slot, string(parameter), index, value)
	})
}

// GetModuleParameter reads a setting of a module.
func (c *Cluster) GetModuleParameter(slot uint32, parameter ModuleParameter, index uint32) (float64, error) {
	var value float64
	err := c.run(func(handle *ffi.QbloxCluster) error {
		var err error
		value, err = handle.GetModuleParameter(slot, string(parameter), index)
		return err
	})
	return value, err
}

// GetSequencerConfig returns the whole configuration of a sequencer, as the cluster keeps it.
func (c *Cluster) GetSequencerConfig(slot, sequencer uint32) (map[string]any, error) {
	return query[map[string]any](c, func(handle *ffi.QbloxCluster) (string, error) {
		return handle.GetSequencerConfig(slot, sequencer)
	})
}

// UpdateSequencerConfig sets some values of a sequencer's configuration and leaves the rest as
// it is. Each key is a JSON pointer into the configuration, such as "/awg/0/nco/freq_hz", and
// its value is what to put there.
func (c *Cluster) UpdateSequencerConfig(slot, sequencer uint32, changes map[string]any) error {
	changesJSON, err := writeJSON("the changes", changes)
	if err != nil {
		return err
	}
	return c.run(func(handle *ffi.QbloxCluster) error {
		return handle.UpdateSequencerConfig(slot, sequencer, changesJSON)
	})
}

// GetChannelMap returns the outputs a sequencer's paths are connected to.
func (c *Cluster) GetChannelMap(slot, sequencer uint32) (ChannelMap, error) {
	return query[ChannelMap](c, func(handle *ffi.QbloxCluster) (string, error) {
		return handle.GetChannelMap(slot, sequencer)
	})
}

// SetChannelMap connects a sequencer's paths to the module's outputs; an empty map
// disconnects it.
func (c *Cluster) SetChannelMap(slot, sequencer uint32, channelMap ChannelMap) error {
	return c.run(func(handle *ffi.QbloxCluster) error {
		return handle.SetChannelMap(slot, sequencer, writeChannelMap(channelMap))
	})
}

// GetAcquisitionChannelMap returns the inputs a sequencer's acquisition paths are connected
// to. Readout modules only.
func (c *Cluster) GetAcquisitionChannelMap(slot, sequencer uint32) (ChannelMap, error) {
	return query[ChannelMap](c, func(handle *ffi.QbloxCluster) (string, error) {
		return handle.GetAcquisitionChannelMap(slot, sequencer)
	})
}

// SetAcquisitionChannelMap connects a sequencer's acquisition paths to the module's inputs.
// Readout modules only.
func (c *Cluster) SetAcquisitionChannelMap(slot, sequencer uint32, channelMap ChannelMap) error {
	return c.run(func(handle *ffi.QbloxCluster) error {
		return handle.SetAcquisitionChannelMap(slot, sequencer, writeChannelMap(channelMap))
	})
}

// GetScopeConfig returns the configuration of a readout module's scope, which records raw
// input.
func (c *Cluster) GetScopeConfig(slot uint32) (map[string]any, error) {
	return query[map[string]any](c, func(handle *ffi.QbloxCluster) (string, error) {
		return handle.GetScopeConfig(slot)
	})
}

// UpdateScopeConfig sets some values of a scope's configuration, as UpdateSequencerConfig does
// for a sequencer.
func (c *Cluster) UpdateScopeConfig(slot uint32, changes map[string]any) error {
	changesJSON, err := writeJSON("the changes", changes)
	if err != nil {
		return err
	}
	return c.run(func(handle *ffi.QbloxCluster) error { return handle.UpdateScopeConfig(slot, changesJSON) })
}

// GetIOChannelConfig returns the configuration of a channel of a QTM.
func (c *Cluster) GetIOChannelConfig(slot, channel uint32) (map[string]any, error) {
	return query[map[string]any](c, func(handle *ffi.QbloxCluster) (string, error) {
		return handle.GetIOChannelConfig(slot, channel)
	})
}

// UpdateIOChannelConfig sets some values of the configuration of a channel of a QTM and
// leaves the rest as it is. changes maps the name of a value, such as "out_mode", to what to
// set it to.
func (c *Cluster) UpdateIOChannelConfig(slot, channel uint32, changes map[string]any) error {
	changesJSON, err := writeJSON("the changes", changes)
	if err != nil {
		return err
	}
	return c.run(func(handle *ffi.QbloxCluster) error {
		return handle.UpdateIOChannelConfig(slot, channel, changesJSON)
	})
}

// GetIOChannelScopeData returns what the scope of a channel of a QTM recorded since it was
// last read: its level each nanosecond, or [kind, time] for each event, as the channel's
// "scope_mode" says.
func (c *Cluster) GetIOChannelScopeData(slot, channel uint32) ([]any, error) {
	return query[[]any](c, func(handle *ffi.QbloxCluster) (string, error) {
		return handle.GetIOChannelScopeData(slot, channel)
	})
}

// writeChannelMap writes a channel map as JSON; a path with no channels is an empty list.
func writeChannelMap(channelMap ChannelMap) string {
	paths := [2][]uint32{{}, {}}
	for index, channels := range channelMap {
		if channels != nil {
			paths[index] = channels
		}
	}
	// Lists of numbers are always written.
	text, _ := json.Marshal(paths)
	return string(text)
}

func writeJSON(what string, value any) (string, error) {
	if changes, ok := value.(map[string]any); ok && changes == nil {
		return "{}", nil
	}
	text, err := json.Marshal(value)
	if err != nil {
		return "", &rfqontrol.Error{
			Kind:    rfqontrol.InvalidInput,
			Message: "invalid input: " + what + " cannot be written as JSON: " + err.Error(),
		}
	}
	return string(text), nil
}
