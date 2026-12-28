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

#include <algorithm>
#include <complex>
#include <cstddef>
#include <cstdint>
#include <map>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include <alqontrol/circuit.hpp>
#include <alqontrol/counts.hpp>
#include <alqontrol/error.hpp>
#include <alqontrol/generated/alqontrol/api.hpp>
#include <alqontrol/observable.hpp>
#include <alqontrol/whole_number.hpp>

namespace alqontrol {

/// The state of some qubits, which `get_statevector` gives. It takes 16 bytes for each value they can have,
/// which are given back when it is destroyed. It can be moved, and not copied.
class Statevector {
public:
    /// Takes a state of the generated layer. A program has no use for it.
    explicit Statevector(generated::Statevector handle) : handle_(std::move(handle)) {}

    /// Makes a state with a letter a qubit, qubit 0 last: `0`, `1`, `+` for `h` of a 0, `-` for `h` of a 1, and `r`
    /// and `l` for those with an `s` after the `h`.
    static Statevector from_label(const std::string& label) {
        return Statevector(generated::statevector_from_label(label));
    }

    /// Gives how many qubits the state is of.
    int num_qubits() const {
        return static_cast<int>(generated::statevector_num_qubits(handle_));
    }

    /// Gives the amplitude of each value of the qubits, at the index the value is as a number: bit q of the
    /// index is qubit q.
    std::vector<std::complex<double>> amplitudes() const {
        // The generated layer would copy a state that may fill half the memory once more.
        const ::AlqComplex* values = nullptr;
        std::size_t count = 0;
        generated::check(::alq_statevector_get_amplitudes(handle_.get(), &values, &count));
        std::vector<std::complex<double>> amplitudes(count);
        std::transform(values, values + count, amplitudes.begin(), [](const ::AlqComplex& value) {
            return std::complex<double>(value.re, value.im);
        });
        return amplitudes;
    }

    /// Gives one amplitude: the one at `index` of `amplitudes()`.
    std::complex<double> amplitude(WholeNumber index) const {
        const generated::Complex value =
            generated::statevector_get_amplitude(handle_, index.get_unsigned("index"));
        return {value.re, value.im};
    }

    /// Gives how likely each value of the qubits is to be measured, at the index its amplitude has.
    std::vector<double> probabilities() const {
        return generated::statevector_get_probabilities(handle_);
    }

    /// Gives how likely each value of the qubits is to be measured, by the value as a key of counts writes it:
    /// qubit 0 last. A value that is never measured is left out. For a state of 20 qubits at most.
    std::map<std::string, double> probabilities_dict() const {
        const int qubit_count = num_qubits();
        if (qubit_count > max_listed_qubits) {
            throw Error(
                "unsupported: probabilities_dict() is for " + std::to_string(max_listed_qubits)
                    + " qubits at most, and the state has " + std::to_string(qubit_count) + ": use probabilities()",
                ErrorKind::unsupported);
        }
        std::map<std::string, double> likely;
        const std::vector<double> values = probabilities();
        for (std::size_t index = 0; index < values.size(); index++) {
            if (values[index] > 0) {
                likely.emplace(get_key(index, qubit_count), values[index]);
            }
        }
        return likely;
    }

    /// Gives what the state is expected to measure of an observable: its mean over many shots.
    double expectation_value(const SparsePauliOp& observable) const {
        return generated::statevector_expectation_value(handle_, observable.handle());
    }

    /// Gives the state that a circuit leaves of this one, which stays as it is. The circuit is on as many qubits, and
    /// neither measures nor resets one.
    Statevector evolve(const QuantumCircuit& circuit) const {
        return Statevector(generated::statevector_evolve(handle_, circuit.handle()));
    }

    /// Measures every qubit of `shots` copies of the state, and counts what they were. The same `seed` gives the
    /// same counts.
    Counts sample_counts(WholeNumber shots, std::optional<WholeNumber> seed = std::nullopt) const {
        return detail::read_counts(
            generated::statevector_sample_counts(handle_, shots.get_unsigned("shots"), get_seed(seed)));
    }

    /// Measures some qubits, or every one if none is named. Gives what they were and the state after that, and leaves
    /// this one as it is. The value is written as a key of counts is: the first of `qubits` last.
    std::pair<std::string, Statevector> measure(
        const WholeNumbers& qubits = std::vector<int>{}, std::optional<WholeNumber> seed = std::nullopt) const {
        const generated::MeasuredState measured =
            generated::statevector_measure(handle_, qubits.get_unsigned("a qubit to measure"), get_seed(seed));
        return {
            generated::measured_state_get_value(measured).value(),
            Statevector(generated::measured_state_get_statevector(measured))};
    }

private:
    /// The most qubits a state may have to be given as a key for each value: about a million.
    static constexpr int max_listed_qubits = 20;

    static std::optional<std::uint64_t> get_seed(const std::optional<WholeNumber>& seed) {
        return seed ? std::optional(seed->get_unsigned("seed")) : std::nullopt;
    }

    /// Writes a value of the qubits as a key of counts, qubit 0 last. That of no qubits is `0`.
    static std::string get_key(std::size_t index, int qubit_count) {
        std::string key;
        for (int qubit = std::max(qubit_count, 1) - 1; qubit >= 0; qubit--) {
            key += (index >> qubit & 1) == 1 ? '1' : '0';
        }
        return key;
    }

    generated::Statevector handle_;
};

}  // namespace alqontrol
