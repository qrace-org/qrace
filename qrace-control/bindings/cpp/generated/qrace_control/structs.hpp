// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.
//
// Generated from the abi.json of qrace_control by qrace-control-bindgen. Do not edit.

#pragma once

#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>
#include <optional>
#include <string>
#include <vector>

#include <qrace_control.h>

#include "enums.hpp"
#include "runtime.hpp"

namespace qrace_control::generated {

/// What one acquisition label measured. Its pointers are into an `QraceControlResults`, and valid until
/// that is freed; those of arrays a kind of values does not use are null, with a length of 0. A
/// value nothing was acquired for is NaN.
struct AcquisitionResult {
    /// The acquisition label, zero-terminated.
    std::optional<std::string> label{};
    AcquisitionProtocol protocol{};
    BinMode bin_mode{};
    /// How many repetitions the values hold: 1 if they were averaged into one.
    std::uint32_t repetitions{};
    ValuesKind kind{};
    /// The values, or the I of points in the IQ plane.
    std::vector<double> values{};
    /// The Q of points in the IQ plane, as many as `values`.
    std::vector<double> imaginary{};
    /// Of a distribution: each count of triggers, and how many repetitions had it.
    std::vector<std::uint32_t> counts{};
    std::vector<std::uint32_t> occurrences{};
    /// Of time traces: where each window's times end in `values`.
    std::vector<std::size_t> trace_ends{};
};

template <>
struct Convert<AcquisitionResult> {
    using Native = ::QraceControlAcquisitionResult;

    static Native to_native(const AcquisitionResult& value, Arena& arena) {
        Native native{};
        native.label = generated::to_native(value.label, arena);
        native.protocol = generated::to_native(value.protocol, arena);
        native.bin_mode = generated::to_native(value.bin_mode, arena);
        native.repetitions = generated::to_native(value.repetitions, arena);
        native.kind = generated::to_native(value.kind, arena);
        native.values = copy_array(value.values, arena);
        native.imaginary = copy_array(value.imaginary, arena);
        native.length = get_length("length", {value.values.size(), value.imaginary.size()});
        native.counts = copy_array(value.counts, arena);
        native.occurrences = copy_array(value.occurrences, arena);
        native.distribution_length = get_length("distribution_length", {value.counts.size(), value.occurrences.size()});
        native.trace_ends = copy_array(value.trace_ends, arena);
        native.trace_count = get_length("trace_count", {value.trace_ends.size()});
        return native;
    }

    static AcquisitionResult from_native(const Native& native) {
        AcquisitionResult value;
        value.label = generated::from_native<std::optional<std::string>>(native.label);
        value.protocol = generated::from_native<AcquisitionProtocol>(native.protocol);
        value.bin_mode = generated::from_native<BinMode>(native.bin_mode);
        value.repetitions = generated::from_native<std::uint32_t>(native.repetitions);
        value.kind = generated::from_native<ValuesKind>(native.kind);
        value.values = read_array<double>(native.values, native.length);
        value.imaginary = read_array<double>(native.imaginary, native.length);
        value.counts = read_array<std::uint32_t>(native.counts, native.distribution_length);
        value.occurrences = read_array<std::uint32_t>(native.occurrences, native.distribution_length);
        value.trace_ends = read_array<std::size_t>(native.trace_ends, native.trace_count);
        return value;
    }
};

/// Room for what a program acquires, by name.
struct AcquisitionSpec {
    /// Zero-terminated.
    std::optional<std::string> name{};
    std::uint32_t num_bins{};
    /// The number the program refers to it by, or null for the cluster to pick one.
    std::optional<std::uint32_t> index{};
};

template <>
struct Convert<AcquisitionSpec> {
    using Native = ::QraceControlAcquisitionSpec;

    static Native to_native(const AcquisitionSpec& value, Arena& arena) {
        Native native{};
        native.name = generated::to_native(value.name, arena);
        native.num_bins = generated::to_native(value.num_bins, arena);
        native.index = copy_optional(value.index, arena);
        return native;
    }
};

/// The outputs, or the inputs, a sequencer's paths are connected to: those of path 0 (I) and
/// those of path 1 (Q). A list of none may be null, with a length of 0.
struct ChannelMap {
    std::vector<std::uint32_t> path0{};
    std::vector<std::uint32_t> path1{};
};

template <>
struct Convert<ChannelMap> {
    using Native = ::QraceControlChannelMap;

