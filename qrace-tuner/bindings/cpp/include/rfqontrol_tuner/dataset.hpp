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

#include <complex>
#include <cstddef>
#include <filesystem>
#include <map>
#include <string>
#include <utility>
#include <variant>
#include <vector>

#include <rfqontrol_tuner/detail/texts.hpp>
#include <rfqontrol_tuner/generated/rfqontrol_tuner/api.hpp>

namespace rfqontrol_tuner {

/// What a sweep steps through.
struct Axis {
    std::vector<double> values;
    /// What more is known of it, as the text of a JSON object.
    std::string attributes;
};

/// What was measured over the axes it names.
struct Variable {
    std::vector<std::string> axes;
    /// The length of each axis.
    std::vector<std::size_t> shape;
    /// The values, the last axis varying fastest: complex for I and Q.
    std::variant<std::vector<double>, std::vector<std::complex<double>>> values;
    /// What more is known of it, as the text of a JSON object.
    std::string attributes;
};

/// What a node measured, by name.
struct Dataset {
    std::map<std::string, Axis> axes;
    std::map<std::string, Variable> variables;
    /// What the node was run with, as the text of a JSON object.
    std::string attributes;
};

namespace detail {

inline std::vector<std::complex<double>> join_parts(
    const std::vector<double>& real,
    const std::vector<double>& imaginary
) {
    std::vector<std::complex<double>> values;
    values.reserve(real.size());
    for (std::size_t i = 0; i < real.size(); i++) {
        values.emplace_back(real[i], imaginary[i]);
    }
    return values;
}

inline Variable read_variable(const generated::Variable& given, const std::map<std::string, Axis>& axes) {
    Variable variable;
    variable.axes = read_texts(given.axes);
    for (const std::string& axis : variable.axes) {
        variable.shape.push_back(axes.at(axis).values.size());
    }
    if (given.imaginary.empty()) {
        variable.values = given.real;
    } else {
        variable.values = join_parts(given.real, given.imaginary);
    }
    variable.attributes = given.attributes.value();
    return variable;
}

/// Copies a dataset out of the library.
inline Dataset read_dataset(const generated::Dataset& handle) {
    Dataset dataset;
    dataset.attributes = generated::dataset_get_attributes(handle).value();
    const std::size_t axis_count = generated::dataset_get_axis_count(handle);
    for (std::size_t i = 0; i < axis_count; i++) {
        generated::Axis axis = generated::dataset_get_axis(handle, i);
        dataset.axes.emplace(axis.name.value(), Axis{std::move(axis.values), axis.attributes.value()});
    }
    const std::size_t variable_count = generated::dataset_get_variable_count(handle);
    for (std::size_t i = 0; i < variable_count; i++) {
        const generated::Variable variable = generated::dataset_get_variable(handle, i);
        dataset.variables.emplace(variable.name.value(), read_variable(variable, dataset.axes));
    }
    return dataset;
}

}  // namespace detail

/// Reads the dataset that a session with an output recorded in a folder.
inline Dataset read_dataset(const std::filesystem::path& folder) {
    return detail::read_dataset(generated::dataset_read(folder.string()));
}

}  // namespace rfqontrol_tuner
