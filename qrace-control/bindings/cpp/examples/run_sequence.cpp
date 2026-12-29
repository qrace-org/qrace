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

// Runs a sequence file on one sequencer of a cluster and prints what it acquired.
//
//   run_sequence ADDRESS SLOT SEQUENCER SEQUENCE
//
// The sequence is such a file as crates/interface/rust/examples/data/sequence.json.

#include <iostream>
#include <stdexcept>
#include <string>
#include <vector>

#include <qrace_control.hpp>

namespace {

void print_values(const std::vector<double>& values) {
    for (const double value : values) {
        std::cout << " " << value;
    }
}

void run(const std::vector<std::string>& arguments) {
    if (arguments.size() != 4) {
        throw std::invalid_argument("usage: run_sequence ADDRESS SLOT SEQUENCER SEQUENCE");
    }
    const int slot = std::stoi(arguments[1]);
    const int sequencer = std::stoi(arguments[2]);
    const auto sequence = qrace::control::Sequence::from_file(arguments[3]);

    qrace::control::Cluster cluster(arguments[0]);
    const auto identity = cluster.get_identity();
    std::cout << "Connected to " << identity.manufacturer << " " << identity.model << "\n";
    const auto modules = cluster.get_modules();
    for (const auto& [number, module] : modules) {
        std::cout << "  slot " << number << ": " << module.model << "\n";
    }

    cluster.upload_sequence(slot, sequencer, sequence);
    cluster.arm_sequencer(slot, sequencer);
    cluster.start_sequencer(slot, sequencer);
    const auto status = cluster.wait_for_sequencer(slot, sequencer);
    std::cout << "Sequencer " << sequencer << " in slot " << slot
              << (status.state == qrace::control::SequencerStates::stopped ? ": stopped" : ": not stopped") << "\n";

    if (modules.at(slot).model == "cluster_qrm") {
        for (const auto& [name, acquisition] : cluster.get_acquisitions(slot, sequencer)) {
            std::cout << name << ": path 0";
            print_values(acquisition.bins.path0);
            std::cout << ", path 1";
            print_values(acquisition.bins.path1);
            std::cout << "\n";
        }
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
