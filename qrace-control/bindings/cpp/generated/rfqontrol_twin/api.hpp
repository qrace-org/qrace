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

#include <cstddef>
#include <cstdint>
#include <memory>
#include <optional>
#include <string>
#include <vector>

#include <rfqontrol_twin.h>
#include <rfqontrol/error.hpp>

#include "enums.hpp"
#include "handles.hpp"
#include "runtime.hpp"
#include "structs.hpp"

namespace rfqontrol_twin::generated {

/// The version of the library this was generated from.
inline constexpr const char* version = "2026.12.0";

inline void check(::RfqTwinStatus status) {
    if (status == 0) {
        return;
    }
    const std::string message = from_native<std::optional<std::string>>(::rfq_twin_last_error_message()).value_or("");
    throw ::rfqontrol::detail::TwinLibraryError(
        static_cast<std::int32_t>(status),
        message,
        0,
        0,
        std::nullopt
    );
}

inline std::optional<std::string> take_text(char* text) {
    const std::unique_ptr<char, void (*)(char*)> owner(text, ::rfq_twin_free_string);
    return from_native<std::optional<std::string>>(text);
}

/// Writes the values of a chip to `*values`, every one of them set that it has. Its pointers are
/// valid until the chip is freed.
inline ChipValues chip_get_values(const Chip& chip) {
    auto* chip_native = chip.get();
    Native<ChipValues> values_native{};
    check(::rfq_twin_chip_get_values(chip_native, &values_native));
    return from_native<ChipValues>(values_native);
}

/// Makes a chip of values, and checks it as `rfq_twin_chip_read` checks one it reads. A name given
/// twice is refused. The values are copied: they may be freed once it returns.
///
/// On success `*chip` is a handle to free with `rfq_twin_chip_free`; on failure it is null.
inline Chip chip_new(const ChipValues& values) {
    Arena arena;
    const auto* values_native = copy_optional(std::make_optional(values), arena);
    ::RfqTwinChip* chip_native = nullptr;
    check(::rfq_twin_chip_new(values_native, &chip_native));
    return Chip(chip_native);
}

/// Reads a chip from text of a format, and checks it: that it has the attributes of a chip and no
/// others, each of its type and in its range, and that its names match.
///
/// On success `*chip` is a handle to free with `rfq_twin_chip_free`; on failure it is null.
inline Chip chip_read(const std::optional<std::string>& text, RfqFormat format) {
    Arena arena;
    const auto text_native = to_native(text, arena);
    const auto format_native = to_native(format, arena);
    ::RfqTwinChip* chip_native = nullptr;
    check(::rfq_twin_chip_read(text_native, format_native, &chip_native));
    return Chip(chip_native);
}

/// Writes a chip to `*json`, every attribute of it set. Free it with `rfq_twin_free_string`.
inline std::optional<std::string> chip_to_json(const Chip& chip) {
    auto* chip_native = chip.get();
    char* json_native = nullptr;
    check(::rfq_twin_chip_to_json(chip_native, &json_native));
    return take_text(json_native);
}

/// Writes the twin's addresses to `*addresses`. Its pointers are valid until the twin is stopped.
inline Addresses get_addresses(const RfqTwin& twin) {
    auto* twin_native = twin.get();
    Native<Addresses> addresses_native{};
    check(::rfq_twin_get_addresses(twin_native, &addresses_native));
    return from_native<Addresses>(addresses_native);
}

/// Writes the version of the library that is loaded to `*version`, as `2026.12.0`. It may be
/// another than the one a program was compiled with. Free it with `rfq_twin_free_string`.
inline std::optional<std::string> get_version() {
    char* version_native = nullptr;
    check(::rfq_twin_get_version(&version_native));
    return take_text(version_native);
}

/// Starts a twin of a chip and the wiring of the instruments to it, on free local ports, and
/// writes its handle to `*twin`, or null if it fails. The chip and the wiring are copied: they may
/// be freed once it returns.
///
/// `options` is null for the defaults. A chip and a wiring that do not fit each other, or a module
/// that does not fit the wiring, are `RFQ_TWIN_INVALID_INPUT`.
inline RfqTwin start(const Chip& chip, const Wiring& wiring, const std::optional<Options>& options) {
    Arena arena;
    auto* chip_native = chip.get();
    auto* wiring_native = wiring.get();
    const auto* options_native = copy_optional(options, arena);
    ::RfqTwin* twin_native = nullptr;
    check(::rfq_twin_start(chip_native, wiring_native, options_native, &twin_native));
    return RfqTwin(twin_native);
}

/// Writes the values of a wiring to `*values`. Its pointers are valid until the wiring is freed.
inline WiringValues wiring_get_values(const Wiring& wiring) {
    auto* wiring_native = wiring.get();
    Native<WiringValues> values_native{};
    check(::rfq_twin_wiring_get_values(wiring_native, &values_native));
    return from_native<WiringValues>(values_native);
}

/// Makes a wiring of values, and checks it as `rfq_twin_wiring_read` checks one it reads, as
/// `rfq_twin_chip_new` makes a chip. Free it with `rfq_twin_wiring_free`.
inline Wiring wiring_new(const WiringValues& values) {
    Arena arena;
    const auto* values_native = copy_optional(std::make_optional(values), arena);
    ::RfqTwinWiring* wiring_native = nullptr;
    check(::rfq_twin_wiring_new(values_native, &wiring_native));
    return Wiring(wiring_native);
}

/// Reads a wiring from text of a format, as `rfq_twin_chip_read` reads a chip. Its values are
/// checked as far as they can be without the chip and the cluster, which starting a twin checks.
/// Free it with `rfq_twin_wiring_free`.
inline Wiring wiring_read(const std::optional<std::string>& text, RfqFormat format) {
    Arena arena;
    const auto text_native = to_native(text, arena);
    const auto format_native = to_native(format, arena);
    ::RfqTwinWiring* wiring_native = nullptr;
    check(::rfq_twin_wiring_read(text_native, format_native, &wiring_native));
    return Wiring(wiring_native);
}

/// Writes a wiring to `*json`. Free it with `rfq_twin_free_string`.
inline std::optional<std::string> wiring_to_json(const Wiring& wiring) {
    auto* wiring_native = wiring.get();
    char* json_native = nullptr;
    check(::rfq_twin_wiring_to_json(wiring_native, &json_native));
    return take_text(json_native);
}

}  // namespace rfqontrol_twin::generated
