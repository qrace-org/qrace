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

#include <array>
#include <cstdint>
#include <filesystem>
#include <map>
#include <optional>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

#include <rfqontrol/detail/check.hpp>
#include <rfqontrol/detail/document.hpp>
#include <rfqontrol/generated/rfqontrol_twin/api.hpp>

namespace rfqontrol {

/// The type of a module of a twin's cluster.
using ModuleType = rfqontrol_twin::generated::ModuleType;

using PhaseDirection = rfqontrol_twin::generated::PhaseDirection;

/// A transmon of a chip: frequencies in hertz, times in seconds.
struct Transmon {
    double frequency;
    double anharmonicity;
    double rabi_frequency;
    double t1;
    double t2;
    PhaseDirection phase_direction = PhaseDirection::behind;
    double residual_population = 0;
    double frequency_drift = 0;
};

/// The readout resonator of a transmon.
struct Resonator {
    double frequency;
    double dispersive_shift;
    double bare_frequency;
    double critical_amplitude;
    double internal_quality;
    double coupling_quality;
};

/// A flux-tunable coupler of two transmons.
struct Coupler {
    std::array<std::string, 2> transmons;
    double max_frequency;
    double anharmonicity;
    std::array<double, 2> couplings;
    double flux_per_amplitude;
    double asymmetry = 0;
    double direct_coupling = 0;
    std::optional<double> t1{};
    std::optional<double> t2{};
    double flux_offset = 0;
    double flux_per_current = 0;
};

/// An RF output or input of a module of the cluster `component`, and the gain of its cable, in dB.
struct Connector {
    std::string component;
    int slot;
    int index;
    double gain = 0;
};

/// The line that the resonators of some transmons hang on, from the output `source` to the input `sink`.
struct Feedline {
    std::vector<std::string> transmons;
    Connector source;
    Connector sink;
    double noise = 0;
    std::int64_t delay = 0;
};

/// The flux line of a coupler, on the output `port`.
struct FluxLine {
    Connector port;
    std::optional<double> mixer_frequency{};
};

/// The DC bias of a coupler: the output `dac` of the module at `module` of an SPI rack.
struct BiasLine {
    std::string component;
    int module;
    int dac;
    std::optional<double> resistance{};
};

/// What the drive line of the transmon `line` plays that also reaches `transmon`.
struct Crosstalk {
    std::string line;
    std::string transmon;
    double gain;
    double phase = 0;
};

struct ChipOptions {
    bool static_zz = true;
    std::optional<std::uint64_t> noise_seed{};
    std::optional<int> flux_phase_bins{};
};

/// The lines of a wiring made of values: `drives` by transmon, `fluxes` and `biases` by coupler.
struct WiringLines {
    std::map<std::string, Connector> drives{};
    std::vector<Feedline> feedlines{};
    std::map<std::string, FluxLine> fluxes{};
    std::map<std::string, BiasLine> biases{};
    std::vector<Crosstalk> crosstalk{};
    std::vector<std::string> synq{};
};

/// The transmons, resonators and couplers of a chip, for a `Twin`.
class Chip {
public:
    /// Makes a chip of values, its parts by name.
    Chip(
        const std::map<std::string, Transmon>& transmons,
        const std::map<std::string, Resonator>& resonators,
        const std::map<std::string, Coupler>& couplers = {},
        const ChipOptions& options = {}
    )
        : handle_(rfqontrol_twin::generated::chip_new(write_values(transmons, resonators, couplers, options))) {}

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

    static rfqontrol_twin::generated::ChipValues write_values(
        const std::map<std::string, Transmon>& transmons,
        const std::map<std::string, Resonator>& resonators,
        const std::map<std::string, Coupler>& couplers,
        const ChipOptions& options
    ) {
        rfqontrol_twin::generated::ChipValues values;
        for (const auto& [name, transmon] : transmons) {
            values.transmons.push_back({
                name,
                transmon.frequency,
                transmon.anharmonicity,
                transmon.rabi_frequency,
                transmon.t1,
                transmon.t2,
                transmon.phase_direction,
                transmon.residual_population,
                transmon.frequency_drift,
            });
        }
        for (const auto& [name, resonator] : resonators) {
            values.resonators.push_back({
                name,
                resonator.frequency,
                resonator.dispersive_shift,
                resonator.bare_frequency,
                resonator.critical_amplitude,
                resonator.internal_quality,
                resonator.coupling_quality,
            });
        }
        for (const auto& [name, coupler] : couplers) {
            values.couplers.push_back({
                name,
                {coupler.transmons[0], coupler.transmons[1]},
                coupler.max_frequency,
                coupler.asymmetry,
                coupler.anharmonicity,
                coupler.couplings,
                coupler.direct_coupling,
                coupler.t1,
                coupler.t2,
                coupler.flux_offset,
                coupler.flux_per_current,
                coupler.flux_per_amplitude,
            });
        }
        values.static_zz = options.static_zz;
        values.noise_seed = options.noise_seed;
        if (options.flux_phase_bins) {
            values.flux_phase_bins = detail::check_count(*options.flux_phase_bins, "flux_phase_bins");
        }
        return values;
    }

