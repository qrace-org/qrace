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

#include <chrono>
#include <cmath>
#include <complex>
#include <cstddef>
#include <filesystem>
#include <stdexcept>
#include <string>
#include <variant>
#include <vector>

#include <qrace_control/twin.hpp>
#include <qrace_tuner.hpp>

#include "utils/files.hpp"
#include "utils/testing.hpp"
#include "utils/two_transmons.hpp"

/// Sessions on a twin of a chip.
inline std::vector<Test> session_tests() {
    using namespace qrace::tuner;
    using Texts = std::vector<std::string>;
    return {
        {"a qubit is tuned, and each node is told as it starts and ends", [] {
            const qrace::control::Twin twin = start_twin();
            Session session = open_session(twin);
            Texts told;

            const std::vector<NodeRun> runs = session.tune("rabi_oscillations", [&](const Progress& progress) {
                require(progress.elements == Texts{"q06"}, "the elements differ");
                told.push_back((progress.run == nullptr ? "start " : "end ") + progress.node);
            });

            const Texts expected = {
                "start resonator_spectroscopy", "end resonator_spectroscopy",
                "start qubit_01_spectroscopy", "end qubit_01_spectroscopy",
                "start rabi_oscillations", "end rabi_oscillations",
            };
            require(told == expected, "the nodes told differ");
            require_equal(std::size_t{3}, runs.size());
            const Fit frequency = runs[1].fits.at("q06").at("frequency");
            require(std::abs(frequency.value - 4.8e9) < 1e6, std::to_string(frequency.value));
            require(session.device_state().to_json().find("calibrated") != std::string::npos, "nothing is calibrated");
            require(session.device_file().find("defcal") != std::string::npos, "no gate is calibrated");
        }},
        {"what a node measured is complex, with a value for each point of its axes", [] {
            const qrace::control::Twin twin = start_twin();
            Session session = open_session(twin);

            const NodeRun run = session.run_node("resonator_spectroscopy");

            const Variable& variable = run.dataset.variables.at("yq06");
            const auto& values = std::get<std::vector<std::complex<double>>>(variable.values);
            std::size_t point_count = 1;
            for (const std::size_t length : variable.shape) {
                point_count *= length;
            }
            require(!values.empty(), "nothing was measured");
            require_equal(point_count, values.size());
            require_equal(variable.axes.size(), variable.shape.size());
        }},
        {"a recorded dataset is read, and analysed to the same fits", [] {
            const qrace::control::Twin twin = start_twin();
            const TemporaryFolder folder;
            SessionOptions options = make_options();
            options.output = folder.path();

            const NodeRun run = open_session(twin, options).run_node("resonator_spectroscopy");

            const std::filesystem::path recorded = folder.find_folder_of("dataset.json");
            require(read_dataset(recorded).variables.at("yq06").values == run.dataset.variables.at("yq06").values,
                "the values differ");
            const Fits fits = analyse("resonator_spectroscopy", recorded, "q06");
            for (const auto& [name, fit] : run.fits.at("q06")) {
                require_equal(fit.value, fits.at(name).value);
            }
        }},
        {"a session starts from what an earlier one found", [] {
            const qrace::control::Twin twin = start_twin();
            SessionOptions options = make_options();
            {
                Session earlier = open_session(twin);
                earlier.tune("resonator_spectroscopy");
                options.start = earlier.device_state();
            }

            const std::vector<NodeRun> runs = open_session(twin, options).tune("qubit_01_spectroscopy");

            require_equal(std::size_t{1}, runs.size());
            require_equal(std::string("qubit_01_spectroscopy"), runs[0].node);
        }},
        {"nodes run in the order given", [] {
            const qrace::control::Twin twin = start_twin();
            Session session = open_session(twin);

            const std::vector<std::string> nodes{
                "resonator_spectroscopy", "qubit_01_spectroscopy", "resonator_spectroscopy"};

            const auto runs = session.run_nodes(nodes);

            require_equal(nodes.size(), runs.size());
            for (std::size_t index = 0; index < nodes.size(); ++index) {
                require_equal(nodes[index], runs[index].node);
            }
        }},
        {"a stopped tune throws, and the session goes on", [] {
            const qrace::control::Twin twin = start_twin();
            Session session = open_session(twin);

            const Error error = require_throws<Error>([&] {
                session.tune("rabi_oscillations", [&](const Progress& progress) {
                    if (progress.run != nullptr) {
                        session.stop();
                    }
                });
            });

            require(error.kind() == ErrorKind::stopped, error.what());
            require(!session.run_node("resonator_spectroscopy").fits.empty(), "the session does not go on");
        }},
        {"what a program throws as it is told ends the tune", [] {
            const qrace::control::Twin twin = start_twin();
            const TemporaryFolder folder;
            SessionOptions options = make_options();
            options.output = folder.path();
            Session session = open_session(twin, options);

            const auto error = require_throws<std::out_of_range>([&] {
                session.tune("rabi_oscillations", [](const Progress&) { throw std::out_of_range("enough"); });
            });

            // The node in hand has run, and written what it measured.
            folder.find_folder_of("dataset.json");
            require_equal(std::string("enough"), std::string(error.what()));
            require(!session.run_node("resonator_spectroscopy").fits.empty(), "the session does not go on");
        }},
        {"a node that is not known is refused, saying so", [] {
            const qrace::control::Twin twin = start_twin();
            Session session = open_session(twin);

            const Error error = require_throws<Error>([&] { session.tune("rabi"); });

            require(error.kind() == ErrorKind::invalid_input, "the kind differs");
            require(std::string(error.what()).find("rabi") != std::string::npos, error.what());
        }},
        {"a cluster that is not there is a connection error", [] {
            const Error error = require_throws<Error>([] {
                Session(
                    {"q06"},
                    DeviceConfig::from_file("device_config.toml"),
                    HardwareConfig::from_file("hardware.json"),
                    {{"cluster0", "127.0.0.1:1"}});
            });

            require(error.kind() == ErrorKind::connection, error.what());
        }},
        {"an SPI configuration without its port is refused", [] {
            const qrace::control::Twin twin = start_twin();
            SessionOptions options = make_options();
            options.spi_config = SpiConfig::from_file("spi_config.toml");

            require_throws<std::invalid_argument>([&] { open_session(twin, options); });
        }},
        {"a timeout of nothing is refused", [] {
            const qrace::control::Twin twin = start_twin();
            SessionOptions options = make_options();
            options.timeout = std::chrono::milliseconds(0);

            require_throws<std::invalid_argument>([&] { open_session(twin, options); });
        }},
        {"a program and a current beyond a limit fail before they are played or set", [] {
            const qrace::control::Twin twin = start_twin();
            SessionOptions options = make_options();
            options.couplers = {"q06_q07"};
            options.spi_config = SpiConfig::from_file("spi_config.toml");
            options.spi_port = twin.rack_addresses().at("spi");
            const auto open_limited = [&](const std::string& limit, const std::string& lower) {
                options.limits = Limits::from_toml(read_limits(limit, lower));
                return open_session(twin, options, {"q06", "q07"});
            };

            const NodeRun within = open_limited("", "").run_node("resonator_spectroscopy");
            const Error program = require_throws<Error>([&] {
                open_limited("readout = 1.0", "readout = 0.01").run_node("resonator_spectroscopy");
            });
            const Error current = require_throws<Error>([&] {
                open_limited("max_current = 3e-3", "max_current = 1e-6").run_node("resonator_spectroscopy_vs_current");
            });

            require(within.failures.empty(), "a node within its limits failed");
            require(program.kind() == ErrorKind::invalid_input, program.what());
            require(std::string(program.what()).find("max_amplitude") != std::string::npos, program.what());
            require(current.kind() == ErrorKind::invalid_input, current.what());
            require(std::string(current.what()).find("max_current") != std::string::npos, current.what());
        }},
        {"a CZ is tuned, and the seed file of the backend holds it", [] {
            const qrace::control::Twin twin = start_twin();
            SessionOptions options = make_options();
            options.couplers = {"q06_q07"};
            options.spi_config = SpiConfig::from_file("spi_config.toml");
            options.spi_port = twin.rack_addresses().at("spi");

            Session session = open_session(twin, options, {"q06", "q07"});

            const std::vector<NodeRun> runs = session.tune("cz_local_phases");

            require_equal(std::string("cz_local_phases"), runs.back().node);
            require(runs.back().failures.empty(), "the CZ is not calibrated");
            require(session.device_file().find("defcal cz") != std::string::npos, "the device file has no CZ");
            const std::string seed = session.device_state().to_calibration_seed();
            const std::size_t coupler = seed.find("full_name = \"q06_q07\"");
            require(coupler != std::string::npos, "the seed file has no coupler");
            const std::size_t duration = seed.find("cz_pulse_duration_constant = ", coupler);
            require(duration < seed.find('[', coupler), "the seed file has no CZ");
        }},
    };
}