    static Native to_native(const ChannelMap& value, Arena& arena) {
        Native native{};
        native.path0 = copy_array(value.path0, arena);
        native.path0_length = get_length("path0_length", {value.path0.size()});
        native.path1 = copy_array(value.path1, arena);
        native.path1_length = get_length("path1_length", {value.path1.size()});
        return native;
    }

    static ChannelMap from_native(const Native& native) {
        ChannelMap value;
        value.path0 = read_array<std::uint32_t>(native.path0, native.path0_length);
        value.path1 = read_array<std::uint32_t>(native.path1, native.path1_length);
        return value;
    }
};

/// A complex number.
struct Complex {
    double re{};
    double im{};
};

template <>
struct Convert<Complex> {
    using Native = ::QraceControlComplex;

    static Native to_native(const Complex& value, Arena& arena) {
        Native native{};
        native.re = generated::to_native(value.re, arena);
        native.im = generated::to_native(value.im, arena);
        return native;
    }
};

/// A value that replaces the device configuration's for one gate, by qblox-scheduler's name,
/// such as `amp180`. `kind`, an `QraceControlOverrideKind`, says which of the values it is.
struct DeviceOverride {
    /// Zero-terminated.
    std::optional<std::string> name{};
    std::uint32_t kind{};
    double number{};
    /// Zero-terminated, or null if `kind` is not `QRACE_CONTROL_OVERRIDE_TEXT`.
    std::optional<std::string> text{};
    bool flag{};
};

template <>
struct Convert<DeviceOverride> {
    using Native = ::QraceControlDeviceOverride;

    static Native to_native(const DeviceOverride& value, Arena& arena) {
        Native native{};
        native.name = generated::to_native(value.name, arena);
        native.kind = generated::to_native(value.kind, arena);
        native.number = generated::to_native(value.number, arena);
        native.text = generated::to_native(value.text, arena);
        native.flag = generated::to_native(value.flag, arena);
        return native;
    }
};

/// A cluster's answer to `*IDN?`. Its strings are the cluster handle's, valid until it is closed.
struct Identity {
    std::optional<std::string> manufacturer{};
    std::optional<std::string> model{};
    /// Null if the cluster did not report it.
    std::optional<std::string> serial{};
    /// Null if the cluster did not report it.
    std::optional<std::string> firmware_version{};
    /// The version of the SCPI command set the firmware speaks.
    std::uint32_t scpi_major{};
    std::uint32_t scpi_minor{};
};

template <>
struct Convert<Identity> {
    using Native = ::QraceControlIdentity;

    static Identity from_native(const Native& native) {
        Identity value;
        value.manufacturer = generated::from_native<std::optional<std::string>>(native.manufacturer);
        value.model = generated::from_native<std::optional<std::string>>(native.model);
        value.serial = generated::from_native<std::optional<std::string>>(native.serial);
        value.firmware_version = generated::from_native<std::optional<std::string>>(native.firmware_version);
        value.scpi_major = generated::from_native<std::uint32_t>(native.scpi_major);
        value.scpi_minor = generated::from_native<std::uint32_t>(native.scpi_minor);
        return value;
    }
};

/// A module in one of a cluster's slots.
struct Module {
    std::uint32_t slot{};
    /// As the cluster names it, e.g. `cluster_qcm`; the cluster handle's, valid until it is closed.
    std::optional<std::string> model{};
    bool is_rf{};
};

template <>
struct Convert<Module> {
    using Native = ::QraceControlModule;

    static Module from_native(const Native& native) {
        Module value;
        value.slot = generated::from_native<std::uint32_t>(native.slot);
        value.model = generated::from_native<std::optional<std::string>>(native.model);
        value.is_rf = generated::from_native<bool>(native.is_rf);
        return value;
    }
};

/// What one `output` is in each repetition. Its pointers are into an `QraceControlOutputs`, and valid
/// until that is freed.
struct Output {
    /// The name of the variable, zero-terminated.
    std::optional<std::string> name{};
    OutputType output_type{};
    /// The width in bits an int or a uint is declared with; 0 if none.
    std::uint32_t width{};
    /// None for one value; the size of a register of bits, or the dimensions of an array.
    std::vector<std::size_t> shape{};
    /// The values repetition by repetition, elements in the order of their indexes, the last
    /// changing first. One of these is set, by the type: `bools` for bool and bit, `integers`
    /// for int and uint, `floats` for float and angle. The others are null.
    std::vector<bool> bools{};
    std::vector<std::int64_t> integers{};
    std::vector<double> floats{};
};

template <>
struct Convert<Output> {
    using Native = ::QraceControlOutput;

