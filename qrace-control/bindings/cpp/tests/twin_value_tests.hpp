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

#include <map>
#include <string>
#include <vector>

#include <qrace_control.hpp>
#include <qrace_control/twin.hpp>

#include "utils/testing.hpp"
#include "utils/two_qubits.hpp"

inline qrace::control::Chip make_chip() {
    const auto make_transmon = [](double frequency) {
        return qrace::control::Transmon{frequency, -230e6, 25e6, 60e-6, 50e-6};
    };
    const auto make_resonator = [](double frequency) {
        return qrace::control::Resonator{frequency, -1e6, frequency + 2e6, 0.5, 1e6, 2e4};
    };
    qrace::control::Coupler coupler{{"q0", "q1"}, 7e9, -100e6, {80e6, 80e6}, 0.25};
    coupler.t1 = 20e-6;
    coupler.t2 = 20e-6;
    coupler.flux_offset = 0.2;
    coupler.flux_per_current = 20;
    qrace::control::ChipOptions options;
    options.noise_seed = 7;
    return qrace::control::Chip(
        {{"q0", make_transmon(4.8e9)}, {"q1", make_transmon(4.5e9)}},
        {{"q0", make_resonator(6.5e9)}, {"q1", make_resonator(6.7e9)}},
        {{"c01", coupler}},
        options);
}

inline qrace::control::Wiring make_wiring() {
    qrace::control::WiringLines lines;
    lines.drives = {{"q0", {"cluster", 2, 0}}, {"q1", {"cluster", 2, 1}}};
    lines.feedlines = {{{"q0", "q1"}, {"cluster", 4, 0, -20}, {"cluster", 4, 0}, 1e-3, 100}};
    lines.fluxes = {{"c01", {{"cluster", 6, 0}}}};
    lines.biases = {{"c01", {"spi", 4, 1}}};
    return qrace::control::Wiring(lines);
}

inline std::vector<Test> twin_value_tests() {
    using namespace qrace::control;
    return {
        {"a program runs on a twin of a chip and a wiring made of values", [] {
            CompileOptions options;
            options.repetitions = 5;
            const auto compiled = two_qubits::compile(two_qubits::one, options);
            TwinOptions twin_options;
            twin_options.seed = 7;
            const Twin twin(make_chip(), make_wiring(), twin_options);
            Cluster cluster(twin.cluster_address());

            const auto results = cluster.run(compiled.clusters.at("cluster"));

            require_equal(1u, twin.rack_addresses().count("spi"));
            require_equal(5u, std::get<ThresholdedResult>(results.at("c")).repetitions);
            require(make_chip().to_json().find("\"c01\"") != std::string::npos, "no coupler");
        }},
        {"a twin of two clusters listens on each", [] {
            std::string wiring = detail::read_text(two_qubits::get_path("wiring.toml"));
            for (const std::string end : {"source = { component = ", "sink = { component = "}) {
                const std::string before = end + "\"cluster\"";
                for (auto at = wiring.find(before); at != std::string::npos; at = wiring.find(before)) {
                    wiring.replace(at, before.size(), end + "\"readout\"");
                }
            }
            TwinOptions options;
            options.other_clusters = {{"readout", {}}};

            const Twin twin(
                Chip::from_file(two_qubits::get_path("chip.toml")),
                Wiring::from_toml("synq = [\"cluster\", \"readout\"]\n" + wiring),
                options);

            Cluster drive(twin.cluster_address());
            Cluster readout(twin.other_cluster_addresses().at("readout"));
            require_equal(0u, drive.get_modules().count(4));
            require_equal(1u, readout.get_modules().count(4));
        }},
    };
}
