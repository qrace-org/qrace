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

#pragma once

#include <chrono>
#include <cstddef>
#include <cstdint>
#include <limits>
#include <map>
#include <optional>
#include <stdexcept>
#include <string>

#include <rfqontrol/compile.hpp>
#include <rfqontrol/generated/rfqontrol/api.hpp>
#include <rfqontrol/results.hpp>

namespace rfqontrol {

/// What a cluster says it is.
struct Identity {
    std::string manufacturer;
    std::string model;
    /// Its serial number, if it says it.
    std::optional<std::string> serial;
    /// The version of its firmware, if it says it.
    std::optional<std::string> firmware_version;
};

/// A module in a slot of a cluster.
struct ClusterModule {
    /// The slot, from 1.
    int slot;
    /// What it is, as the cluster names it: `cluster_qcm`.
    std::string model;
    /// Whether it mixes its signals to radio frequencies itself.
    bool is_rf;
};

namespace detail {

inline constexpr std::chrono::milliseconds default_timeout = std::chrono::seconds(10);

/// A time to wait as the library takes it.
inline std::uint32_t check_timeout(std::chrono::milliseconds timeout) {
    if (timeout.count() <= 0 || timeout.count() > std::numeric_limits<std::uint32_t>::max()) {
        throw std::invalid_argument("a timeout is above 0, and 49 days at most");
    }
    return static_cast<std::uint32_t>(timeout.count());
}

}  // namespace detail

/// A connection to a Qblox cluster, which closes when it is destroyed. Every call waits for the
/// cluster. Two threads must not use one at the same time: each run has its cluster to itself.
class Cluster {
public:
    /// Connects to the cluster at an address: `192.168.0.2`, or with a port, `localhost:5025`.
    /// `timeout` is how long to wait for the connection, and for each answer after it.
    explicit Cluster(const std::string& address, std::chrono::milliseconds timeout = detail::default_timeout)
        : handle_(generated::qblox_connect(address, detail::check_timeout(timeout))) {}

    /// Asks the cluster what it is.
    Identity get_identity() {
        const generated::Identity identity = generated::qblox_get_identity(handle_);
        return {
            identity.manufacturer.value(),
            identity.model.value(),
            identity.serial,
            identity.firmware_version,
        };
    }

    /// Asks the cluster for its modules, and gives them by slot.
    std::map<int, ClusterModule> get_modules() {
        std::map<int, ClusterModule> modules;
        const std::size_t count = generated::qblox_get_module_count(handle_);
        for (std::size_t i = 0; i < count; i++) {
            const generated::Module module = generated::qblox_get_module(handle_, i);
            const int slot = static_cast<int>(module.slot);
            modules.emplace(slot, ClusterModule{slot, module.model.value(), module.is_rf});
        }
        return modules;
    }

    /// Sets the cluster up to run instructions: its settings, programs and waveforms.
    void prepare(const ClusterInstructions& instructions) {
        generated::qblox_prepare(handle_, instructions.handle());
    }

    /// Starts instructions the cluster is prepared for, all its sequencers together.
    void start(const ClusterInstructions& instructions) {
        generated::qblox_start(handle_, instructions.handle());
    }

    /// Waits until every sequencer of the instructions has stopped. One that still runs after
    /// `timeout`, or that stopped on an error, is an `Error`.
    void wait_done(
        const ClusterInstructions& instructions,
        std::chrono::milliseconds timeout = detail::default_timeout
    ) {
        generated::qblox_wait_done(handle_, instructions.handle(), detail::check_timeout(timeout));
    }

    /// Gives what a run of the instructions measured, once it is done, by the label of the
    /// acquisition: a bit of the program, as `c[0]`.
    std::map<std::string, AcquisitionResult> get_results(const ClusterInstructions& instructions) {
        return detail::read_results(generated::qblox_get_results(handle_, instructions.handle()));
    }

    /// Runs instructions from their start to their results: the four steps above. `timeout` is that
    /// of `wait_done`.
    std::map<std::string, AcquisitionResult> run(
        const ClusterInstructions& instructions,
        std::chrono::milliseconds timeout = detail::default_timeout
    ) {
        // Refused before the cluster is touched, and not halfway.
        detail::check_timeout(timeout);
        prepare(instructions);
        start(instructions);
        wait_done(instructions, timeout);
        return get_results(instructions);
    }

private:
    generated::QbloxCluster handle_;
};

}  // namespace rfqontrol
