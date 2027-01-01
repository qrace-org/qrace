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

#include <cstddef>
#include <cstdint>
#include <filesystem>
#include <limits>
#include <map>
#include <optional>
#include <stdexcept>
#include <string>
#include <type_traits>
#include <utility>
#include <variant>
#include <vector>

#include <qrace_control/config.hpp>
#include <qrace_control/detail/document.hpp>
#include <qrace_control/detail/generated.hpp>

namespace qrace::control {

/// The value of an `input` of a program: a `bool`, a whole number, a `double`, or a
/// `std::vector` of them. A duration is in seconds.
class Input {
public:
    /// No value yet: a program is not compiled with it.
    Input() = default;

    template <typename T, typename = std::enable_if_t<std::is_arithmetic_v<T>>>
    Input(T value) : values_(std::vector<Element<T>>{convert(value)}) {}

    template <typename T, typename = std::enable_if_t<std::is_arithmetic_v<T>>>
    Input(const std::vector<T>& values) : Input(values, {values.size()}) {}

    /// An array of several dimensions, its values row by row:
    /// `Input(std::vector<double>{1, 2, 3, 4, 5, 6}, {2, 3})` is of two rows.
    template <typename T, typename = std::enable_if_t<std::is_arithmetic_v<T>>>
    Input(const std::vector<T>& values, std::vector<std::size_t> dimensions)
        : values_(convert_all(values)), dimensions_(std::move(dimensions)) {}

    /// Gives the input to the library, under the name the program has for it.
    void add_to(const generated::ConversionOptions& options, const std::string& name) const {
        if (const auto* bools = std::get_if<std::vector<bool>>(&values_)) {
            generated::conversion_options_add_bools(options, name, *bools, dimensions_);
        } else if (const auto* integers = std::get_if<std::vector<std::int64_t>>(&values_)) {
            generated::conversion_options_add_integers(options, name, *integers, dimensions_);
        } else if (const auto* floats = std::get_if<std::vector<double>>(&values_)) {
            generated::conversion_options_add_floats(options, name, *floats, dimensions_);
        } else {
            throw std::invalid_argument("the input '" + name + "' has no value");
        }
    }

private:
    /// What the library takes a number of the type `T` as.
    template <typename T>
    using Element = std::conditional_t<
        std::is_same_v<T, bool>,
        bool,
        std::conditional_t<std::is_integral_v<T>, std::int64_t, double>>;

    template <typename T>
    static Element<T> convert(T value) {
        if constexpr (std::is_unsigned_v<T> && sizeof(T) == sizeof(std::int64_t)) {
            if (value > static_cast<T>(std::numeric_limits<std::int64_t>::max())) {
                throw std::invalid_argument("an input is a whole number of at most 63 bits");
            }
        }
        return static_cast<Element<T>>(value);
    }

    template <typename T>
    static std::vector<Element<T>> convert_all(const std::vector<T>& values) {
        std::vector<Element<T>> converted;
        converted.reserve(values.size());
        for (const T value : values) {
            converted.push_back(convert(value));
        }
        return converted;
    }

    std::variant<std::monostate, std::vector<bool>, std::vector<std::int64_t>, std::vector<double>> values_;
    /// None for one value.
    std::vector<std::size_t> dimensions_;
};

/// How a program is compiled.
struct CompileOptions {
    /// How many times the program is run.
    int repetitions = 1;
    /// The value of each `input` of the program, by name.
    std::map<std::string, Input> inputs{};
    /// The text of each file the program includes, by the name it is included as.
    std::map<std::string, std::string> includes{};
    /// How long `1dt` is, in seconds.
    std::optional<double> time_step{};
    /// The most operations the program may come to. There is no limit if left out.
    std::optional<std::int64_t> max_operations{};
    /// How a `for` that the instrument can loop over is written: as a loop, or pass after pass.
    std::optional<generated::LoopStrategy> loop_strategy{};
};

/// What one cluster does to run a program: its settings, and what each of its sequencers plays.
class ClusterInstructions {
public:
    explicit ClusterInstructions(generated::ClusterInstructions handle) : handle_(std::move(handle)) {}

