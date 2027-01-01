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
#include <vector>

#include <qrace/circuit.hpp>
#include <qrace/drawing.hpp>
#include <qrace/generated/qrace/api.hpp>
#include <qrace/observable.hpp>
#include <qrace/whole_number.hpp>

namespace qrace {

/// How many shots measured each value of the bits. A key has a character a bit, the first bit last: a
/// circuit that flips qubit 0 of two and measures both counts `01`.
using Counts = std::map<std::string, std::int64_t>;

/// What a run counted, and the name the run has in a chart.
struct NamedCounts {
    std::string name;
    Counts counts;
};

namespace detail {

/// Copies counts out of the library.
inline Counts read_counts(const generated::Counts& handle) {
    Counts counts;
    const std::size_t key_count = generated::counts_get_count(handle);
    for (std::size_t index = 0; index < key_count; index++) {
        const generated::Count entry = generated::counts_get(handle, index);
        counts.emplace(entry.key.value(), static_cast<std::int64_t>(entry.count));
    }
    return counts;
}

/// Copies counts into the library.
inline generated::Counts write_counts(const Counts& counts) {
    std::vector<std::optional<std::string>> keys;
    std::vector<std::uint64_t> values;
    for (const auto& [key, count] : counts) {
        keys.push_back(key);
        values.push_back(WholeNumber(count).get_unsigned("the count of '" + key + "'"));
    }
    return generated::counts_from_list(keys, values);
}

}  // namespace detail

/// Counts what the bits of a circuit were at the end of each shot, where a device ran it. The circuit is the
/// one that ran, as `transpile` gave it. `measured` has what each bit was measured as, by its name, `c[0]`: a 0
/// or a 1 for every measurement into it, shot by shot, as qrace-control gives it.
inline Counts get_counts_of_shots(
    const QuantumCircuit& circuit,
    const std::map<std::string, std::vector<double>>& measured
) {
    const generated::MeasuredBits bits = generated::measured_bits_new();
    for (const auto& [name, values] : measured) {
        generated::measured_bits_set(bits, name, values);
    }
    return detail::read_counts(generated::get_counts_of_shots(circuit.handle(), bits));
}

/// Gives the mean of an observable over the shots that were counted. The observable is of `I` and `Z` only: a
/// count says nothing of an `X` or a `Y`.
inline double get_expectation_value_of_counts(const Counts& counts, const SparsePauliOp& observable) {
    return generated::get_expectation_value_of_counts(detail::write_counts(counts), observable.handle());
}

/// Draws counts as the text of an SVG chart: a bar for each key, as high as its count.
inline std::string draw_histogram_svg(const Counts& counts, const HistogramOptions& options = {}) {
    return generated::draw_histogram_svg(detail::write_counts(counts), detail::write_options(options)).value();
}

/// Draws the counts of 1 to 4 runs as one such chart, to compare them: each key has a bar of each run.
inline std::string draw_histogram_of_runs_svg(
    const std::vector<NamedCounts>& runs,
    const HistogramOptions& options = {}
) {
    const generated::HistogramRuns handle = generated::histogram_runs_new();
    for (const NamedCounts& run : runs) {
        generated::histogram_runs_add(handle, run.name, detail::write_counts(run.counts));
    }
    return generated::draw_histogram_of_runs_svg(handle, detail::write_options(options)).value();
}

}  // namespace qrace