    rfqontrol_twin::generated::Chip handle_;
};

/// Which output and input of which instrument drives and reads each part of a chip, for a `Twin`.
class Wiring {
public:
    /// Makes a wiring of values.
    explicit Wiring(const WiringLines& lines)
        : handle_(rfqontrol_twin::generated::wiring_new(write_values(lines))) {}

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

    static rfqontrol_twin::generated::Connector write_connector(const Connector& connector) {
        return {
            connector.component,
            detail::check_count(connector.slot, "a slot"),
            detail::check_count(connector.index, "an index"),
            connector.gain,
        };
    }

    static rfqontrol_twin::generated::WiringValues write_values(const WiringLines& lines) {
        rfqontrol_twin::generated::WiringValues values;
        for (const auto& [transmon, connector] : lines.drives) {
            values.drives.push_back({transmon, write_connector(connector)});
        }
        for (const Feedline& feedline : lines.feedlines) {
            values.feedlines.push_back({
                {feedline.transmons.begin(), feedline.transmons.end()},
                write_connector(feedline.source),
                write_connector(feedline.sink),
                feedline.noise,
                feedline.delay,
            });
        }
        for (const auto& [coupler, line] : lines.fluxes) {
            values.fluxes.push_back({coupler, write_connector(line.port), line.mixer_frequency});
        }
        for (const auto& [coupler, line] : lines.biases) {
            values.biases.push_back({
                coupler,
                line.component,
                detail::check_spi_number(line.module),
                detail::check_spi_number(line.dac),
                line.resistance,
            });
        }
        for (const Crosstalk& crosstalk : lines.crosstalk) {
            values.crosstalk.push_back({crosstalk.line, crosstalk.transmon, crosstalk.gain, crosstalk.phase});
        }
        values.synq.assign(lines.synq.begin(), lines.synq.end());
        return values;
    }

    rfqontrol_twin::generated::Wiring handle_;
};

/// A further cluster of a twin: the port it listens on, a free one if 0, and its modules by slot.
struct OtherCluster {
    std::uint16_t port = 0;
    std::map<int, ModuleType> modules{};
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
    /// What the cluster answers `*IDN?`.
    std::optional<std::string> idn{};
    /// The clusters the wiring names besides, by name.
    std::map<std::string, OtherCluster> other_clusters{};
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

    /// Where each further cluster listens, by its name.
    std::map<std::string, std::string> other_cluster_addresses() const {
        std::map<std::string, std::string> addresses;
        for (const auto& cluster : addresses_.other_clusters) {
            addresses.emplace(cluster.name.value(), cluster.address.value());
        }
        return addresses;
    }

private:
    static std::vector<rfqontrol_twin::generated::Module> write_modules(const std::map<int, ModuleType>& modules) {
        std::vector<rfqontrol_twin::generated::Module> written;
        for (const auto& [slot, type] : modules) {
            written.push_back({detail::check_count(slot, "a slot"), type});
        }
        return written;
    }

    static rfqontrol_twin::generated::Options write_options(const TwinOptions& options) {
        rfqontrol_twin::generated::Options written;
        written.cluster = options.cluster;
        written.port = options.port;
        written.seed = options.seed;
        written.modules = write_modules(options.modules);
        written.idn = options.idn;
        for (const auto& [name, cluster] : options.other_clusters) {
            written.other_clusters.push_back({name, cluster.port, write_modules(cluster.modules)});
        }
        return written;
    }

    rfqontrol_twin::generated::RfqTwin handle_;
    rfqontrol_twin::generated::Addresses addresses_;
};

}  // namespace rfqontrol
