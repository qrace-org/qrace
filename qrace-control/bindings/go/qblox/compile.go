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
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qasm"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
)

// HardwareConfig is a qblox-scheduler hardware configuration. It is checked by the library where
// it is made, so that none that is wrong exists to be compiled for: an attribute it does not
// have, one of the wrong type and one out of its range are rfqontrol.InvalidInput. It cannot
// change. The zero value is not a configuration, and is refused where one is wanted.
//
// It holds what it read, and is not a struct for each of the attributes of the format.
type HardwareConfig struct{ json string }

// ParseHardwareConfig reads the text of a hardware configuration, JSON or YAML.
func ParseHardwareConfig(text string) (HardwareConfig, error) {
	checked, err := ffi.ReadDocument(ffi.HardwareConfig, text)
	return HardwareConfig{checked}, err
}

// ReadHardwareConfig reads a hardware configuration from a file ending in .json, .yaml or .yml.
func ReadHardwareConfig(path string) (HardwareConfig, error) {
	text, err := ffi.ReadTextFile(path, ".json", ".yaml", ".yml")
	if err != nil {
		return HardwareConfig{}, err
	}
	return ParseHardwareConfig(text)
}

// NewHardwareConfig makes a hardware configuration of a value that marshals to its JSON, such
// as a map.
func NewHardwareConfig(value any) (HardwareConfig, error) {
	text, err := json.Marshal(value)
	if err != nil {
		return HardwareConfig{}, &rfqontrol.Error{
			Kind:    rfqontrol.InvalidInput,
			Message: "invalid input: the value cannot be written as JSON: " + err.Error(),
		}
	}
	return ParseHardwareConfig(string(text))
}

// JSON is the configuration as JSON, or "" for the zero value.
func (config HardwareConfig) JSON() string { return config.json }

// MarshalJSON writes the configuration; the zero value is an error.
func (config HardwareConfig) MarshalJSON() ([]byte, error) {
	if err := config.check(); err != nil {
		return nil, err
	}
	return []byte(config.json), nil
}

// UnmarshalJSON reads and checks a configuration.
func (config *HardwareConfig) UnmarshalJSON(text []byte) error {
	read, err := ParseHardwareConfig(string(text))
	*config = read
	return err
}

func (config HardwareConfig) check() error {
	if config.json == "" {
		return &rfqontrol.Error{
			Kind:    rfqontrol.InvalidInput,
			Message: "invalid input: the zero HardwareConfig is not a configuration: make one with Parse, Read or New",
		}
	}
	return nil
}

func checkSet(name string, document interface{ JSON() string }) error {
	if document.JSON() == "" {
		return &rfqontrol.Error{
			Kind:    rfqontrol.InvalidInput,
			Message: "invalid input: the zero " + name + " is not a document: make one with Parse, Read or New",
		}
	}
	return nil
}

// Compile compiles a timed schedule for the Qblox clusters of a hardware configuration, and
// returns each cluster's instructions by cluster name, with the settings of the local
// oscillators outside the clusters.
//
// It fails with rfqontrol.InvalidInput if the schedule cannot be played on the hardware, or if
// either is the zero value, and with rfqontrol.Unsupported if it needs what rfqontrol does not
// do yet.
func Compile(timed schedule.TimedSchedule, hardwareConfig HardwareConfig) (CompiledInstructions, error) {
	if err := checkSet("TimedSchedule", timed); err != nil {
		return CompiledInstructions{}, err
	}
	if err := hardwareConfig.check(); err != nil {
		return CompiledInstructions{}, err
	}
	text, err := ffi.QbloxCompile(timed.JSON(), hardwareConfig.JSON())
	if err != nil {
		return CompiledInstructions{}, err
	}
	return readJSON[CompiledInstructions](text)
}

// CompileProgram compiles an OpenQASM 3 program for the Qblox clusters of a hardware
// configuration, to be run repetitions times, and returns each cluster's instructions by
// cluster name.
//
// It fails with rfqontrol.InvalidInput if the program does not make sense or cannot be played
// on the hardware, and with rfqontrol.Unsupported if it needs what rfqontrol does not do yet.
// An error of the conversion names the line and the column of the program. One of a later
// stage has neither: it names an operation by its position in the timed schedule.
func CompileProgram(
	program string, deviceConfig schedule.DeviceConfig, hardwareConfig HardwareConfig, repetitions uint32,
) (CompiledInstructions, error) {
	return CompileProgramWith(program, deviceConfig, hardwareConfig, repetitions, qasm.Options{})
}