    static Output from_native(const Native& native) {
        Output value;
        value.name = generated::from_native<std::optional<std::string>>(native.name);
        value.output_type = generated::from_native<OutputType>(native.output_type);
        value.width = generated::from_native<std::uint32_t>(native.width);
        value.shape = read_array<std::size_t>(native.shape, native.dimension_count);
        value.bools = read_array<bool>(native.bools, native.length);
        value.integers = read_array<std::int64_t>(native.integers, native.length);
        value.floats = read_array<double>(native.floats, native.length);
        return value;
    }
};

/// Where an operation goes: `rel_time` seconds from the point `ref_pt` of the operation
/// labelled `ref_op` to its own point `ref_pt_new`. All zero and null, it starts when the one
/// before it ends, or at the start of the schedule for the first.
struct Placement {
    /// The name others refer to it by, or null.
    std::optional<std::string> label{};
    double rel_time{};
    /// The label of the operation it is placed against, or null for the one before it.
    std::optional<std::string> ref_op{};
    /// An `QraceControlReferencePoint`, or 0 for the end.
    std::uint32_t ref_pt{};
    /// An `QraceControlReferencePoint`, or 0 for the start.
    std::uint32_t ref_pt_new{};
};

template <>
struct Convert<Placement> {
    using Native = ::QraceControlPlacement;

    static Native to_native(const Placement& value, Arena& arena) {
        Native native{};
        native.label = generated::to_native(value.label, arena);
        native.rel_time = generated::to_native(value.rel_time, arena);
        native.ref_op = generated::to_native(value.ref_op, arena);
        native.ref_pt = generated::to_native(value.ref_pt, arena);
        native.ref_pt_new = generated::to_native(value.ref_pt_new, arena);
        return native;
    }
};

/// The raw input of one path: samples between -1 and 1, averaged over `avg_cnt` traces.
struct ScopePath {
    std::vector<double> data{};
    bool is_out_of_range{};
    std::uint32_t avg_cnt{};
};

template <>
struct Convert<ScopePath> {
    using Native = ::QraceControlScopePath;

    static ScopePath from_native(const Native& native) {
        ScopePath value;
        value.data = read_array<double>(native.data, native.length);
        value.is_out_of_range = generated::from_native<bool>(native.is_out_of_range);
        value.avg_cnt = generated::from_native<std::uint32_t>(native.avg_cnt);
        return value;
    }
};

/// One named acquisition of a sequencer, in the layout qblox-instruments returns. Its pointers are
/// into an `QraceControlAcquisitions`, and valid until that is freed; an empty array is null, with a length
/// of 0. A bin nothing was acquired into is NaN, with an `avg_cnt` of 0.
struct Acquisition {
    /// Zero-terminated.
    std::optional<std::string> name{};
    std::uint32_t index{};
    ScopePath scope_path0{};
    ScopePath scope_path1{};
    /// The integrated input of each path, one value per bin.
    std::vector<double> integration_path0{};
    std::vector<double> integration_path1{};
    std::vector<double> threshold{};
    std::vector<std::uint32_t> avg_cnt{};
};

template <>
struct Convert<Acquisition> {
    using Native = ::QraceControlAcquisition;

