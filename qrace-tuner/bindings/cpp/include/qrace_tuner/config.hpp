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

#include <qrace_tuner/detail/document.hpp>
#include <qrace_tuner/detail/generated.hpp>

namespace qrace::tuner {

/// What is known of the chip before it is tuned: tergite-tuner's `device_config.toml`.
class DeviceConfig {
public:
    /// Reads a file by the end of its name: `.json` or `.toml`.
    static DeviceConfig from_file(const std::filesystem::path& path) {
        const detail::Document document = detail::read_document(path);
        return DeviceConfig(generated::device_config_read(document.text, document.format));
    }

    /// Reads the text of a JSON file.
    static DeviceConfig from_json(const std::string& text) {
        return DeviceConfig(generated::device_config_read(text, generated::QraceControlFormat::json));
    }

    /// Reads the text of a TOML file.
    static DeviceConfig from_toml(const std::string& text) {
        return DeviceConfig(generated::device_config_read(text, generated::QraceControlFormat::toml));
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

/// How each node is run where its defaults do not do: tergite-tuner's `node_config.toml`.
class NodeConfig {
public:
    /// Reads a file by the end of its name: `.json` or `.toml`.
    static NodeConfig from_file(const std::filesystem::path& path) {
        const detail::Document document = detail::read_document(path);
        return NodeConfig(generated::node_config_read(document.text, document.format));
    }

    /// Reads the text of a JSON file.
    static NodeConfig from_json(const std::string& text) {
        return NodeConfig(generated::node_config_read(text, generated::QraceControlFormat::json));
    }

    /// Reads the text of a TOML file.
    static NodeConfig from_toml(const std::string& text) {
        return NodeConfig(generated::node_config_read(text, generated::QraceControlFormat::toml));
    }

    /// Gives what was read as the text of JSON.
    std::string to_json() const {
        return generated::node_config_to_json(handle_).value();
    }

    /// What the generated layer takes. A program has no use for it.
    const generated::NodeConfig& handle() const {
        return handle_;
    }

private:
    explicit NodeConfig(generated::NodeConfig handle) : handle_(std::move(handle)) {}

    generated::NodeConfig handle_;
};

/// The modules of each cluster, and what they are wired to: a hardware configuration of qblox-scheduler.
class HardwareConfig {
public:
    /// Reads a file by the end of its name: `.json`, `.yaml` or `.yml`.
    static HardwareConfig from_file(const std::filesystem::path& path) {
        const detail::Document document = detail::read_document(path);
        return HardwareConfig(generated::hardware_config_read(document.text, document.format));
    }

    /// Reads the text of a JSON file.
    static HardwareConfig from_json(const std::string& text) {
        return HardwareConfig(generated::hardware_config_read(text, generated::QraceControlFormat::json));
    }

    /// Reads the text of a YAML file.
    static HardwareConfig from_yaml(const std::string& text) {
        return HardwareConfig(generated::hardware_config_read(text, generated::QraceControlFormat::yaml));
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

/// The DAC that biases each coupler, its ramp and its limit: tergite-tuner's `spi_config.toml`.
class SpiConfig {
public:
    /// Reads a file by the end of its name: `.json` or `.toml`.
    static SpiConfig from_file(const std::filesystem::path& path) {
        const detail::Document document = detail::read_document(path);
        return SpiConfig(generated::spi_config_read(document.text, document.format));
    }

    /// Reads the text of a JSON file.
    static SpiConfig from_json(const std::string& text) {
        return SpiConfig(generated::spi_config_read(text, generated::QraceControlFormat::json));
    }

    /// Reads the text of a TOML file.
    static SpiConfig from_toml(const std::string& text) {
        return SpiConfig(generated::spi_config_read(text, generated::QraceControlFormat::toml));
    }

    /// Gives what was read as the text of JSON.
    std::string to_json() const {
        return generated::spi_config_to_json(handle_).value();
    }

    /// What the generated layer takes. A program has no use for it.
    const generated::SpiConfig& handle() const {
        return handle_;
    }

private:
    explicit SpiConfig(generated::SpiConfig handle) : handle_(std::move(handle)) {}

    generated::SpiConfig handle_;
};

/// How far a session may go. What is beyond a limit fails its node before it is played or set.
class Limits {
public:
    /// Reads a file by the end of its name: `.json` or `.toml`.
    static Limits from_file(const std::filesystem::path& path) {
        const detail::Document document = detail::read_document(path);
        return Limits(generated::limits_read(document.text, document.format));
    }

    /// Reads the text of a JSON file.
    static Limits from_json(const std::string& text) {
        return Limits(generated::limits_read(text, generated::QraceControlFormat::json));
    }

    /// Reads the text of a TOML file.
    static Limits from_toml(const std::string& text) {
        return Limits(generated::limits_read(text, generated::QraceControlFormat::toml));
    }

    /// Gives what was read as the text of JSON.
    std::string to_json() const {
        return generated::limits_to_json(handle_).value();
    }

    /// What the generated layer takes. A program has no use for it.
    const generated::Limits& handle() const {
        return handle_;
    }

private:
    explicit Limits(generated::Limits handle) : handle_(std::move(handle)) {}

    generated::Limits handle_;
};

/// What the nodes found of each qubit and coupler, and which of them it is calibrated for: tergite-tuner's
/// `results.json`.
class DeviceState {
public:
    /// Reads a file by the end of its name: `.json` or `.toml`.
    static DeviceState from_file(const std::filesystem::path& path) {
        const detail::Document document = detail::read_document(path);
        return DeviceState(generated::device_state_read(document.text, document.format));
    }

    /// Reads the text of a JSON file.
    static DeviceState from_json(const std::string& text) {
        return DeviceState(generated::device_state_read(text, generated::QraceControlFormat::json));
    }

    /// Reads the text of a TOML file.
    static DeviceState from_toml(const std::string& text) {
        return DeviceState(generated::device_state_read(text, generated::QraceControlFormat::toml));
    }

    /// Gives what was read as the text of JSON.
    std::string to_json() const {
        return generated::device_state_to_json(handle_).value();
    }

    /// Gives it as the text of a calibration seed file, `calibration.seed.toml`, which qrace-runner starts from.
    std::string to_calibration_seed() const {
        return generated::device_state_to_calibration_seed(handle_).value();
    }

    /// What the generated layer takes. A program has no use for it.
    const generated::DeviceState& handle() const {
        return handle_;
    }

private:
    friend class Session;

    explicit DeviceState(generated::DeviceState handle) : handle_(std::move(handle)) {}

    generated::DeviceState handle_;
};

}  // namespace qrace::tuner