// CompileProgramWith compiles an OpenQASM 3 program as CompileProgram does, with the values
// of its inputs and the files it includes.
func CompileProgramWith(
	program string,
	deviceConfig schedule.DeviceConfig,
	hardwareConfig HardwareConfig,
	repetitions uint32,
	options qasm.Options,
) (CompiledInstructions, error) {
	if err := ffi.CheckTexts("program", program); err != nil {
		return CompiledInstructions{}, err
	}
	if err := checkSet("DeviceConfig", deviceConfig); err != nil {
		return CompiledInstructions{}, err
	}
	if err := hardwareConfig.check(); err != nil {
		return CompiledInstructions{}, err
	}
	given, err := options.JSON()
	if err != nil {
		return CompiledInstructions{}, err
	}
	text, err := ffi.CompileWith(program, deviceConfig.JSON(), hardwareConfig.JSON(), repetitions, given)
	if err != nil {
		return CompiledInstructions{}, err
	}
	return readJSON[CompiledInstructions](text)
}

// CompiledInstructions is everything needed to run a schedule.
type CompiledInstructions struct {
	// Clusters is each cluster's instructions, by cluster name.
	Clusters map[string]ClusterInstructions
	// Generic is what to set the local oscillators outside the clusters to, which rfqontrol
	// does not drive: by the name of the oscillator, a dot, and what is set, such as
	// "lo0.frequency" in hertz and "lo0.power". It is empty if no port is wired through one.
	Generic map[string]float64
}

// genericName is what the settings of the instruments rfqontrol does not drive are under.
const genericName = "generic"

// MarshalJSON writes the instructions as the library does: the clusters by name, and beside
// them "generic", if there are such settings.
func (compiled CompiledInstructions) MarshalJSON() ([]byte, error) {
	written := make(map[string]any, len(compiled.Clusters)+1)
	for name, cluster := range compiled.Clusters {
		written[name] = cluster
	}
	if len(compiled.Generic) > 0 {
		written[genericName] = compiled.Generic
	}
	return json.Marshal(written)
}

// UnmarshalJSON reads the instructions as the library writes them.
func (compiled *CompiledInstructions) UnmarshalJSON(text []byte) error {
	var entries map[string]json.RawMessage
	if err := json.Unmarshal(text, &entries); err != nil {
		return err
	}
	read := CompiledInstructions{
		Clusters: make(map[string]ClusterInstructions, len(entries)),
		Generic:  map[string]float64{},
	}
	for name, entry := range entries {
		if name == genericName {
			if err := json.Unmarshal(entry, &read.Generic); err != nil {
				return err
			}
			continue
		}
		var cluster ClusterInstructions
		if err := json.Unmarshal(entry, &cluster); err != nil {
			return err
		}
		read.Clusters[name] = cluster
	}
	*compiled = read
	return nil
}

// ClusterInstructions is everything one cluster needs to run a schedule.
type ClusterInstructions struct {
	// Repetitions is how many times the schedule is run.
	Repetitions uint32          `json:"repetitions"`
	Settings    ClusterSettings `json:"settings"`
	// Modules is by slot.
	Modules map[uint32]ModuleInstructions `json:"modules"`
}

type ClusterSettings struct {
	// ReferenceSource is "internal" or "external".
	ReferenceSource string `json:"reference_source"`
}

type ModuleInstructions struct {
	// InstrumentType is "QCM", "QRM", "QCM_RF" or "QRM_RF".
	InstrumentType string         `json:"instrument_type"`
	Settings       ModuleSettings `json:"settings"`
	// Sequencers is by sequencer index.
	Sequencers map[uint32]SequencerInstructions `json:"sequencers"`
}

