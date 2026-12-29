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

#include <variant>
#include <vector>

#include <qrace_control.hpp>

#include "utils/testing.hpp"

/// What the package makes of the values of the library, for those that no program here measures.
inline std::vector<Test> result_tests() {
    using namespace qrace::control;
    return {
        {"times of all windows are cut where each window ends", [] {
            generated::AcquisitionResult result;
            result.kind = generated::ValuesKind::time_traces;
            result.values = {1, 2, 3};
            result.trace_ends = {2, 2, 3};

            const auto traces = std::get<TimeTracesResult>(detail::read_result(result));

            require(traces.values == std::vector<std::vector<double>>{{1, 2}, {}, {3}}, "the windows differ");
        }},
        {"a distribution has its counts and how often each was", [] {
            generated::AcquisitionResult result;
            result.kind = generated::ValuesKind::distribution;
            result.counts = {0, 2};
            result.occurrences = {7, 1};

            const auto distribution = std::get<DistributionResult>(detail::read_result(result));

            require(distribution.counts == std::vector<std::uint32_t>{0, 2}, "the counts differ");
            require(distribution.occurrences == std::vector<std::uint32_t>{7, 1}, "the occurrences differ");
        }},
        {"counts and times are as the library gives them", [] {
            generated::AcquisitionResult result;
            result.values = {1.5, 4};
            result.kind = generated::ValuesKind::counts;
            const auto counts = std::get<CountsResult>(detail::read_result(result));
            result.kind = generated::ValuesKind::times;
            const auto times = std::get<TimesResult>(detail::read_result(result));

            require(counts.values == result.values, "the counts differ");
            require(times.values == result.values, "the times differ");
        }},
    };
}
