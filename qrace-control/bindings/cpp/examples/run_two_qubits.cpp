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

// Sets the flux bias of each qubit on an SPI rack, then runs an OpenQASM 3 program on a cluster and counts what
// each bit measured.
//
//   run_two_qubits ADDRESS PORT S4G PROGRAM DEVICE HARDWARE CURRENT...
//
// The arguments are the address of the cluster, the serial port of the rack, the address of its S4g module, the
// three files, such as the two_qubits ones of crates/interface/rust/examples/data, and a current in amperes for
// each DAC of the module from 0 up: the bias of the flux line of each qubit.

#include <algorithm>
#include <iostream>
#include <stdexcept>
#include <string>
#include <variant>
#include <vector>

#include <qrace_control.hpp>

namespace {

constexpr int shots = 1024;
// A flux bias goes to its value at 10 mA a second, in steps of 0.1 mA.
constexpr qrace::control::Ramp ramp{10e-3, 0.1e-3};

/// Ramps each DAC of an S4g to its current. If one cannot be set, those before it are ramped back to what they
/// were.
void set_biases(const std::string& port, int module, const std::vector<double>& currents) {
    qrace::control::SpiRack rack(port);
    rack.add_spi_module(module, qrace::control::SpiModuleType::s4g);
    std::vector<double> previous;
    try {
        for (std::size_t i = 0; i < currents.size(); i++) {
            const int dac = static_cast<int>(i);
            rack.set_ramp(module, dac, ramp);
            previous.push_back(rack.get_current(module, dac));
            rack.set_current(module, dac, currents[i]);
        }
    } catch (const qrace::control::Error&) {
        for (std::size_t i = 0; i < previous.size(); i++) {
            rack.set_current(module, static_cast<int>(i), previous[i]);
        }
        throw;
    }
    for (std::size_t i = 0; i < currents.size(); i++) {
        std::cout << "flux bias " << i << ": " << rack.get_current(module, static_cast<int>(i)) << " A\n";
    }
}

void print_bit_counts(const std::map<std::string, qrace::control::AcquisitionResult>& results) {
    for (const auto& [label, result] : results) {
        const auto* bits = std::get_if<qrace::control::ThresholdedResult>(&result);
        if (bits == nullptr) {
            std::cout << label << ": not a bit\n";
            continue;
        }
        const auto zeros = std::count(bits->values.begin(), bits->values.end(), 0.0);
        const auto ones = std::count(bits->values.begin(), bits->values.end(), 1.0);
        const auto missing = static_cast<std::ptrdiff_t>(bits->values.size()) - zeros - ones;
        std::cout << label << ": " << zeros << " zeros, " << ones << " ones, " << missing << " not measured\n";
    }
}

void run(const std::vector<std::string>& arguments) {
    if (arguments.size() < 7 || arguments.size() > 10) {
        throw std::invalid_argument("usage: run_two_qubits ADDRESS PORT S4G PROGRAM DEVICE HARDWARE CURRENT...");
    }
    std::vector<double> currents;
    for (std::size_t i = 6; i < arguments.size(); i++) {
        currents.push_back(std::stod(arguments[i]));
    }

    // Compile first: a program that cannot run changes no bias.
    qrace::control::CompileOptions options;
    options.repetitions = shots;
    const auto compiled = qrace::control::compile_file(
        arguments[3],
        qrace::control::DeviceConfig::from_file(arguments[4]),
        qrace::control::HardwareConfig::from_file(arguments[5]),
        options);
    if (compiled.clusters.size() != 1) {
        throw std::invalid_argument("this example runs a program that uses exactly one cluster");
    }
    const auto& [name, instructions] = *compiled.clusters.begin();

    // Reach the cluster next: one that is not there changes no bias either.
    qrace::control::Cluster cluster(arguments[0]);
    set_biases(arguments[1], std::stoi(arguments[2]), currents);
    std::cout << shots << " shots on " << name << "\n";
    print_bit_counts(cluster.run(instructions));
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
