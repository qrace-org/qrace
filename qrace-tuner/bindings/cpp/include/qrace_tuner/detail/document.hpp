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

#include <algorithm>
#include <filesystem>
#include <fstream>
#include <iterator>
#include <stdexcept>
#include <string>

#include <qrace_tuner/detail/generated.hpp>

namespace qrace::tuner::detail {

/// The text of a file, and the format that the end of its name says it is in.
struct Document {
    std::string text;
    generated::QraceControlFormat format;
};

inline generated::QraceControlFormat get_format(const std::filesystem::path& path) {
    std::string extension = path.extension().string();
    std::transform(extension.begin(), extension.end(), extension.begin(), [](char letter) {
        return letter >= 'A' && letter <= 'Z' ? static_cast<char>(letter - 'A' + 'a') : letter;
    });
    if (extension == ".json") {
        return generated::QraceControlFormat::json;
    }
    if (extension == ".toml") {
        return generated::QraceControlFormat::toml;
    }
    if (extension == ".yaml" || extension == ".yml") {
        return generated::QraceControlFormat::yaml;
    }
    throw std::invalid_argument("the name of " + path.string() + " ends in none of .json, .toml, .yaml and .yml");
}

/// Reads the text of a file, without the mark that some editors start one with.
inline std::string read_text(const std::filesystem::path& path) {
    static const std::string byte_order_mark = "\xEF\xBB\xBF";
    if (std::filesystem::is_directory(path)) {
        throw std::runtime_error("cannot read " + path.string() + ", which is a folder");
    }
    std::ifstream file(path, std::ios::binary);
    std::string text{std::istreambuf_iterator<char>(file), std::istreambuf_iterator<char>()};
    if (!file) {
        throw std::runtime_error("cannot read " + path.string());
    }
    if (text.find('\0') != std::string::npos) {
        throw std::invalid_argument(path.string() + " has a zero byte in it, which no text has");
    }
    if (text.compare(0, byte_order_mark.size(), byte_order_mark) == 0) {
        text.erase(0, byte_order_mark.size());
    }
    return text;
}

/// Reads a file whose name ends in `.json`, `.toml`, `.yaml` or `.yml`.
inline Document read_document(const std::filesystem::path& path) {
    const generated::QraceControlFormat format = get_format(path);
    return {read_text(path), format};
}

}  // namespace qrace::tuner::detail
