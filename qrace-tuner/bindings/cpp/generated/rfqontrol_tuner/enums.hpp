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

#include <stdexcept>

#include <rfqontrol_tuner.h>

#include "runtime.hpp"

namespace rfqontrol_tuner::generated {

/// How the text of a document is written. Defined alike in `rfqontrol.h` and `rfqontrol_twin.h`.
enum class RfqFormat {
    json = 0,
    yaml = 1,
    toml = 2,
};

template <>
struct Convert<RfqFormat> {
    using Native = ::RfqFormat;

    static ::RfqFormat to_native(RfqFormat value, Arena&) {
        switch (value) {
        case RfqFormat::json:
            return ::RFQ_FORMAT_JSON;
        case RfqFormat::yaml:
            return ::RFQ_FORMAT_YAML;
        case RfqFormat::toml:
            return ::RFQ_FORMAT_TOML;
        }
        throw std::invalid_argument("no value of RfqFormat is " + std::to_string(static_cast<int>(value)));
    }

    static RfqFormat from_native(::RfqFormat native) {
        return static_cast<RfqFormat>(native);
    }
};

/// Whether a node of a tune is starting or has ended.
enum class EventKind {
    started = 0,
    finished = 1,
};

template <>
struct Convert<EventKind> {
    using Native = ::RfqTunerEventKind;

    static ::RfqTunerEventKind to_native(EventKind value, Arena&) {
        switch (value) {
        case EventKind::started:
            return ::RFQ_TUNER_STARTED;
        case EventKind::finished:
            return ::RFQ_TUNER_FINISHED;
        }
        throw std::invalid_argument("no value of EventKind is " + std::to_string(static_cast<int>(value)));
    }

    static EventKind from_native(::RfqTunerEventKind native) {
        return static_cast<EventKind>(native);
    }
};

/// What a function did: `RFQ_TUNER_OK`, or why it failed, which `rfq_tuner_last_error_message` says.
enum class Status {
    ok = 0,
    /// An instrument could not be reached, or the connection broke.
    connection_error = 1,
    /// An instrument did not answer in time.
    timeout = 2,
    /// An instrument answered with something its protocol does not allow.
    protocol_error = 3,
    /// An instrument reported an error of its own.
    instrument_error = 4,
    /// An instrument, or something asked of it, is not supported.
    unsupported = 5,
    /// The caller passed a value that cannot be used.
    invalid_input = 6,
    /// A fault in rfqontrol-tuner itself.
    internal_error = 7,
    /// The caller stopped what was being done before it was done.
    stopped = 8,
    /// A file could not be read or written.
    io_error = 9,
    /// An analysis could not find what it looks for.
    analysis_failed = 10,
};

template <>
struct Convert<Status> {
    using Native = ::RfqTunerStatus;

    static ::RfqTunerStatus to_native(Status value, Arena&) {
        switch (value) {
        case Status::ok:
            return ::RFQ_TUNER_OK;
        case Status::connection_error:
            return ::RFQ_TUNER_CONNECTION_ERROR;
        case Status::timeout:
            return ::RFQ_TUNER_TIMEOUT;
        case Status::protocol_error:
            return ::RFQ_TUNER_PROTOCOL_ERROR;
        case Status::instrument_error:
            return ::RFQ_TUNER_INSTRUMENT_ERROR;
        case Status::unsupported:
            return ::RFQ_TUNER_UNSUPPORTED;
        case Status::invalid_input:
            return ::RFQ_TUNER_INVALID_INPUT;
        case Status::internal_error:
            return ::RFQ_TUNER_INTERNAL_ERROR;
        case Status::stopped:
            return ::RFQ_TUNER_STOPPED;
        case Status::io_error:
            return ::RFQ_TUNER_IO_ERROR;
        case Status::analysis_failed:
            return ::RFQ_TUNER_ANALYSIS_FAILED;
        }
        throw std::invalid_argument("no value of Status is " + std::to_string(static_cast<int>(value)));
    }

    static Status from_native(::RfqTunerStatus native) {
        return static_cast<Status>(native);
    }
};

}  // namespace rfqontrol_tuner::generated
