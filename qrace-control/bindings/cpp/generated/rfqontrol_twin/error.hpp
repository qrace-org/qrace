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
//
// Generated from the abi.json of rfqontrol_twin by rfqontrol-bindgen. Do not edit.

#pragma once

#include <cstdint>
#include <optional>
#include <stdexcept>
#include <string>
#include <utility>

namespace rfqontrol_twin::generated {

/// The library refused what it was asked, or failed.
class Error : public std::runtime_error {
public:
    Error(
        std::int32_t status,
        const std::string& message,
        std::uint32_t line,
        std::uint32_t column,
        std::optional<std::string> detail)
        : std::runtime_error(message), status(status), line(line), column(column), detail(std::move(detail)) {}

    /// The status that C returned.
    std::int32_t status;
    /// The line and the column of the text the failure is at, from 1, or 0 if it is at none.
    std::uint32_t line;
    std::uint32_t column;
    /// More of the failure, as JSON, if there is any.
    std::optional<std::string> detail;
};

}  // namespace rfqontrol_twin::generated
