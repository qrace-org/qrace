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

#include <cstdint>
#include <filesystem>
#include <fstream>
#include <stdexcept>
#include <string>
#include <vector>

#include "utils/testing.hpp"
#include "utils/two_qubits.hpp"

/// Compiles a program that declares one input and waits for as long as it says.
inline std::string compile_with_input(
    const std::string& declaration,
    const std::string& delay,
    const qrace::control::Input& value
) {
    qrace::control::CompileOptions options;
    options.inputs["value"] = value;
    const std::string program = "input " + declaration + "; qubit q; delay[" + delay + "] q; bit c = measure q;";
    return two_qubits::compile(program, options).clusters.at("cluster").to_json();
}

/// Writes a file for a test, and removes it once the test is done with it.
class TemporaryFile {
public:
    TemporaryFile(const std::string& name, const std::string& text)
        : path(std::filesystem::temp_directory_path() / name) {
        std::ofstream(path, std::ios::binary) << text;
    }

    ~TemporaryFile() {
        std::filesystem::remove(path);
    }

    TemporaryFile(const TemporaryFile&) = delete;
    TemporaryFile& operator=(const TemporaryFile&) = delete;

    const std::filesystem::path path;
};

inline std::vector<Test> compile_tests() {
    using namespace qrace::control;
    return {
        {"a program is compiled for each cluster it runs on", [] {
            CompileOptions options;
            options.repetitions = 10;
            const auto compiled = two_qubits::compile(two_qubits::one, options);

            require_equal(1u, compiled.clusters.size());
            require_equal("cluster", compiled.clusters.begin()->first);
            require(compiled.generic.empty(), "no oscillator is outside the cluster");
        }},
        {"a document is read the same from a file and from a text", [] {
            const auto device = DeviceConfig::from_file(two_qubits::get_path("device.json"));
            const auto hardware = HardwareConfig::from_file(two_qubits::get_path("hardware.json"));

            require_equal(device.to_json(), DeviceConfig::from_json(device.to_json()).to_json());
            require_equal(hardware.to_json(), HardwareConfig::from_yaml(hardware.to_json()).to_json());
            require_throws<std::invalid_argument>([] { DeviceConfig::from_file("device.txt"); });
        }},
        {"a file that cannot be read is an error that names it", [] {
            const auto folder = std::filesystem::temp_directory_path() / "qrace-control-folder.json";
            std::filesystem::create_directories(folder);
            for (const auto& path : {std::filesystem::path("missing.json"), folder}) {
                const auto error = require_throws<std::runtime_error>([&] { DeviceConfig::from_file(path); });
                require(std::string(error.what()).find("cannot read " + path.string()) == 0, error.what());
            }
            std::filesystem::remove(folder);
        }},
        {"a file with a zero byte is refused, and not read up to it", [] {
            const auto chip = Chip::from_file(two_qubits::get_path("chip.toml"));
            const TemporaryFile file("qrace-control-zero-byte.json", chip.to_json() + std::string("\0garbage", 8));

            require_throws<std::invalid_argument>([&] { Chip::from_file(file.path); });
        }},
        {"a file with a byte order mark is read without it", [] {
            const auto device = DeviceConfig::from_file(two_qubits::get_path("device.json"));
            const TemporaryFile file("qrace-control-mark.JSON", "\xEF\xBB\xBF" + device.to_json());

            require_equal(device.to_json(), DeviceConfig::from_file(file.path).to_json());
        }},
        {"instructions are read back from the JSON they are written as", [] {
            const auto compiled = two_qubits::compile(two_qubits::one);
            const std::string json = compiled.clusters.at("cluster").to_json();

            require_equal(json, ClusterInstructions::from_json(json).to_json());
        }},
        {"an input is a number, a truth value or an array", [] {
            const std::string expected = compile_with_input("int value", "value * 100ns", 3);
            const std::vector<int> list = {1, 2};
            const Input table(std::vector<double>{7.0, 1.0, 2.0, 7.0}, {2, 2});

            require_equal(expected, compile_with_input("int value", "value * 100ns", std::uint64_t{3}));
            require_equal(expected, compile_with_input("float value", "value * 100ns", 3.0));
            require_equal(expected, compile_with_input("float value", "value * 100ns", 3));
            require_equal(expected, compile_with_input("duration value", "value", 3e-7));
            require_equal(expected, compile_with_input("bool value", "(1 + 2 * int(value)) * 100ns", true));
            require_equal(
                expected, compile_with_input("array[int, 2] value", "(value[0] + value[1]) * 100ns", list));
            require_equal(
                expected,
                compile_with_input("array[float, 2, 2] value", "(value[0, 1] + value[1, 0]) * 100ns", table));
            require_throws<std::invalid_argument>([] { Input(~std::uint64_t{0}); });
            require_throws<std::invalid_argument>([] { compile_with_input("int value", "value * 1ns", {}); });
        }},
        {"an included file is given as its text", [] {
            CompileOptions options;
            options.includes["mine.inc"] = "include \"stdgates.inc\"; gate flip a { x a; }";
            const auto compiled =
                two_qubits::compile("include \"mine.inc\"; qubit q; flip q; bit c = measure q;", options);

            const auto written =
                two_qubits::compile("include \"stdgates.inc\"; qubit q; x q; bit c = measure q;");
            require_equal(written.clusters.at("cluster").to_json(), compiled.clusters.at("cluster").to_json());
        }},
        {"dt is as long as it is told to be", [] {
            CompileOptions options;
            options.time_step = 4e-9;
            const auto compiled = two_qubits::compile("qubit q; delay[100dt] q; bit c = measure q;", options);

            const auto written = two_qubits::compile("qubit q; delay[400ns] q; bit c = measure q;");
            require_equal(written.clusters.at("cluster").to_json(), compiled.clusters.at("cluster").to_json());
        }},
        {"a mistake in a program is an error with where it is", [] {
            const auto error = require_throws<Error>([] { two_qubits::compile("qubit q;\n\n  ¤"); });

            require(error.kind() == ErrorKind::invalid_input, "the kind is another");
            require_equal(3u, error.line());
            require_equal(3u, error.column());
        }},
        {"what cannot be used is refused", [] {
            CompileOptions few_operations;
            few_operations.max_operations = 1;
            const auto error =
                require_throws<Error>([&] { two_qubits::compile(two_qubits::one, few_operations); });
            require(error.kind() == ErrorKind::unsupported, "the kind is another");

            CompileOptions negative_operations;
            negative_operations.max_operations = -1;
            CompileOptions negative_repetitions;
            negative_repetitions.repetitions = -1;
            for (const auto& options : {negative_operations, negative_repetitions}) {
                require_throws<std::invalid_argument>([&] { two_qubits::compile(two_qubits::one, options); });
            }
            require_throws<std::invalid_argument>([] { two_qubits::compile(std::string("qubit q;\0", 9)); });
        }},
    };
}
