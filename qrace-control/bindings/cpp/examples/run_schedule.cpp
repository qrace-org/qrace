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

// Compiles a schedule, or reads a timed one, runs it on a cluster and prints what each label measured.
//
//   run_schedule ADDRESS SCHEDULE HARDWARE [DEVICE]
//
// The files are such as those of crates/interface/rust/examples/data: gates.json with a device configuration, or
// timed_schedule.json without one.

#include <iostream>
#include <stdexcept>
#include <string>
#include <variant>
#include <vector>

#include <qrace_control.hpp>

namespace {

void print_values(const std::string& label, const qrace::control::AcquisitionResult& result) {
    std::cout << label << ":";
    std::visit(
        [](const auto& measured) {
            using Result = std::decay_t<decltype(measured)>;
            if constexpr (std::is_same_v<Result, qrace::control::DistributionResult>) {
                for (const auto count : measured.counts) {
                    std::cout << " " << count;
                }
            } else if constexpr (std::is_same_v<Result, qrace::control::TimeTracesResult>) {
                std::cout << " " << measured.values.size() << " windows";
            } else {
                for (const auto& value : measured.values) {
                    std::cout << " " << value;
                }
            }
        },
        result);
    std::cout << "\n";
}

void run(const std::vector<std::string>& arguments) {
    if (arguments.size() != 3 && arguments.size() != 4) {
        throw std::invalid_argument("usage: run_schedule ADDRESS SCHEDULE HARDWARE [DEVICE]");
    }
    const auto timed = arguments.size() == 4
        ? qrace::control::compile_to_device(
              qrace::control::Schedule::from_file(arguments[1]), qrace::control::DeviceConfig::from_file(arguments[3]))
        : qrace::control::TimedSchedule::from_file(arguments[1]);
    const auto hardware = qrace::control::HardwareConfig::from_file(arguments[2]);
    const auto compiled = qrace::control::compile_timed_schedule(timed, hardware);
    if (compiled.clusters.size() != 1) {
        throw std::invalid_argument("this example runs a schedule that uses exactly one cluster");
    }

    qrace::control::Cluster cluster(arguments[0]);
    for (const auto& [label, result] : cluster.run(compiled.clusters.begin()->second)) {
        print_values(label, result);
    }
}

}  // namespace

int main(int count, char** values) {
    try {
        run({values + 1, values + count});
    } catch (const std::exception& error) {
        std::cerr << error.what() << "\n";
        return 1;
    }
}
