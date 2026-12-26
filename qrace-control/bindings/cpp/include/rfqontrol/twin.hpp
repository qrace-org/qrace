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

/// A twin of a chip and its instruments, to run programs on without hardware. A program that
/// includes this links the library of the twin too.
#pragma once

#include <cstdint>
#include <filesystem>
#include <map>
#include <optional>
#include <stdexcept>
#include <string>
#include <utility>

#include <rfqontrol/detail/document.hpp>
#include <rfqontrol/generated/rfqontrol_twin/api.hpp>

namespace rfqontrol {

/// The type of a module of a twin's cluster.
using ModuleType = rfqontrol_twin::generated::ModuleType;

/// The transmons, resonators and couplers of a chip, for a `Twin`.
class Chip {
public:
    /// Reads a file by the end of its name: `.toml`, `.json`, `.yaml` or `.yml`.
    static Chip from_file(const std::filesystem::path& path) {
        const detail::Document document = detail::read_document(path);
        // The two C ABIs number the formats alike.
        const auto format = static_cast<rfqontrol_twin::generated::RfqFormat>(document.format);
        return Chip(rfqontrol_twin::generated::chip_read(document.text, format));
    }

    /// Reads the text of a TOML file.
    static Chip from_toml(const std::string& text) {
        return Chip(rfqontrol_twin::generated::chip_read(text, rfqontrol_twin::generated::RfqFormat::toml));
    }

    /// Gives what was read as the text of JSON.
    std::string to_json() const {
        return rfqontrol_twin::generated::chip_to_json(handle_).value();
    }

    /// What the generated layer takes. A program has no use for it.
    const rfqontrol_twin::generated::Chip& handle() const {
        return handle_;
    }

private:
    explicit Chip(rfqontrol_twin::generated::Chip handle) : handle_(std::move(handle)) {}

    rfqontrol_twin::generated::Chip handle_;
};

/// Which output and input of which instrument drives and reads each part of a chip, for a `Twin`.
class Wiring {
public:
    /// Reads a file by the end of its name: `.toml`, `.json`, `.yaml` or `.yml`.
    static Wiring from_file(const std::filesystem::path& path) {
        const detail::Document document = detail::read_document(path);
        // The two C ABIs number the formats alike.
        const auto format = static_cast<rfqontrol_twin::generated::RfqFormat>(document.format);
        return Wiring(rfqontrol_twin::generated::wiring_read(document.text, format));
    }

    /// Reads the text of a TOML file.
    static Wiring from_toml(const std::string& text) {
        return Wiring(rfqontrol_twin::generated::wiring_read(text, rfqontrol_twin::generated::RfqFormat::toml));
    }

    /// Gives what was read as the text of JSON.
    std::string to_json() const {
        return rfqontrol_twin::generated::wiring_to_json(handle_).value();
    }

    /// What the generated layer takes. A program has no use for it.
    const rfqontrol_twin::generated::Wiring& handle() const {
        return handle_;
    }

private:
    explicit Wiring(rfqontrol_twin::generated::Wiring handle) : handle_(std::move(handle)) {}

    rfqontrol_twin::generated::Wiring handle_;
};

/// How a twin is started.
struct TwinOptions {
    /// The name the wiring gives the cluster: `cluster` if left out.
    std::optional<std::string> cluster{};
    /// The port the cluster listens on: a free one if 0.
    std::uint16_t port = 0;
    /// What its noise starts from: the seed of the chip if left out.
    std::optional<std::uint64_t> seed{};
    /// The module in a slot, where the wiring would have another. Any other slot the wiring names
    /// has the module it needs.
    std::map<int, ModuleType> modules{};
};

/// A chip behind an emulated cluster and SPI racks, which are connected to as real ones are. It
/// stops when it is destroyed: keep it for as long as clusters connect to it.
class Twin {
public:
    /// Starts a chip behind the instruments that the wiring names.
    Twin(const Chip& chip, const Wiring& wiring, const TwinOptions& options = {})
        : handle_(rfqontrol_twin::generated::start(chip.handle(), wiring.handle(), write_options(options))),
          addresses_(rfqontrol_twin::generated::get_addresses(handle_)) {}

    /// Where the cluster listens, for a `Cluster`.
    std::string cluster_address() const {
        return addresses_.cluster.value();
    }

    /// Where each SPI rack listens, by its name.
    std::map<std::string, std::string> rack_addresses() const {
        std::map<std::string, std::string> addresses;
        for (const auto& rack : addresses_.racks) {
            addresses.emplace(rack.name.value(), rack.address.value());
        }
        return addresses;
    }

private:
    static rfqontrol_twin::generated::Options write_options(const TwinOptions& options) {
        rfqontrol_twin::generated::Options written;
        written.cluster = options.cluster;
        written.port = options.port;
        written.seed = options.seed;
        for (const auto& [slot, type] : options.modules) {
            if (slot < 0) {
                throw std::invalid_argument("a slot is a number from 1");
            }
            written.modules.push_back({static_cast<std::uint32_t>(slot), type});
        }
        return written;
    }

    rfqontrol_twin::generated::RfqTwin handle_;
    rfqontrol_twin::generated::Addresses addresses_;
};

}  // namespace rfqontrol
