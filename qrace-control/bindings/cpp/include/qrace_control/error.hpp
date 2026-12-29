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

#pragma once

#include <cstdint>
#include <optional>
#include <stdexcept>
#include <string>
#include <utility>

namespace qrace::control {

/// What went wrong, as a program may want to tell them apart.
enum class ErrorKind {
    /// An instrument could not be reached, or a twin could not listen.
    connection,
    /// An instrument took longer than it was given.
    timeout,
    /// An instrument answered what it should not have.
    protocol,
    /// An instrument says that something went wrong.
    instrument,
    /// What is asked is not supported.
    unsupported,
    /// A value cannot be used, or a program has a mistake in it.
    invalid_input,
    /// A fault of qrace-control's own.
    internal_error,
    /// It was stopped before it was done.
    stopped,
};

/// The library refused what it was asked, or an instrument failed. `what()` says why.
class Error : public std::runtime_error {
public:
    Error(
        const std::string& message,
        ErrorKind kind,
        std::uint32_t line = 0,
        std::uint32_t column = 0,
        std::optional<std::string> detail = std::nullopt)
        : std::runtime_error(message), kind_(kind), line_(line), column_(column), detail_(std::move(detail)) {}

    ErrorKind kind() const {
        return kind_;
    }

    /// The line of the program the mistake is at, from 1, or 0 if it is at none.
    std::uint32_t line() const {
        return line_;
    }

    /// The column of the line, from 1, or 0.
    std::uint32_t column() const {
        return column_;
    }

    /// What a program is refused for, as the text of JSON, if there is more to say than the message.
    const std::optional<std::string>& detail() const {
        return detail_;
    }

private:
    ErrorKind kind_;
    std::uint32_t line_;
    std::uint32_t column_;
    std::optional<std::string> detail_;
};

namespace detail {

/// The error of a status of the C ABI, which the generated layer throws.
class LibraryError : public Error {
public:
    LibraryError(
        std::int32_t status,
        const std::string& message,
        std::uint32_t line,
        std::uint32_t column,
        std::optional<std::string> detail)
        : Error(message, get_kind(status), line, column, std::move(detail)) {}

private:
    static ErrorKind get_kind(std::int32_t status) {
        switch (status) {
        case 1: return ErrorKind::connection;
        case 2: return ErrorKind::timeout;
        case 3: return ErrorKind::protocol;
        case 4: return ErrorKind::instrument;
        case 5: return ErrorKind::unsupported;
        case 6: return ErrorKind::invalid_input;
        case 8: return ErrorKind::stopped;
        default: return ErrorKind::internal_error;
        }
    }
};

/// The error of a status of the twin's C ABI, whose numbers are its own.
class TwinLibraryError : public Error {
public:
    TwinLibraryError(
        std::int32_t status,
        const std::string& message,
        std::uint32_t line,
        std::uint32_t column,
        std::optional<std::string> detail)
        : Error(message, get_kind(status), line, column, std::move(detail)) {}

private:
    static ErrorKind get_kind(std::int32_t status) {
        switch (status) {
        case 1: return ErrorKind::invalid_input;
        case 2: return ErrorKind::connection;
        default: return ErrorKind::internal_error;
        }
    }
};

}  // namespace detail

}  // namespace qrace::control