// ModuleSettings are named as in qblox-scheduler. A setting that is nil is left as it is on
// the module.
type ModuleSettings struct {
	// Offsets are in volts on a baseband module and in millivolts on an RF module.
	OffsetCh0PathI *float64 `json:"offset_ch0_path_I"`
	OffsetCh0PathQ *float64 `json:"offset_ch0_path_Q"`
	OffsetCh1PathI *float64 `json:"offset_ch1_path_I"`
	OffsetCh1PathQ *float64 `json:"offset_ch1_path_Q"`
	// Gains and attenuations are in decibels.
	In0Gain *int64 `json:"in0_gain"`
	In1Gain *int64 `json:"in1_gain"`
	// Local oscillator frequencies are in hertz.
	Lo0Freq *float64 `json:"lo0_freq"`
	Lo1Freq *float64 `json:"lo1_freq"`
	Out0Att *int64   `json:"out0_att"`
	Out1Att *int64   `json:"out1_att"`
	In0Att  *int64   `json:"in0_att"`
	// When the module calibrates the leakage of the local oscillator of an output by itself:
	// "off", "on_lo_freq_change" or "on_lo_interm_freq_change".
	Out0LoFreqCalTypeDefault string `json:"out0_lo_freq_cal_type_default"`
	Out1LoFreqCalTypeDefault string `json:"out1_lo_freq_cal_type_default"`
}

type SequencerInstructions struct {
	Settings SequencerSettings `json:"settings"`
	Sequence Sequence          `json:"sequence"`
	// AcqHardwareMapping says where each acquisition of the schedule is on the sequencer.
	AcqHardwareMapping []AcquisitionMapping `json:"acq_hardware_mapping"`
}

// SequencerSettings are named as in qblox-scheduler.
type SequencerSettings struct {
	Port   string `json:"port"`
	Clock  string `json:"clock"`
	SyncEn bool   `json:"sync_en"`
	// ChannelName is the module channel the port is wired to, for example "complex_output_0".
	ChannelName string `json:"channel_name"`
	// ChannelNameMeasure is the input channel of a sequencer that acquires.
	ChannelNameMeasure     *string  `json:"channel_name_measure"`
	ConnectedOutputIndices []uint32 `json:"connected_output_indices"`
	ConnectedInputIndices  []uint32 `json:"connected_input_indices"`
	DefaultMarkers         uint32   `json:"default_markers"`
	NcoEn                  bool     `json:"nco_en"`
	// ModulationFreq is in hertz.
	ModulationFreq     *float64 `json:"modulation_freq"`
	InitOffsetAwgPathI float64  `json:"init_offset_awg_path_I"`
	InitOffsetAwgPathQ float64  `json:"init_offset_awg_path_Q"`
	InitGainAwgPathI   float64  `json:"init_gain_awg_path_I"`
	InitGainAwgPathQ   float64  `json:"init_gain_awg_path_Q"`
	// RealModeEnabled is whether a sequencer on a real output is in real mode.
	RealModeEnabled            bool     `json:"real_mode_enabled"`
	MixerCorrPhaseOffsetDegree *float64 `json:"mixer_corr_phase_offset_degree"`
	MixerCorrGainRatio         *float64 `json:"mixer_corr_gain_ratio"`
	// AutoSidebandCal is when the module calibrates the unwanted sideband of the sequencer by
	// itself: "off" or "on_interm_freq_change".
	AutoSidebandCal string `json:"auto_sideband_cal"`
	// IntegrationLengthAcq is in nanoseconds.
	IntegrationLengthAcq    *uint32  `json:"integration_length_acq"`
	ThresholdedAcqThreshold *float64 `json:"thresholded_acq_threshold"`
	// ThresholdedAcqRotation is in degrees.
	ThresholdedAcqRotation *float64 `json:"thresholded_acq_rotation"`
	// ThresholdedAcqTriggerWriteEn says whether the result of every acquisition is sent to
	// the trigger network, for a ConditionalOperation to play on.
	ThresholdedAcqTriggerWriteEn bool `json:"thresholded_acq_trigger_write_en"`
	// ThresholdedAcqTriggerWriteAddress is the address it is sent to, 1 to 15.
	ThresholdedAcqTriggerWriteAddress *uint32 `json:"thresholded_acq_trigger_write_address"`
	// ThresholdedAcqTriggerWriteInvert says whether a trigger is sent for a result of 0.
	ThresholdedAcqTriggerWriteInvert bool `json:"thresholded_acq_trigger_write_invert"`
	// ThresholdedAcqTriggerReadSettings is how the sequencer reads each address of the
	// trigger network that it plays on.
	ThresholdedAcqTriggerReadSettings map[uint32]TriggerReadSettings `json:"thresholded_acq_trigger_read_settings"`
	// NcoPropDelayComp is in nanoseconds.
	NcoPropDelayComp *int64 `json:"nco_prop_delay_comp"`
	// TtlAcqInputSelect is the real input whose triggers are counted, 0 or 1.
	TtlAcqInputSelect *uint32 `json:"ttl_acq_input_select"`
	// TtlAcqThreshold is what the input rises above to be a trigger, a fraction of its full
	// scale.
	TtlAcqThreshold *float64 `json:"ttl_acq_threshold"`
	// TtlAcqAutoBinIncrEn says whether a count of triggers is kept as a distribution.
	TtlAcqAutoBinIncrEn *bool `json:"ttl_acq_auto_bin_incr_en"`
	// Timetag is what a sequencer of a QTM has beside; nil on another module.
	Timetag *TimetagSettings `json:"timetag,omitempty"`
}

