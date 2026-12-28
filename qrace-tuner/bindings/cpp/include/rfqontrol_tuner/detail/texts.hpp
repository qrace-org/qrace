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

#include <optional>
#include <string>
#include <vector>

namespace rfqontrol_tuner::detail {

/// Texts as the generated layer takes them.
inline std::vector<std::optional<std::string>> give_texts(const std::vector<std::string>& texts) {
    return {texts.begin(), texts.end()};
}

/// Texts that the library gives, none of which is null.
inline std::vector<std::string> read_texts(const std::vector<std::optional<std::string>>& texts) {
    std::vector<std::string> read;
    for (const std::optional<std::string>& text : texts) {
        read.push_back(text.value());
    }
    return read;
}

}  // namespace rfqontrol_tuner::detail
