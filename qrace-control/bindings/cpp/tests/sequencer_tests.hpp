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

#include <cmath>
#include <map>
#include <string>
#include <vector>

#include <qrace_control.hpp>

#include "utils/emulator.hpp"
#include "utils/testing.hpp"
#include "utils/two_qubits.hpp"

inline constexpr int qcm_slot = 2;
inline constexpr int qrm_slot = 4;
inline constexpr int bin_count = 10;

inline qrace::control::Sequence make_acquiring() {
    const std::string program = R"(
            move    0, R0     # bin
            move    10, R1    # bins left
            move    0, R2     # weight
      shot: play    0, 0, 4
            acquire_weighed 0, R0, R2, R2, 100
            add     R0, 1, R0
            wait    1000
            loop    R1, @shot
            stop
    )";
    return qrace::control::Sequence(
        program,
        {{"block", {std::vector<double>(4, 0.5), 0}}},
        {{"flat", {std::vector<double>(4, 1.0), 0}}},
        {{"averaged", {bin_count, 0}}, {"single", {1, 1}}});
}

/// A cluster of an emulator of its own.
struct EmulatedCluster {
    explicit EmulatedCluster(const std::string& modules = "")
        : emulator("qblox --port 0 " + modules), cluster(emulator.address()) {}

    Emulator emulator;
    qrace::control::Cluster cluster;
};