// TimetagSettings are the settings of the channel of a QTM that a sequencer is on.
type TimetagSettings struct {
	// AnalogThreshold is the volts above which an input is high.
	AnalogThreshold *float64 `json:"analog_threshold"`
	// TimeSource is which trigger of a window is its time tag: "first", "second" or "last".
	TimeSource *string `json:"time_source"`
	// TimeRef is what the time is counted from: "start", "end", "first", "timestamp" or
	// "port".
	TimeRef *string `json:"time_ref"`
	// TimeRefChannel is the channel whose first trigger the time is counted from, for the
	// TimeRef "port".
	TimeRefChannel *uint32 `json:"time_ref_channel"`
	// ScopeTraceType is what the scope of the channel records, if the sequencer acquires a
	// trace: "scope" for the level of the input, "timetag" for the times of the triggers.
	ScopeTraceType *string `json:"scope_trace_type"`
	// TraceAcqDuration is the nanoseconds a Trace lasts.
	TraceAcqDuration *uint32 `json:"trace_acq_duration"`
	// The address a trigger is sent to when a count is below the low threshold, and when it
	// is at or above the high one; 0 for none.
	ThresholdedAcqTriggerWriteAddressLow    uint32  `json:"thresholded_acq_trigger_write_address_low"`
	ThresholdedAcqTriggerWriteAddressHigh   uint32  `json:"thresholded_acq_trigger_write_address_high"`
	ThresholdedAcqTriggerWriteThresholdLow  *uint32 `json:"thresholded_acq_trigger_write_threshold_low"`
	ThresholdedAcqTriggerWriteThresholdHigh *uint32 `json:"thresholded_acq_trigger_write_threshold_high"`
}

// TriggerReadSettings says when a sequencer takes an address of the trigger network to have
// triggered.
type TriggerReadSettings struct {
	// ThresholdedAcqTriggerInvert says whether it has triggered when fewer triggers were
	// counted than the count, and not when as many or more were.
	ThresholdedAcqTriggerInvert bool `json:"thresholded_acq_trigger_invert"`
	// ThresholdedAcqTriggerCount is how many triggers are counted before it has triggered.
	ThresholdedAcqTriggerCount uint32 `json:"thresholded_acq_trigger_count"`
}

// AcquisitionMapping says where an acquisition of the schedule is on its sequencer.
type AcquisitionMapping struct {
	AcqLabel string `json:"acq_label"`
	// Protocol is "SSBIntegrationComplex", "NumericalSeparatedWeightedIntegration",
	// "ThresholdedIQIntegration", "Trace", "TriggerCount" or "ThresholdedTriggerCount".
	Protocol string `json:"protocol"`
	// QbloxAcqIndex is the acquisition's index on the sequencer, and its name there as text.
	QbloxAcqIndex uint32 `json:"qblox_acq_index"`
	// BinMode is "average", "append" or, for a distribution of counts of triggers,
	// "distribution".
	BinMode string `json:"bin_mode"`
	// QbloxAcqBin is the bin of the first repetition; a trace has no bins.
	QbloxAcqBin uint32 `json:"qblox_acq_bin"`
	// BinsPerRepetition is, in "append" mode, how far apart the bins of successive
	// repetitions are. It is 0 otherwise.
	BinsPerRepetition uint32 `json:"bins_per_repetition"`
	// CountThreshold is, of a ThresholdedTriggerCount, what count is a 1. It is nil otherwise.
	CountThreshold *CountThreshold `json:"count_threshold,omitempty"`
}

// CountThreshold is the count of triggers that a thresholded count is 1 for.
type CountThreshold struct {
	Threshold uint32 `json:"threshold"`
	// Condition is "greater_than_equal_to" if 1 is that many triggers or more, and
	// "less_than" if it is fewer.
	Condition string `json:"condition"`
}
