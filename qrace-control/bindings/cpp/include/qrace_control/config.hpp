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

#include <filesystem>
#include <string>
#include <utility>

#include <qrace_control/detail/document.hpp>
#include <qrace_control/detail/generated.hpp>

namespace qrace::control {

/// How each gate is played on each qubit of a chip: a device configuration of qblox-scheduler.
class DeviceConfig {
public:
    /// Reads a file by the end of its name: `.json`, `.yaml` or `.yml`.
    static DeviceConfig from_file(const std::filesystem::path& path) {
        const detail::Document document = detail::read_document(path);
        return DeviceConfig(generated::device_config_read(document.text, document.format));
    }

    /// Reads the text of a JSON file.
    static DeviceConfig from_json(const std::string& text) {
        return DeviceConfig(generated::device_config_read(text, generated::Format::json));
    }

    /// Reads the text of a YAML file.
    static DeviceConfig from_yaml(const std::string& text) {
        return DeviceConfig(generated::device_config_read(text, generated::Format::yaml));
    }

    /// Gives what was read as the text of JSON.
    std::string to_json() const {
        return generated::device_config_to_json(handle_).value();
    }

    /// What the generated layer takes. A program has no use for it.
    const generated::DeviceConfig& handle() const {
        return handle_;
    }

private:
    explicit DeviceConfig(generated::DeviceConfig handle) : handle_(std::move(handle)) {}

    generated::DeviceConfig handle_;
};

/// The modules of a cluster, and what each output and input is wired to.
class HardwareConfig {
public:
    /// Reads a file by the end of its name: `.json`, `.yaml` or `.yml`.
    static HardwareConfig from_file(const std::filesystem::path& path) {
        const detail::Document document = detail::read_document(path);
        return HardwareConfig(generated::hardware_config_read(document.text, document.format));
    }

    /// Reads the text of a JSON file.
    static HardwareConfig from_json(const std::string& text) {
        return HardwareConfig(generated::hardware_config_read(text, generated::Format::json));
    }

    /// Reads the text of a YAML file.
    static HardwareConfig from_yaml(const std::string& text) {
        return HardwareConfig(generated::hardware_config_read(text, generated::Format::yaml));
    }

    /// Gives what was read as the text of JSON.
    std::string to_json() const {
        return generated::hardware_config_to_json(handle_).value();
    }

    /// What the generated layer takes. A program has no use for it.
    const generated::HardwareConfig& handle() const {
        return handle_;
    }

private:
    explicit HardwareConfig(generated::HardwareConfig handle) : handle_(std::move(handle)) {}

    generated::HardwareConfig handle_;
};

}  // namespace qrace::control
