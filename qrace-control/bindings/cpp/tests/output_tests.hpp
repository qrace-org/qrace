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

#include <string>
#include <variant>
#include <vector>

#include <qrace_control.hpp>
#include <qrace_control/twin.hpp>

#include "utils/testing.hpp"
#include "utils/two_qubits.hpp"

inline const std::string outputs_program = R"(
    include "stdgates.inc";
    qubit q;
    reset q;
    x q;
    bit c;
    c = measure q;
    output int[8] sign; sign = 1 - 2 * int(c);
    output float half; half = 0.5 * float(int(c));
    output array[uint, 2] pair; pair[0] = int(c); pair[1] = 2;
    output bit copy; copy = c;
)";

inline qrace::control::AcquisitionResult make_bits(const std::vector<double>& bits) {
    const qrace::control::Acquisition acquisition{
        qrace::control::AcquisitionProtocol::thresholded_iq_integration,
        qrace::control::BinMode::append,
        static_cast<std::uint32_t>(bits.size()),
    };
    return qrace::control::ThresholdedResult{acquisition, bits};
}

inline std::vector<Test> output_tests() {
    using namespace qrace::control;
    return {
        {"the outputs are worked out from the bits of each shot", [] {
            CompileOptions options;
            options.repetitions = 5;
            const auto compiled = two_qubits::compile(outputs_program, options);
            TwinOptions twin_options;
            twin_options.seed = 7;
            const auto twin = two_qubits::start_twin(twin_options);
            Cluster cluster(twin.cluster_address());
            const auto results = cluster.run(compiled.clusters.at("cluster"));
            const auto& bits = std::get<ThresholdedResult>(results.at("c")).values;

            const auto outputs = compute_outputs(outputs_program, results, 5);

            const Output& sign = outputs.at("sign");
            require(sign.type == OutputType::int_ && sign.width == 8 && sign.shape.empty(), "sign is another");
            std::vector<std::int64_t> signs;
            std::vector<double> halves;
            std::vector<std::int64_t> pairs;
            std::vector<bool> copies;
            for (const double bit : bits) {
                const auto whole = static_cast<std::int64_t>(bit);
                signs.push_back(1 - 2 * whole);
                halves.push_back(0.5 * bit);
                pairs.insert(pairs.end(), {whole, 2});
                copies.push_back(whole == 1);
            }
            require(std::get<std::vector<std::int64_t>>(sign.values) == signs, "sign has other values");
            require(std::get<std::vector<double>>(outputs.at("half").values) == halves, "half has other values");
            require(outputs.at("pair").shape == std::vector<std::size_t>{2}, "pair has another shape");
            require(std::get<std::vector<std::int64_t>>(outputs.at("pair").values) == pairs, "pair has other values");
            require(std::get<std::vector<bool>>(outputs.at("copy").values) == copies, "copy has other values");
            require_throws<Error>([&] { compute_outputs(outputs_program, {}, 5); });
        }},
        {"the bits of a register are joined into a number a shot", [] {
            const std::map<std::string, AcquisitionResult> results{
                {"c[0]", make_bits({1, 0, 1})}, {"c[1]", make_bits({0, 0, 1})}};

            require(join_bits(results, "c") == std::vector<std::uint64_t>{1, 0, 3}, "the numbers are others");
            require_throws<Error>([&] { join_bits(results, "d"); });
        }},
    };
}
