// This code is part of rfqontrol-tuner.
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
//
// Generated from the abi.json of rfqontrol_tuner by rfqontrol-bindgen. Do not edit.

#pragma once

#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>
#include <optional>
#include <string>
#include <vector>

#include <rfqontrol_tuner.h>

#include "enums.hpp"
#include "runtime.hpp"

namespace rfqontrol_tuner::generated {

/// What a sweep steps through. Its pointers are valid until what holds the dataset is freed.
struct Axis {
    std::optional<std::string> name{};
    std::vector<double> values{};
    /// Its attributes, a JSON object.
    std::optional<std::string> attributes{};
};

template <>
struct Convert<Axis> {
    using Native = ::RfqTunerAxis;

    static Axis from_native(const Native& native) {
        Axis value;
        value.name = generated::from_native<std::optional<std::string>>(native.name);
        value.values = read_array<double>(native.values, native.length);
        value.attributes = generated::from_native<std::optional<std::string>>(native.attributes);
        return value;
    }
};

/// A node of a tune starting, for its elements, or ending. Its pointers are valid until the tune's next event is
/// asked for.
struct Event {
    EventKind kind{};
    std::optional<std::string> node{};
    /// The qubits or couplers the node runs for, or ran for.
    std::vector<std::optional<std::string>> elements{};
};

template <>
struct Convert<Event> {
    using Native = ::RfqTunerEvent;

    static Event from_native(const Native& native) {
        Event value;
        value.kind = generated::from_native<EventKind>(native.kind);
        value.node = generated::from_native<std::optional<std::string>>(native.node);
        value.elements = read_array<std::optional<std::string>>(native.elements, native.element_count);
        return value;
    }
};

/// A value an analysis found, with its standard error if the fit gives one. `name` is valid until what holds
/// it is freed.
struct Fit {
    std::optional<std::string> name{};
    double value{};
    /// The standard error, if `has_error`.
    double error{};
    bool has_error{};
};

template <>
struct Convert<Fit> {
    using Native = ::RfqTunerFit;

    static Fit from_native(const Native& native) {
        Fit value;
        value.name = generated::from_native<std::optional<std::string>>(native.name);
        value.value = generated::from_native<double>(native.value);
        value.error = generated::from_native<double>(native.error);
        value.has_error = generated::from_native<bool>(native.has_error);
        return value;
    }
};

/// One element of a run: `RFQ_TUNER_OK` with a null `message`, or the status and the message of why it is not
/// calibrated. Its pointers are valid until the run is freed.
struct Outcome {
    std::optional<std::string> element{};
    Status status{};
    std::optional<std::string> message{};
};

template <>
struct Convert<Outcome> {
    using Native = ::RfqTunerOutcome;

    static Outcome from_native(const Native& native) {
        Outcome value;
        value.element = generated::from_native<std::optional<std::string>>(native.element);
        value.status = generated::from_native<Status>(native.status);
        value.message = generated::from_native<std::optional<std::string>>(native.message);
        return value;
    }
};

/// What was measured over the axes it names, in C order, the last axis varying fastest: `length` is the
/// product of their lengths. `imaginary` is null for a real variable. Its pointers are valid until what
/// holds the dataset is freed.
struct Variable {
    std::optional<std::string> name{};
    std::vector<std::optional<std::string>> axes{};
    std::vector<double> real{};
    std::vector<double> imaginary{};
    /// Its attributes, a JSON object.
    std::optional<std::string> attributes{};
};

template <>
struct Convert<Variable> {
    using Native = ::RfqTunerVariable;

    static Variable from_native(const Native& native) {
        Variable value;
        value.name = generated::from_native<std::optional<std::string>>(native.name);
        value.axes = read_array<std::optional<std::string>>(native.axes, native.axis_count);
        value.real = read_array<double>(native.real, native.length);
        value.imaginary = read_array<double>(native.imaginary, native.length);
        value.attributes = generated::from_native<std::optional<std::string>>(native.attributes);
        return value;
    }
};

}  // namespace rfqontrol_tuner::generated
