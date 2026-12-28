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

#include <cstddef>
#include <filesystem>
#include <map>
#include <optional>
#include <string>

#include <rfqontrol_tuner/dataset.hpp>
#include <rfqontrol_tuner/error.hpp>
#include <rfqontrol_tuner/generated/rfqontrol_tuner/api.hpp>

namespace rfqontrol_tuner {

/// A value that a node found.
struct Fit {
    double value;
    /// Its standard error, if the fit gives one.
    std::optional<double> error;
};

/// What a node found of one element, by name.
using Fits = std::map<std::string, Fit>;

/// What a node measured, and what it found in that.
struct NodeRun {
    std::string node;
    Dataset dataset;
    /// What it found of each qubit or coupler that it calibrated.
    std::map<std::string, Fits> fits;
    /// Why each other one is not calibrated.
    std::map<std::string, Error> failures;
};

namespace detail {

inline Fits read_fits(const generated::Fits& handle) {
    Fits fits;
    const std::size_t count = generated::fits_get_count(handle);
    for (std::size_t i = 0; i < count; i++) {
        const generated::Fit fit = generated::fits_get(handle, i);
        const std::optional<double> error = fit.has_error ? std::optional(fit.error) : std::nullopt;
        fits.emplace(fit.name.value(), Fit{fit.value, error});
    }
    return fits;
}

/// Copies a run out of the library.
inline NodeRun read_run(const generated::Run& handle) {
    NodeRun run;
    run.node = generated::run_get_node(handle).value();
    run.dataset = read_dataset(generated::run_get_dataset(handle));
    const std::size_t count = generated::run_get_count(handle);
    for (std::size_t i = 0; i < count; i++) {
        const generated::Outcome outcome = generated::run_get(handle, i);
        const std::string element = outcome.element.value();
        if (outcome.status == generated::Status::ok) {
            run.fits.emplace(element, read_fits(generated::run_get_fits(handle, i)));
        } else {
            const ErrorKind kind = get_error_kind(static_cast<std::int32_t>(outcome.status));
            run.failures.emplace(element, Error(outcome.message.value(), kind));
        }
    }
    return run;
}

}  // namespace detail

/// Analyses a recorded dataset, in a folder, for one qubit or coupler, as `node` does. It needs no instrument.
inline Fits analyse(const std::string& node, const std::filesystem::path& folder, const std::string& element) {
    const generated::Dataset dataset = generated::dataset_read(folder.string());
    return detail::read_fits(generated::analyse(node, dataset, element));
}

}  // namespace rfqontrol_tuner
