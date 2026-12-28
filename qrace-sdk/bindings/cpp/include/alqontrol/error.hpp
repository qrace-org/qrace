// This code is part of alqontrol.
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

#include <alqontrol.h>

namespace alqontrol {

/// What went wrong in a call the library refused.
enum class ErrorKind {
    /// A server could not be reached, or the connection broke.
    connection_error,
    /// A server did not answer in time.
    timeout,
    /// A server or a quantum computer reported a failure of its own, such as a job that failed.
    backend_error,
    /// A value cannot be used, or a program has a mistake in it.
    invalid_input,
    /// What is asked is not supported.
    unsupported,
    /// A fault of alqontrol's own.
    internal_error,
};

/// The library refused what it was asked. `what()` says why.
class Error : public std::runtime_error {
public:
    /// Makes an error of its message, its kind and where in a program the mistake is.
    Error(const std::string& message, ErrorKind kind, std::uint32_t line = 0, std::uint32_t column = 0)
        : std::runtime_error(message), kind_(kind), line_(line), column_(column) {}

    /// What went wrong.
    ErrorKind kind() const {
        return kind_;
    }

    /// The line of a program the mistake is at, from 1, or 0 if it is in none.
    std::uint32_t line() const {
        return line_;
    }

    /// The column of a program the mistake is at, from 1, or 0 if it is in none.
    std::uint32_t column() const {
        return column_;
    }

private:
    ErrorKind kind_;
    std::uint32_t line_;
    std::uint32_t column_;
};

namespace detail {

/// The error of a status of the C ABI, which the generated layer throws. The C ABI of alqontrol gives no
/// detail.
class LibraryError : public Error {
public:
    /// Takes what the generated layer knows of a failure.
    LibraryError(
        std::int32_t status,
        const std::string& message,
        std::uint32_t line,
        std::uint32_t column,
        const std::optional<std::string>& /* detail */)
        : Error(message, get_kind(status), line, column) {}

private:
    /// Gives the kind of error a status of the C ABI is.
    static ErrorKind get_kind(std::int32_t status) {
        switch (status) {
        case ALQ_CONNECTION_ERROR: return ErrorKind::connection_error;
        case ALQ_TIMEOUT: return ErrorKind::timeout;
        case ALQ_BACKEND_ERROR: return ErrorKind::backend_error;
        case ALQ_INVALID_INPUT: return ErrorKind::invalid_input;
        case ALQ_UNSUPPORTED: return ErrorKind::unsupported;
        default: return ErrorKind::internal_error;
        }
    }
};

}  // namespace detail

}  // namespace alqontrol