    /// Reads what `to_json` gave, as in another process than compiled it.
    static ClusterInstructions from_json(const std::string& text) {
        return ClusterInstructions(generated::cluster_instructions_read(text, generated::Format::json));
    }

    /// Gives the instructions as the text of JSON.
    std::string to_json() const {
        return generated::cluster_instructions_to_json(handle_).value();
    }

    /// What the generated layer takes. A program has no use for it.
    const generated::ClusterInstructions& handle() const {
        return handle_;
    }

private:
    generated::ClusterInstructions handle_;
};

/// A program as instructions, for every cluster it runs on.
struct CompiledInstructions {
    /// The instructions of each cluster, by its name in the hardware configuration.
    std::map<std::string, ClusterInstructions> clusters;
    /// What to set the local oscillators outside the clusters to, by name: `lo0.frequency`, in
    /// hertz, or `lo0.power`.
    std::map<std::string, double> generic;
};

namespace detail {

/// Copies options into the library.
inline generated::ConversionOptions write_options(const CompileOptions& options) {
    generated::ConversionOptions handle = generated::conversion_options_new();
    for (const auto& [name, input] : options.inputs) {
        input.add_to(handle, name);
    }
    for (const auto& [name, text] : options.includes) {
        generated::conversion_options_add_include(handle, name, text);
    }
    if (options.time_step) {
        generated::conversion_options_set_time_step(handle, *options.time_step);
    }
    if (options.loop_strategy) {
        generated::conversion_options_set_loop_strategy(handle, static_cast<std::uint32_t>(*options.loop_strategy));
    }
    if (options.max_operations) {
        if (*options.max_operations < 0) {
            throw std::invalid_argument("the most operations are 0 or more");
        }
        generated::conversion_options_set_max_operations(handle, static_cast<std::uint64_t>(*options.max_operations));
    }
    return handle;
}

inline CompiledInstructions read_compiled(const generated::CompiledInstructions& handle) {
    CompiledInstructions compiled;
    const std::size_t cluster_count = generated::compiled_instructions_get_name_count(handle);
    for (std::size_t i = 0; i < cluster_count; i++) {
        const std::string name = generated::compiled_instructions_get_name(handle, i).value();
        compiled.clusters.emplace(name, generated::compiled_instructions_get_cluster(handle, name));
    }
    const std::size_t setting_count = generated::compiled_instructions_get_generic_count(handle);
    for (std::size_t i = 0; i < setting_count; i++) {
        const auto [name, value] = generated::compiled_instructions_get_generic(handle, i);
        compiled.generic.emplace(name.value(), value);
    }
    return compiled;
}

}  // namespace detail

/// Compiles an OpenQASM 3 program for a chip and the clusters that are wired to it. What it gives
/// is run with `Cluster::run`.
inline CompiledInstructions compile(
    const std::string& program,
    const DeviceConfig& device,
    const HardwareConfig& hardware,
    const CompileOptions& options = {}
) {
    if (options.repetitions < 0) {
        throw std::invalid_argument("a program is run 0 times or more");
    }
    const auto repetitions = static_cast<std::uint32_t>(options.repetitions);
    const generated::ConversionOptions handle = detail::write_options(options);
    return detail::read_compiled(
        generated::compile(program, device.handle(), hardware.handle(), repetitions, handle));
}

/// Compiles the program in a file, as `compile` does.
inline CompiledInstructions compile_file(
    const std::filesystem::path& path,
    const DeviceConfig& device,
    const HardwareConfig& hardware,
    const CompileOptions& options = {}
) {
    return compile(detail::read_text(path), device, hardware, options);
}

/// Reads what a program, and the files it includes, declare, without converting it, and gives it as
/// the text of JSON. Registers of any size are reported, and what a conversion would refuse is not
/// looked for. `includes` has the text of each file the program includes, by the name it is included as.
inline std::string inspect_program(
    const std::string& program,
    const std::map<std::string, std::string>& includes = {}
) {
    CompileOptions options;
    options.includes = includes;
    return generated::qasm_inspect(program, detail::write_options(options)).value();
}

}  // namespace qrace::control
