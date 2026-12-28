// This code is part of alqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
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
#include <cstdio>
#include <filesystem>
#include <fstream>
#include <memory>
#include <stdexcept>
#include <string>
#include <thread>

/// The server that stands in for one with quantum computers, which crates/remote/stand-in describes. It runs for as
/// long as this is held.
class StandIn {
public:
    /// Starts it from the folder of the repository, and waits until it says where it is.
    explicit StandIn(const std::filesystem::path& repository) {
        const std::filesystem::path output = std::filesystem::temp_directory_path() / "alqontrol-stand-in-cpp.txt";
        std::filesystem::remove(output);
        const std::string command = "cd '" + repository.string()
            + "' && exec cargo run --quiet --release --locked --package alqontrol-stand-in > '" + output.string() + "'";
        // Its input is a pipe of ours: it stops when that closes.
        input_.reset(popen(command.c_str(), "w"));
        const auto deadline = std::chrono::steady_clock::now() + std::chrono::minutes(10);
        while (true) {
            std::ifstream file(output);
            std::string line;
            if (std::getline(file, line) && !file.eof()) {
                url_ = line;
                return;
            }
            if (!input_ || std::chrono::steady_clock::now() > deadline) {
                throw std::runtime_error("the stand-in did not start");
            }
            std::this_thread::sleep_for(std::chrono::milliseconds(100));
        }
    }

    const std::string& url() const {
        return url_;
    }

private:
    struct Close {
        void operator()(std::FILE* pipe) const {
            pclose(pipe);
        }
    };

    std::unique_ptr<std::FILE, Close> input_;
    std::string url_;
};
