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

#include <atomic>
#include <cstdint>
#include <optional>
#include <stdexcept>
#include <string>
#include <thread>
#include <vector>

#include <qrace_control.hpp>
#include <qrace_control/twin.hpp>

#include "utils/testing.hpp"
#include "utils/two_qubits.hpp"

/// The generated layer against the library: what the package itself does not use of it.
inline std::vector<Test> layer_tests() {
    using namespace qrace_control::generated;
    namespace twin = qrace_twin::generated;
    return {
        {"the library that is loaded says the version of its source", [] {
            require(get_version() == std::string(version), "the library is of another version");
            require(twin::get_version() == std::string(twin::version), "the twin is of another version");
        }},
        {"an error is read on the thread that failed", [] {
            std::atomic<int> misplaced = 0;
            const auto parse = [&](const std::string& program, std::uint32_t line) {
                for (int round = 0; round < 200; round++) {
                    const auto error = require_throws<qrace::control::Error>([&] { qasm_parse(program); });
                    misplaced += error.line() == line ? 0 : 1;
                }
            };
            std::thread first(parse, "¤", 1);
            std::thread second(parse, "qubit q;\n\n  ¤", 3);
            first.join();
            second.join();

            require_equal(0, misplaced.load());
        }},
        {"a value no enum has is refused", [] {
            require_throws<std::invalid_argument>([] { schedule_read("{}", static_cast<Format>(99)); });
        }},
        {"structs cross both ways with their arrays", [] {
            const std::string program =
                "qubit q; bit c; c = measure q; output int[8] sign; sign = 1 - 2 * int(c); "
                "output array[bool, 2] flags; flags[0] = bool(c); flags[1] = true;";
            AcquisitionResult result;
            result.label = "c";
            result.protocol = AcquisitionProtocol::thresholded_iq_integration;
            result.bin_mode = BinMode::append;
            result.repetitions = 2;
            result.kind = ValuesKind::thresholded;
            result.values = {1.0, 0.0};

            const Outputs outputs = compute_outputs(program, nullptr, {result}, 2);
            const Output flags = outputs_get(outputs, 0);
            const Output sign = outputs_get(outputs, 1);

            require_equal(std::optional<std::string>("flags").value(), flags.name.value());
            require(flags.shape == std::vector<std::size_t>{2}, "the shape differs");
            require(flags.bools == std::vector<bool>{true, true, false, true}, "the flags differ");
            require(sign.integers == std::vector<std::int64_t>{-1, 1}, "the signs differ");
            require(sign.bools.empty(), "a sign is no truth value");
            const Numbers numbers = qblox_join_bits({result}, "c");
            require(numbers_get(numbers) == std::vector<std::uint64_t>{1, 0}, "the numbers differ");
        }},
        {"arrays that share a length must be as long as each other", [] {
            require(operation_stretch_delay(1e-7, {"a", "b"}, {0.5, 2.0}) != nullptr, "no operation was made");
            require_throws<std::invalid_argument>([] { operation_stretch_delay(1e-7, {"a", "b"}, {0.5}); });
        }},
        {"arrays in place cross both ways", [] {
            const auto transmon = [](const std::string& name) {
                twin::Transmon made;
                made.name = name;
                made.frequency = 4.8e9;
                made.anharmonicity = -230e6;
                made.rabi_frequency = 25e6;
                made.t1 = 60e-6;
                made.t2 = 50e-6;
                return made;
            };
            const auto resonator = [](const std::string& name) {
                twin::Resonator made;
                made.name = name;
                made.frequency = 6.5e9;
                made.dispersive_shift = -1e6;
                made.bare_frequency = 6.502e9;
                made.critical_amplitude = 0.5;
                made.internal_quality = 1e6;
                made.coupling_quality = 2e4;
                return made;
            };
            twin::ChipValues values;
            values.resonators = {resonator("q0"), resonator("q1")};
            values.transmons = {transmon("q0"), transmon("q1")};
            twin::Coupler coupler;
            coupler.name = "c0";
            coupler.transmons = {"q0", "q1"};
            coupler.couplings = {80e6, 90e6};
            coupler.max_frequency = 7e9;
            coupler.anharmonicity = -100e6;
            coupler.flux_per_current = 1.0;
            coupler.flux_per_amplitude = 1.0;
            values.couplers = {coupler};

            const twin::ChipValues read = twin::chip_get_values(twin::chip_new(values));

            require(read.couplers.at(0).transmons == coupler.transmons, "the transmons differ");
            require(read.couplers.at(0).couplings == coupler.couplings, "the couplings differ");
            require(!read.noise_seed.has_value(), "no seed was given");
        }},
    };
}