    static Acquisition from_native(const Native& native) {
        Acquisition value;
        value.name = generated::from_native<std::optional<std::string>>(native.name);
        value.index = generated::from_native<std::uint32_t>(native.index);
        value.scope_path0 = generated::from_native<ScopePath>(native.scope_path0);
        value.scope_path1 = generated::from_native<ScopePath>(native.scope_path1);
        value.integration_path0 = read_array<double>(native.integration_path0, native.integration_path0_length);
        value.integration_path1 = read_array<double>(native.integration_path1, native.integration_path1_length);
        value.threshold = read_array<double>(native.threshold, native.threshold_length);
        value.avg_cnt = read_array<std::uint32_t>(native.avg_cnt, native.avg_cnt_length);
        return value;
    }
};

/// A sequencer's status. Its pointers are into an `QraceControlSequencerReport`, and valid until that is
/// freed; a list of no flags is null, with a count of 0.
struct SequencerStatus {
    SequencerStatuses status{};
    SequencerStates state{};
    /// Zero on firmware that reports none.
    std::int32_t exit_code{};
    std::vector<std::optional<std::string>> info_flags{};
    std::vector<std::optional<std::string>> warn_flags{};
    std::vector<std::optional<std::string>> err_flags{};
    /// Zero-terminated, and empty if there is nothing in it.
    std::optional<std::string> log{};
};

template <>
struct Convert<SequencerStatus> {
    using Native = ::QraceControlSequencerStatus;

    static SequencerStatus from_native(const Native& native) {
        SequencerStatus value;
        value.status = generated::from_native<SequencerStatuses>(native.status);
        value.state = generated::from_native<SequencerStates>(native.state);
        value.exit_code = generated::from_native<std::int32_t>(native.exit_code);
        value.info_flags = read_array<std::optional<std::string>>(native.info_flags, native.info_flag_count);
        value.warn_flags = read_array<std::optional<std::string>>(native.warn_flags, native.warn_flag_count);
        value.err_flags = read_array<std::optional<std::string>>(native.err_flags, native.err_flag_count);
        value.log = generated::from_native<std::optional<std::string>>(native.log);
        return value;
    }
};

/// A module that was added to an SPI rack, at its address.
struct SpiModule {
    std::uint8_t address{};
    SpiModuleType module_type{};
};

template <>
struct Convert<SpiModule> {
    using Native = ::QraceControlSpiModule;

    static SpiModule from_native(const Native& native) {
        SpiModule value;
        value.address = generated::from_native<std::uint8_t>(native.address);
        value.module_type = generated::from_native<SpiModuleType>(native.module_type);
        return value;
    }
};

/// The modules that were added to an SPI rack: the first `count` of `modules`, in the order of
/// their addresses.
struct SpiModules {
    std::vector<SpiModule> modules{};
};

template <>
struct Convert<SpiModules> {
    using Native = ::QraceControlSpiModules;

    static SpiModules from_native(const Native& native) {
        SpiModules value;
        value.modules = read_array<SpiModule>(native.modules, std::min<std::size_t>(native.count, 15));
        return value;
    }
};

/// One more place an operation may go: as `QraceControlPlacement`, from the operation labelled
/// `ref_schedulable`, or from the start of the schedule if it is null. The operation starts at
/// the latest of its places.
struct TimingConstraint {
    double rel_time{};
    std::optional<std::string> ref_schedulable{};
    std::uint32_t ref_pt{};
    std::uint32_t ref_pt_new{};
};

template <>
struct Convert<TimingConstraint> {
    using Native = ::QraceControlTimingConstraint;

    static Native to_native(const TimingConstraint& value, Arena& arena) {
        Native native{};
        native.rel_time = generated::to_native(value.rel_time, arena);
        native.ref_schedulable = generated::to_native(value.ref_schedulable, arena);
        native.ref_pt = generated::to_native(value.ref_pt, arena);
        native.ref_pt_new = generated::to_native(value.ref_pt_new, arena);
        return native;
    }
};

/// A waveform or a weight of a sequence, by name.
struct Waveform {
    /// Zero-terminated.
    std::optional<std::string> name{};
    /// The samples, each between -1 and 1; null if `length` is 0.
    std::vector<double> data{};
    /// The number the program refers to it by, or null for the cluster to pick one.
    std::optional<std::uint32_t> index{};
};

template <>
struct Convert<Waveform> {
    using Native = ::QraceControlWaveform;

    static Native to_native(const Waveform& value, Arena& arena) {
        Native native{};
        native.name = generated::to_native(value.name, arena);
        native.data = copy_array(value.data, arena);
        native.length = get_length("length", {value.data.size()});
        native.index = copy_optional(value.index, arena);
        return native;
    }
};

}  // namespace qrace_control::generated
