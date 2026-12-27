// This code is part of alqontrol.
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
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include <alqontrol/generated/alqontrol/api.hpp>

namespace alqontrol {

/// A sum of Pauli strings, each times a number: what is asked of a state or of counts.
class SparsePauliOp {
public:
    /// Makes the sum of Pauli strings, each with the number it is multiplied by:
    /// `SparsePauliOp::from_list({{"ZZ", 1}, {"XX", 0.5}})`. A string has a letter a qubit, `I`, `X`, `Y` or
    /// `Z`, and qubit 0 is the last.
    static SparsePauliOp from_list(const std::vector<std::pair<std::string, double>>& list) {
        std::vector<std::optional<std::string>> labels;
        std::vector<double> coefficients;
        for (const auto& [label, coefficient] : list) {
            labels.push_back(label);
            coefficients.push_back(coefficient);
        }
        return SparsePauliOp(generated::sparse_pauli_op_from_list(labels, coefficients));
    }

    SparsePauliOp(const SparsePauliOp& other)
        : handle_(other.handle_ ? generated::sparse_pauli_op_copy(other.handle_) : nullptr) {}

    SparsePauliOp(SparsePauliOp&& other) noexcept = default;

    SparsePauliOp& operator=(SparsePauliOp other) noexcept {
        handle_.swap(other.handle_);
        return *this;
    }

    ~SparsePauliOp() = default;

    /// Gives how many qubits the observable is on.
    int num_qubits() const {
        return static_cast<int>(generated::sparse_pauli_op_num_qubits(handle_));
    }

    /// Lists the Pauli strings with their numbers, as `from_list` takes them.
    std::vector<std::pair<std::string, double>> to_list() const {
        std::vector<std::pair<std::string, double>> list;
        const std::size_t term_count = generated::sparse_pauli_op_get_term_count(handle_);
        for (std::size_t index = 0; index < term_count; index++) {
            const generated::PauliTerm term = generated::sparse_pauli_op_get_term(handle_, index);
            list.emplace_back(term.label.value(), term.coefficient);
        }
        return list;
    }

    /// What the generated layer takes. A program has no use for it.
    const generated::SparsePauliOp& handle() const {
        return handle_;
    }

private:
    /// Takes an observable of the generated layer.
    explicit SparsePauliOp(generated::SparsePauliOp handle) : handle_(std::move(handle)) {}

    generated::SparsePauliOp handle_;
};

}  // namespace alqontrol
