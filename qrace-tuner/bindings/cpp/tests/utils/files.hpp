// This code is part of rfqontrol-tuner.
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

#include <filesystem>
#include <random>
#include <stdexcept>
#include <string>

/// A new folder, removed with what is in it.
class TemporaryFolder {
public:
    TemporaryFolder()
        : path_(std::filesystem::temp_directory_path() / ("rfqontrol-tuner-" + std::to_string(std::random_device()()))) {
        std::filesystem::create_directory(path_);
    }

    ~TemporaryFolder() {
        std::filesystem::remove_all(path_);
    }

    TemporaryFolder(const TemporaryFolder&) = delete;
    TemporaryFolder& operator=(const TemporaryFolder&) = delete;

    const std::filesystem::path& path() const {
        return path_;
    }

    /// Finds the one folder in it that has a file of this name.
    std::filesystem::path find_folder_of(const std::string& file_name) const {
        for (const auto& entry : std::filesystem::recursive_directory_iterator(path_)) {
            if (entry.path().filename() == file_name) {
                return entry.path().parent_path();
            }
        }
        throw std::logic_error("no " + file_name + " was written");
    }

private:
    std::filesystem::path path_;
};
