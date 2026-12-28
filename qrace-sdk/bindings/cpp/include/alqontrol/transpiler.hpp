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
#include <cstdint>
#include <optional>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

#include <alqontrol/circuit.hpp>
#include <alqontrol/generated/alqontrol/api.hpp>
#include <alqontrol/whole_number.hpp>

namespace alqontrol {

class Backend;

/// A device, as a circuit is fitted to it: its qubits, its gates and which qubits are coupled.
class Target {
public:
    /// Makes a device of qubits counted from 0: `Target(3, {{0, 1}, {1, 2}}, {"rx", "ry", "rz", "cz"})`. The
    /// coupling map is the pairs of qubits a gate can be on, either way round, and the gates have the names
    /// `stdgates.inc` has for them.
    Target(
        WholeNumber num_qubits,
        const std::vector<std::pair<int, int>>& coupling_map,
        const std::vector<std::string>& basis_gates
    )
        : handle_(generated::target_new(
              num_qubits.get_unsigned("num_qubits"),
              write_coupling_map(coupling_map),
              {basis_gates.begin(), basis_gates.end()})) {}

    /// Makes the device a device configuration of rfqontrol describes, from the text of its JSON or YAML
    /// file. Qubits and couplings that are not calibrated are left out.
    static Target from_device_config(const std::string& text) {
        return Target(generated::target_from_device_config(text));
    }

    Target(const Target& other) : handle_(other.handle_ ? generated::target_copy(other.handle_) : nullptr) {}

    Target(Target&& other) noexcept = default;

    Target& operator=(Target other) noexcept {
        handle_.swap(other.handle_);
        return *this;
    }

    ~Target() = default;

    /// Gives the numbers of its qubits. One may be missing, as that of a qubit out of use.
    std::vector<int> qubits() const {
        return detail::to_ints(generated::target_get_qubits(handle_));
    }

    /// Gives the pairs of qubits a gate can be on, either way round.
    std::vector<std::pair<int, int>> coupling_map() const {
        std::vector<std::pair<int, int>> coupling_map;
        const std::size_t count = generated::target_get_coupling_count(handle_);
        for (std::size_t index = 0; index < count; index++) {
            const auto [qubit1, qubit2] = generated::target_get_coupling(handle_, index);
            coupling_map.emplace_back(static_cast<int>(qubit1), static_cast<int>(qubit2));
        }
        return coupling_map;
    }

    /// What the generated layer takes. A program has no use for it.
    const generated::Target& handle() const {
        return handle_;
    }

private:
    friend class Backend;

    /// Takes a target of the generated layer.
    explicit Target(generated::Target handle) : handle_(std::move(handle)) {}

    /// Copies pairs of qubits for the library, and refuses a qubit below 0.
    static std::vector<generated::Coupling> write_coupling_map(const std::vector<std::pair<int, int>>& pairs) {
        const std::string name = "a qubit of coupling_map";
        std::vector<generated::Coupling> couplings;
        for (const auto& [qubit1, qubit2] : pairs) {
            couplings.push_back({WholeNumber(qubit1).get_unsigned(name), WholeNumber(qubit2).get_unsigned(name)});
        }
        return couplings;
    }

    generated::Target handle_;
};

/// How a circuit is fitted to a target.
struct TranspileOptions {
    /// How much is done to make the circuit short, from 0 to 3: 2 if left out.
    std::optional<WholeNumber> optimization_level{};
    /// The qubit of the target each qubit of the circuit starts on: chosen if left out.
    std::optional<WholeNumbers> initial_layout{};
    /// Whether the circuit starts by resetting the qubits it uses, which a device starts a shot with as the
    /// last one left them.
    bool should_reset_qubits = true;
};

/// A circuit fitted to a target, and where its qubits are.
struct FittedCircuit {
    /// The circuit on the qubits of the target, which it names as hardware qubits: `$3`.
    QuantumCircuit circuit;
    /// The qubit of the target that each qubit of the circuit starts on.
    std::vector<int> initial_layout;
    /// The one it is on at the end, which differs where qubits were swapped to meet.
    std::vector<int> final_layout;
};

namespace detail {

/// The most that can be done to make a circuit short.
inline constexpr std::uint64_t max_optimization_level = 3;

/// Copies options into the library.
inline generated::TranspileOptions write_options(const TranspileOptions& options) {
    generated::TranspileOptions handle = generated::transpile_options_new();
    if (options.optimization_level) {
        const std::uint64_t level = options.optimization_level->get_unsigned("optimization_level");
        if (level > max_optimization_level) {
            throw std::invalid_argument("optimization_level is " + std::to_string(level) + ", and is to be 0 to 3");
        }
        generated::transpile_options_set_optimization_level(handle, static_cast<std::uint8_t>(level));
    }
    if (options.initial_layout) {
        generated::transpile_options_set_initial_layout(
            handle, options.initial_layout->get_unsigned("a qubit of initial_layout"));
    }
    generated::transpile_options_set_should_reset_qubits(handle, options.should_reset_qubits);
    return handle;
}

}  // namespace detail

/// Fits a circuit to a device: gives one that does the same with the gates of the target only, on qubits it
/// couples. It may take long, and cannot be stopped.
inline FittedCircuit transpile(
    const QuantumCircuit& circuit,
    const Target& target,
    const TranspileOptions& options = {}
) {
    const generated::FittedCircuit fitted =
        generated::transpile(circuit.handle(), target.handle(), detail::write_options(options));
    return {
        QuantumCircuit(generated::fitted_circuit_get_circuit(fitted)),
        detail::to_ints(generated::fitted_circuit_get_initial_layout(fitted)),
        detail::to_ints(generated::fitted_circuit_get_final_layout(fitted)),
    };
}

}  // namespace alqontrol
