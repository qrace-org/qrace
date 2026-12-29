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
#include <limits>
#include <stdexcept>
#include <string>

namespace qrace::control::detail {

/// A number of something as the library takes it, refused if it is below 0.
inline std::uint32_t check_count(int value, const std::string& name) {
    if (value < 0) {
        throw std::invalid_argument(name + " is 0 or more, not " + std::to_string(value));
    }
    return static_cast<std::uint32_t>(value);
}

/// The address of a module, or the number of a DAC, of an SPI rack.
inline std::uint8_t check_spi_number(int value) {
    if (value < 0 || value > std::numeric_limits<std::uint8_t>::max()) {
        throw std::invalid_argument(std::to_string(value) + " is no module or DAC of an SPI rack");
    }
    return static_cast<std::uint8_t>(value);
}

}  // namespace qrace::control::detail
