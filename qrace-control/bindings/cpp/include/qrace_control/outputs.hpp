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
#include <map>
#include <optional>
#include <string>
#include <type_traits>
#include <utility>
#include <variant>
#include <vector>

#include <qrace_control/compile.hpp>
#include <qrace_control/detail/check.hpp>
#include <qrace_control/results.hpp>

namespace qrace::control {

using OutputType = generated::OutputType;

/// What one `output` of a program is in each repetition.
struct Output {
    OutputType type;
    /// The width in bits it is declared with, if it is with one.
    std::optional<int> width;
    /// Empty for one value.
    std::vector<std::size_t> shape;
    /// The values repetition by repetition: `bool`s of a `bool` or a `bit`, whole numbers of an `int` or a
    /// `uint`, and `double`s of a `float` or an `angle`.
    std::variant<std::vector<bool>, std::vector<std::int64_t>, std::vector<double>> values;
};

/// What a program was compiled with, which its outputs are computed with.
struct OutputOptions {
    std::map<std::string, Input> inputs{};
    std::map<std::string, std::string> includes{};
    std::optional<double> time_step{};
    /// The device whose gates are timed, or null. It is only read during the call.
    const DeviceConfig* device = nullptr;
    std::optional<generated::LoopStrategy> loop_strategy{};
};

namespace detail {

/// Copies results into what the library takes.
inline std::vector<generated::AcquisitionResult> write_results(
    const std::map<std::string, AcquisitionResult>& results
) {
    std::vector<generated::AcquisitionResult> written;
    for (const auto& [label, result] : results) {
        generated::AcquisitionResult item;
        item.label = label;
        std::visit(
            [&item](const auto& values) {
                using Result = std::decay_t<decltype(values)>;
                item.protocol = values.protocol;
                item.bin_mode = values.bin_mode;
                item.repetitions = values.repetitions;
                if constexpr (std::is_same_v<Result, IqResult>) {
                    item.kind = generated::ValuesKind::iq;
                    for (const auto& point : values.values) {
                        item.values.push_back(point.real());
                        item.imaginary.push_back(point.imag());
                    }
                } else if constexpr (std::is_same_v<Result, DistributionResult>) {
                    item.kind = generated::ValuesKind::distribution;
                    item.counts = values.counts;
                    item.occurrences = values.occurrences;
                } else if constexpr (std::is_same_v<Result, TimeTracesResult>) {
                    item.kind = generated::ValuesKind::time_traces;
                    for (const auto& trace : values.values) {
                        item.values.insert(item.values.end(), trace.begin(), trace.end());
                        item.trace_ends.push_back(item.values.size());
                    }
                } else {
                    if constexpr (std::is_same_v<Result, ThresholdedResult>) {
                        item.kind = generated::ValuesKind::thresholded;
                    } else if constexpr (std::is_same_v<Result, CountsResult>) {
                        item.kind = generated::ValuesKind::counts;
                    } else {
                        item.kind = generated::ValuesKind::times;
                    }
                    item.values = values.values;
                }
                // The library takes as many imaginary parts as values.
                item.imaginary.resize(item.values.size());
            },
            result);
        written.push_back(std::move(item));
    }
    return written;
}

inline Output read_output(const generated::Output& output) {
    Output read{output.output_type, std::nullopt, output.shape, std::vector<bool>{}};
    if (output.width != 0) {
        read.width = static_cast<int>(output.width);
    }
    switch (output.output_type) {
    case OutputType::bool_:
    case OutputType::bit: read.values = output.bools; break;
    case OutputType::int_:
    case OutputType::uint: read.values = output.integers; break;
    case OutputType::float_:
    case OutputType::angle: read.values = output.floats; break;
    }
    return read;
}

}  // namespace detail

/// Gives what each `output` of a program is in each repetition, from what a run of it measured.
inline std::map<std::string, Output> compute_outputs(
    const std::string& program,
    const std::map<std::string, AcquisitionResult>& results,
    int repetitions,
    const OutputOptions& options = {}
) {
    CompileOptions conversion;
    conversion.inputs = options.inputs;
    conversion.includes = options.includes;
    conversion.time_step = options.time_step;
    conversion.loop_strategy = options.loop_strategy;
    const generated::ConversionOptions handle = detail::write_options(conversion);
    if (options.device != nullptr) {
        generated::conversion_options_set_device(handle, options.device->handle());
    }
    const generated::Outputs outputs = generated::compute_outputs(
        program, handle, detail::write_results(results), detail::check_count(repetitions, "repetitions"));
    std::map<std::string, Output> read;
    const std::size_t count = generated::outputs_get_count(outputs);
    for (std::size_t i = 0; i < count; i++) {
        const generated::Output output = generated::outputs_get(outputs, i);
        read.emplace(output.name.value(), detail::read_output(output));
    }
    return read;
}

/// Joins the bits of a register, as `c[0]` and `c[1]`, into one number a repetition, `c[0]` its lowest bit.
inline std::vector<std::uint64_t> join_bits(
    const std::map<std::string, AcquisitionResult>& results,
    const std::string& register_name
) {
    return generated::numbers_get(generated::qblox_join_bits(detail::write_results(results), register_name));
}

}  // namespace qrace::control