inline std::vector<Test> sequencer_tests() {
    using namespace qrace::control;
    return {
        {"a sequence runs and its acquisitions come back", [] {
            EmulatedCluster emulated;
            Cluster& cluster = emulated.cluster;

            cluster.upload_sequence(qrm_slot, 0, make_acquiring());
            cluster.arm_sequencer(qrm_slot, 0);
            const auto armed = cluster.get_sequencer_status(qrm_slot, 0);
            cluster.start_sequencer(qrm_slot, 0);
            const auto stopped = cluster.wait_for_sequencer(qrm_slot, 0);
            const auto acquisitions = cluster.get_acquisitions(qrm_slot, 0);
            cluster.stop_sequencer(qrm_slot, 0);
            cluster.check_error_queue();

            require(armed.state == SequencerStates::armed, "it was not armed");
            require(stopped.state == SequencerStates::stopped && stopped.err_flags.empty(), "it did not stop well");
            const auto& bins = acquisitions.at("averaged").bins;
            require_equal(static_cast<std::size_t>(bin_count), bins.path0.size());
            require(bins.avg_cnt == std::vector<std::uint32_t>(bin_count, 1), "a bin was not acquired once");
            require(std::isnan(acquisitions.at("single").bins.path0.at(0)), "an unused bin holds a number");
            require_equal(1, acquisitions.at("single").index);
        }},
        {"a sequencer configuration is updated in part", [] {
            EmulatedCluster emulated;
            Cluster& cluster = emulated.cluster;
            const std::string before = cluster.get_sequencer_config(qcm_slot, 0);

            cluster.update_sequencer_config(qcm_slot, 0, R"({"/awg/0/nco/freq_hz": 50e6})");
            const std::string after = cluster.get_sequencer_config(qcm_slot, 0);
            cluster.update_sequencer_config(qcm_slot, 0, R"({"/awg/0/nco/freq_hz": 0.0})");

            require(after != before, "nothing was changed");
            require_equal(before, cluster.get_sequencer_config(qcm_slot, 0));
            require_throws<qrace::control::Error>(
                [&] { cluster.update_sequencer_config(qcm_slot, 0, R"({"/awg/0/nco/x": 1})"); });
        }},
        // The numbers are those of the Python wrapper: a waveform, a weight or a path in the place of another
        // changes them.
        {"each path plays its waveform and is weighed by its weight", [] {
            const Sequence sequence(
                "set_mrk 15\nplay 0, 1, 4\nacquire_weighed 0, 0, 0, 1, 1000\nstop",
                {{"i", {std::vector<double>(1200, 0.5), 0}}, {"q", {std::vector<double>(1200, 0.25), 1}}},
                {{"first", {std::vector<double>(600, 1.0), 0}}, {"second", {std::vector<double>(600, 0.5), 1}}},
                {{"m", {1, 0}}});
            TwinOptions options;
            options.seed = 7;
            const auto twin = two_qubits::start_twin(options);
            Cluster cluster(twin.cluster_address());

            cluster.upload_sequence(qrm_slot, 0, sequence);
            cluster.arm_sequencer(qrm_slot, 0);
            cluster.start_sequencer(qrm_slot, 0);
            cluster.wait_for_sequencer(qrm_slot, 0);
            const auto bins = cluster.get_acquisitions(qrm_slot, 0).at("m").bins;

            require(std::abs(bins.path0.at(0) - 25.323410034179688) < 1e-4, "path 0 is another");
            require(std::abs(bins.path1.at(0) - 6.4148454666137695) < 1e-4, "path 1 is another");
        }},
        {"a sequence file is read, and a misspelled key of one is refused", [] {
            const std::string data = two_qubits::get_path("../../../../interface/rust/examples/data/");
            EmulatedCluster emulated;

            emulated.cluster.upload_sequence(qrm_slot, 0, Sequence::from_file(data + "sequence.json"));

            const auto error = require_throws<Error>(
                [] { Sequence::from_json(R"({"program": "stop", "weigths": {}})"); });
            require(error.kind() == ErrorKind::invalid_input, "the kind is another");
            require(std::string(error.what()).find("weigths") != std::string::npos, error.what());
        }},
        {"every sequencer is started and stopped and a scope kept", [] {
            EmulatedCluster emulated;
            Cluster& cluster = emulated.cluster;
            cluster.upload_sequence(qrm_slot, 0, make_acquiring());
            cluster.arm_sequencer(qrm_slot, 0);

            cluster.start_all_sequencers();
            cluster.wait_for_sequencer(qrm_slot, 0);
            cluster.store_scope_acquisition(qrm_slot, 0, "single");
            const auto stored = cluster.get_acquisitions(qrm_slot, 0);
            cluster.delete_acquisition_data(qrm_slot, 0);
            const auto deleted = cluster.get_acquisitions(qrm_slot, 0);
            cluster.stop_all_sequencers();

            require_equal(16384u, stored.at("single").scope_path0.data.size());
            require(deleted.at("averaged").bins.avg_cnt == std::vector<std::uint32_t>(bin_count, 0), "bins are kept");
        }},
        {"settings and channel maps are set and read back", [] {
            EmulatedCluster emulated("--module 2=qcm-rf --module 4=qrm-rf --module 6=qtm");
            Cluster& cluster = emulated.cluster;

            cluster.set_channel_map(qcm_slot, 0, {{0}, {1}});
            cluster.set_acquisition_channel_map(qrm_slot, 0, {{0}, {1}});
            cluster.update_sequencer_config(qcm_slot, 0, R"({"/seq_proc/sync_en": true})");
            cluster.set_module_parameter(qcm_slot, ModuleParameter::dac_offset, 1, 0.25);
            cluster.update_scope_config(qrm_slot, "{}");
            cluster.set_reference_source(false);
            cluster.update_io_channel_config(6, 0, R"({"out_mode": "high"})");

            require(cluster.get_channel_map(qcm_slot, 0).path1 == std::vector<std::uint32_t>{1}, "path 1 is another");
            require(cluster.get_acquisition_channel_map(qrm_slot, 0).path0 == std::vector<std::uint32_t>{0},
                    "path 0 is another");
            require(cluster.get_sequencer_config(qcm_slot, 0).find("sync_en") != std::string::npos, "no sync_en");
            const double offset = cluster.get_module_parameter(qcm_slot, ModuleParameter::dac_offset, 1);
            require(std::abs(offset - 0.25) < 1e-3, "the offset is another");
            require(cluster.get_scope_config(qrm_slot).front() == '{', "no configuration of the scope");
            require(cluster.get_io_channel_config(6, 0).find("high") != std::string::npos, "not high");
            cluster.get_io_channel_scope_data(6, 0);
        }},
        {"a slot below zero is refused", [] {
            EmulatedCluster emulated;
            require_throws<std::invalid_argument>([&] { emulated.cluster.arm_sequencer(-1, 0); });
        }},
    };
}
