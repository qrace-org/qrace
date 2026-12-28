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

#pragma once

#include <cstdint>
#include <optional>
#include <stdexcept>
#include <string>

namespace rfqontrol_tuner {

/// What went wrong, as a program may want to tell them apart.
enum class ErrorKind {
    /// An instrument could not be reached, or the connection broke.
    connection,
    /// An instrument did not answer in time.
    timeout,
    /// An instrument answered with something its protocol does not allow.
    protocol,
    /// An instrument reported an error of its own.
    instrument,
    /// An instrument, or something asked of it, is not supported.
    unsupported,
    /// A value cannot be used.
    invalid_input,
    /// A fault of rfqontrol-tuner's own.
    internal_error,
    /// It was stopped before it was done.
    stopped,
    /// A file could not be read or written.
    io,
    /// An analysis did not find what it looks for.
    analysis_failed,
};

/// The library refused what it was asked, an instrument failed, or a node did not calibrate an element. `what()`
/// says why.
class Error : public std::runtime_error {
public:
    Error(const std::string& message, ErrorKind kind) : std::runtime_error(message), kind_(kind) {}

    ErrorKind kind() const {
        return kind_;
    }

private:
    ErrorKind kind_;
};

namespace detail {

/// The kind that a status of the C ABI stands for.
inline ErrorKind get_error_kind(std::int32_t status) {
    switch (status) {
    case 1: return ErrorKind::connection;
    case 2: return ErrorKind::timeout;
    case 3: return ErrorKind::protocol;
    case 4: return ErrorKind::instrument;
    case 5: return ErrorKind::unsupported;
    case 6: return ErrorKind::invalid_input;
    case 8: return ErrorKind::stopped;
    case 9: return ErrorKind::io;
    case 10: return ErrorKind::analysis_failed;
    default: return ErrorKind::internal_error;
    }
}

/// The error of a status of the C ABI, which the generated layer throws.
class LibraryError : public Error {
public:
    LibraryError(
        std::int32_t status,
        const std::string& message,
        std::uint32_t /* line */,
        std::uint32_t /* column */,
        const std::optional<std::string>& /* detail */)
        : Error(message, get_error_kind(status)) {}
};

}  // namespace detail

}  // namespace rfqontrol_tuner
