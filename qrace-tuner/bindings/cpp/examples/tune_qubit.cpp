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

// Tunes a qubit of a chip on qrace-control's twin, and prints what each node found. It is run in the folder of a test chip,
// crates/tuner/tests/chips/two_transmons.

#include <iostream>

#include <qrace_control/twin.hpp>
#include <qrace_tuner.hpp>

namespace tuner = qrace::tuner;

/// Prints what a node found of the qubit, or why it is not calibrated.
void print_run(const tuner::NodeRun& run) {
    for (const auto& [qubit, fits] : run.fits) {
        for (const auto& [name, fit] : fits) {
            std::cout << run.node << ": " << name << " = " << fit.value << "\n";
        }
    }
    for (const auto& [qubit, error] : run.failures) {
        std::cout << run.node << " failed for " << qubit << ": " << error.what() << "\n";
    }
}

int main() {
    qrace::control::TwinOptions twin_options;
    twin_options.cluster = "cluster0";
    const qrace::control::Twin twin(
        qrace::control::Chip::from_file("chip.toml"), qrace::control::Wiring::from_file("wiring.toml"), twin_options);

    tuner::SessionOptions options;
    options.node_config = tuner::NodeConfig::from_file("node_config.toml");
    tuner::Session session(
        {"q06"},
        tuner::DeviceConfig::from_file("device_config.toml"),
        tuner::HardwareConfig::from_file("hardware.json"),
        {{"cluster0", twin.cluster_address()}},
        options);

    session.tune("rabi_oscillations", [](const tuner::Progress& progress) {
        if (progress.run != nullptr) {
            print_run(*progress.run);
        }
    });
    std::cout << session.device_file();
}
