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

#include <complex>
#include <cstddef>
#include <cstdint>
#include <map>
#include <stdexcept>
#include <string>
#include <utility>
#include <variant>
#include <vector>

#include <qrace_control/detail/generated.hpp>

namespace qrace::control {

/// How an acquisition is made.
using AcquisitionProtocol = generated::AcquisitionProtocol;
/// What repeating a program does to an acquisition.
using BinMode = generated::BinMode;

/// What every result has.
struct Acquisition {
    /// How the acquisition was made.
    AcquisitionProtocol protocol;
    /// What repeating the program did to it.
    BinMode bin_mode;
    /// How many repetitions the values hold: 1 if they were averaged into one.
    std::uint32_t repetitions;
};

/// A 0 or a 1 for each repetition, or the fraction that were 1 if they were averaged.
struct ThresholdedResult : Acquisition {
    /// The values, one repetition after the other.
    std::vector<double> values;
};

/// Points of the IQ plane.
struct IqResult : Acquisition {
    /// The points, one repetition after the other.
    std::vector<std::complex<double>> values;
};

/// Counts of triggers.
struct CountsResult : Acquisition {
    /// The counts, one repetition after the other.
    std::vector<double> values;
};

/// How many repetitions had each count of triggers.
struct DistributionResult : Acquisition {
    /// Each count of triggers there was.
    std::vector<std::uint32_t> counts;
    /// How many repetitions had each of them.
    std::vector<std::uint32_t> occurrences;
};

/// Times of triggers, in nanoseconds.
struct TimesResult : Acquisition {
    /// The times, one repetition after the other.
    std::vector<double> values;
};

/// The times of the triggers of each window, in nanoseconds.
struct TimeTracesResult : Acquisition {
    /// The times of each window.
    std::vector<std::vector<double>> values;
};

/// What one acquisition measured. Which of the structs it is says what its values are. A value
/// nothing was acquired for is NaN.
using AcquisitionResult = std::
    variant<ThresholdedResult, IqResult, CountsResult, DistributionResult, TimesResult, TimeTracesResult>;

namespace detail {

inline std::vector<std::complex<double>> read_points(const generated::AcquisitionResult& result) {
    std::vector<std::complex<double>> points;
    points.reserve(result.values.size());
    for (std::size_t i = 0; i < result.values.size(); i++) {
        points.emplace_back(result.values[i], result.imaginary[i]);
    }
    return points;
}

/// Cuts the times of all windows, which are one after the other, where each window ends.
inline std::vector<std::vector<double>> read_traces(const generated::AcquisitionResult& result) {
    std::vector<std::vector<double>> traces;
    auto start = result.values.begin();
    for (const std::size_t trace_end : result.trace_ends) {
        const auto end = result.values.begin() + static_cast<std::ptrdiff_t>(trace_end);
        traces.emplace_back(start, end);
        start = end;
    }
    return traces;
}

inline AcquisitionResult read_result(const generated::AcquisitionResult& result) {
    const Acquisition acquisition{result.protocol, result.bin_mode, result.repetitions};
    switch (result.kind) {
    case generated::ValuesKind::iq: return IqResult{acquisition, read_points(result)};
    case generated::ValuesKind::thresholded: return ThresholdedResult{acquisition, result.values};
    case generated::ValuesKind::counts: return CountsResult{acquisition, result.values};
    case generated::ValuesKind::distribution: return DistributionResult{acquisition, result.counts, result.occurrences};
    case generated::ValuesKind::times: return TimesResult{acquisition, result.values};
    case generated::ValuesKind::time_traces: return TimeTracesResult{acquisition, read_traces(result)};
    }
    throw std::logic_error("the library gave values of no known kind");
}

/// Copies the results of a run out of the library, by label.
inline std::map<std::string, AcquisitionResult> read_results(const generated::Results& handle) {
    std::map<std::string, AcquisitionResult> results;
    const std::size_t count = generated::results_get_count(handle);
    for (std::size_t i = 0; i < count; i++) {
        const generated::AcquisitionResult result = generated::results_get(handle, i);
        results.emplace(result.label.value(), read_result(result));
    }
    return results;
}

}  // namespace detail

}  // namespace qrace::control
