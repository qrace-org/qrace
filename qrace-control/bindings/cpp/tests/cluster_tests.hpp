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

#include <algorithm>
#include <chrono>
#include <complex>
#include <future>
#include <map>
#include <memory>
#include <stdexcept>
#include <string>
#include <thread>
#include <variant>
#include <vector>

#include "utils/testing.hpp"
#include "utils/two_qubits.hpp"

/// A pulse that is read as a point of the IQ plane.
inline const std::string read_point = R"(
    OPENQASM 3;
    defcalgrammar "openpulse";
    bit point;
    cal {
      port q0_res;
      frame q0_ro = newframe(q0_res, 6.4995e9, 0.0);
      @qrace.clock q0.ro
      frame q0_acquire = newframe(q0_res, 6.4995e9, 0.0);
      play(q0_ro, constant(0.05, 1200ns));
      delay[100ns] q0_acquire;
      point = capture_v1(q0_acquire, 1us);
    }
)";

/// Runs a program on a twin of its own.
inline std::map<std::string, qrace::control::AcquisitionResult> run_on_twin(const std::string& program, int repetitions) {
    qrace::control::CompileOptions options;
    options.repetitions = repetitions;
    const auto compiled = two_qubits::compile(program, options);
    qrace::control::TwinOptions twin_options;
    twin_options.seed = 7;
    const auto twin = two_qubits::start_twin(twin_options);
    qrace::control::Cluster cluster(twin.cluster_address());
    return cluster.run(compiled.clusters.at("cluster"));
}

inline std::vector<Test> cluster_tests() {
    using namespace qrace::control;
    return {
        {"a cluster says what it is and has", [] {
            const auto twin = two_qubits::start_twin();
            Cluster cluster(twin.cluster_address());

            const auto modules = cluster.get_modules();

            require_equal("Qblox", cluster.get_identity().manufacturer);
            require_equal(3u, modules.size());
            require_equal("cluster_qrm", modules.at(4).model);
            require(modules.at(4).is_rf, "the module in slot 4 is for radio frequencies");
        }},
        {"a program runs from its start to its bits", [] {
            const auto results = run_on_twin(two_qubits::one, 50);

            require_equal(1u, results.size());
            const auto& bits = std::get<ThresholdedResult>(results.at("c"));
            require(bits.protocol == AcquisitionProtocol::thresholded_iq_integration, "the protocol is another");
            require(bits.bin_mode == BinMode::append, "the bin mode is another");
            require_equal(50u, bits.repetitions);
            require(bits.values == std::vector<double>(50, 1.0), "a run gave no 1");
        }},
        {"a run is stopped while it is waited for", [] {
            const auto compiled = two_qubits::compile(two_qubits::one);
            const auto& instructions = compiled.clusters.at("cluster");
            const auto twin = two_qubits::start_twin();
            Cluster cluster(twin.cluster_address());
            cluster.prepare(instructions);
            cluster.arm(instructions);
            // It runs until the sequencer that it synchronizes with, which is not started.
            cluster.start_sequencer(2, 0);
            auto waiting = std::async(std::launch::async, [&] { cluster.wait_done(instructions); });
            std::this_thread::sleep_for(std::chrono::milliseconds(50));

            cluster.stop_run();

            const auto error = require_throws<Error>([&] { waiting.get(); });
            require(error.kind() == ErrorKind::stopped, error.what());
            require_equal(1u, cluster.run(instructions).size());
        }},
        {"two entangled qubits measure the same nearly always", [] {
            CompileOptions options;
            options.repetitions = 200;
            const auto device = DeviceConfig::from_file(two_qubits::get_path("device.json"));
            const auto hardware = HardwareConfig::from_file(two_qubits::get_path("hardware.json"));
            const auto compiled =
                compile_file(two_qubits::get_path("bell.qasm"), device, hardware, options);
            const auto twin = two_qubits::start_twin();
            Cluster cluster(twin.cluster_address());

            const auto results = cluster.run(compiled.clusters.at("cluster"));

            const auto& first = std::get<ThresholdedResult>(results.at("c[0]")).values;
            const auto& second = std::get<ThresholdedResult>(results.at("c[1]")).values;
            const auto ones = std::count(first.begin(), first.end(), 1.0);
            require(ones >= 60 && ones <= 140, "a qubit is in one state too often");
            int alike = 0;
            for (std::size_t run = 0; run < first.size(); run++) {
                alike += first[run] == second[run] ? 1 : 0;
            }
            require(alike >= 170, "the qubits are not entangled");
        }},
        {"a point of the IQ plane is a complex number", [] {
            const auto first = run_on_twin(read_point, 4);
            const auto second = run_on_twin(read_point, 4);

            const auto& points = std::get<IqResult>(first.at("point")).values;
            require_equal(4u, points.size());
            for (const auto& point : points) {
                require(std::abs(point) > 0, "a point is 0");
            }
            require(points == std::get<IqResult>(second.at("point")).values, "twins of one seed differ");
        }},
        {"a slot has the module it is told to", [] {
            TwinOptions options;
            options.modules[8] = ModuleType::qtm;
            const auto twin = two_qubits::start_twin(options);
            Cluster cluster(twin.cluster_address());

            require_equal("cluster_qtm", cluster.get_modules().at(8).model);
            options.modules[-1] = ModuleType::qtm;
            require_throws<std::invalid_argument>([&] { two_qubits::start_twin(options); });
        }},
        {"a chip and its wiring are read and written", [] {
            const auto chip = Chip::from_file(two_qubits::get_path("chip.toml"));
            const auto wiring = Wiring::from_file(two_qubits::get_path("wiring.toml"));

            require(chip.to_json().find("\"transmons\"") != std::string::npos, "no transmons");
            require(wiring.to_json().find("\"drives\"") != std::string::npos, "no drives");
            const auto error = require_throws<Error>([] { Chip::from_toml("transmons = 3"); });
            require(error.kind() == ErrorKind::invalid_input, "the kind is another");
        }},
        {"a twin that was stopped is connected to no more", [] {
            auto twin = std::make_unique<Twin>(two_qubits::start_twin());
            const std::string address = twin->cluster_address();
            twin.reset();

            const auto error = require_throws<Error>([&] { Cluster(address, std::chrono::seconds(1)); });
            require(error.kind() == ErrorKind::connection, "the kind is another");
        }},
        {"a run with a wrong timeout does not touch the cluster", [] {
            const auto compiled = two_qubits::compile(two_qubits::one);
            const auto& instructions = compiled.clusters.at("cluster");
            const auto twin = two_qubits::start_twin();
            Cluster cluster(twin.cluster_address());

            for (const auto timeout : {std::chrono::hours(0), std::chrono::hours(-1), std::chrono::hours(2000)}) {
                require_throws<std::invalid_argument>([&] { cluster.run(instructions, timeout); });
            }

            const auto error = require_throws<Error>([&] { cluster.get_results(instructions); });
            const std::string message = error.what();
            require(message.find("were the instructions prepared?") != std::string::npos, message);
        }},
        {"a cluster can be moved", [] {
            const auto twin = two_qubits::start_twin();
            std::vector<Cluster> clusters;
            clusters.emplace_back(twin.cluster_address());
            Cluster cluster = std::move(clusters.front());

            require_equal("Qblox", cluster.get_identity().manufacturer);
            require_throws<Error>([&] { clusters.front().get_identity(); });
        }},
    };
}
