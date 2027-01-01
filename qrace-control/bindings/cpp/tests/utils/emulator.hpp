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

#include <poll.h>
#include <signal.h>
#include <unistd.h>

#include <cstdio>
#include <cstdlib>
#include <stdexcept>
#include <string>

/// A `qrace-instruments-emulator` of the repository, which is killed when this is destroyed. The scripts that run the
/// tests build it first.
class Emulator {
public:
    explicit Emulator(const std::string& arguments) {
        // The shell says which process becomes the emulator, so that it can be stopped.
        const std::string command = "echo $$; exec '" + get_binary() + "' " + arguments;
        output_ = ::popen(command.c_str(), "r");
        if (output_ == nullptr) {
            throw std::runtime_error("the emulator could not be started");
        }
        process_ = static_cast<pid_t>(std::atol(read_line().c_str()));
        try {
            const std::string said = read_line();
            address_ = said.substr(said.rfind(' ') + 1);
        } catch (...) {
            stop();
            throw;
        }
    }

    Emulator(const Emulator&) = delete;
    Emulator& operator=(const Emulator&) = delete;

    ~Emulator() {
        stop();
    }

    const std::string& address() const {
        return address_;
    }

private:
    void stop() {
        ::kill(process_, SIGKILL);
        ::pclose(output_);
    }

    static std::string get_binary() {
        const std::string this_file = __FILE__;
        const std::string folder = this_file.substr(0, this_file.rfind('/'));
        const char* target = std::getenv("CARGO_TARGET_DIR");
        const std::string built = target != nullptr ? target : folder + "/../../../../target";
        return built + "/release/qrace-instruments-emulator";
    }

    /// Reads one line, or fails if none comes within five seconds.
    std::string read_line() {
        std::string line;
        char letter = 0;
        pollfd waited{::fileno(output_), POLLIN, 0};
        while (::poll(&waited, 1, 5000) == 1 && ::read(waited.fd, &letter, 1) == 1) {
            if (letter == '\n') {
                return line;
            }
            line += letter;
        }
        throw std::runtime_error("the emulator said nothing");
    }

    FILE* output_ = nullptr;
    pid_t process_ = 0;
    std::string address_;
};
