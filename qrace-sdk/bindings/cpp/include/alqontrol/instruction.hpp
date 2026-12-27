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
#include <vector>

#include <alqontrol/generated/alqontrol/api.hpp>

namespace alqontrol {

/// What an `if_else` asks of bits: whether the number they make is one of some.
struct Condition {
    /// The bits, the first of them the lowest bit of the number.
    std::vector<int> clbits;
    /// The numbers it holds for.
    std::vector<int> values;

    friend bool operator==(const Condition& left, const Condition& right) {
        return left.clbits == right.clbits && left.values == right.values;
    }

    friend bool operator!=(const Condition& left, const Condition& right) { return !(left == right); }
};

/// One thing a circuit does.
struct Instruction {
    /// The name of a gate, or `gphase`, `measure`, `reset`, `barrier`, `delay`, `set_bit` or `if_else`.
    std::string name;
    /// The angles in radians, the seconds of a delay, or the 0 or 1 that a bit is set to.
    std::vector<double> params;
    /// The qubits it is on: the controls of a gate and then its targets.
    std::vector<int> qubits;
    /// The bits it writes, after those that an `if_else` reads.
    std::vector<int> clbits;
    /// What an `if_else` is decided by, and nothing for any other instruction.
    std::optional<Condition> condition;
    /// What an `if_else` does if its condition holds.
    std::vector<Instruction> if_block;
    /// What it does if not.
    std::vector<Instruction> else_block;

    friend bool operator==(const Instruction& left, const Instruction& right) {
        return left.name == right.name && left.params == right.params && left.qubits == right.qubits &&
               left.clbits == right.clbits && left.condition == right.condition && left.if_block == right.if_block &&
               left.else_block == right.else_block;
    }

    friend bool operator!=(const Instruction& left, const Instruction& right) { return !(left == right); }
};

namespace detail {

inline std::optional<Condition> read_condition(const generated::Instructions& handle, std::size_t index) {
    const auto clbits = generated::instructions_get_condition_clbits(handle, index);
    if (clbits.empty()) {
        return std::nullopt;
    }
    const auto values = generated::instructions_get_condition_values(handle, index);
    return Condition{{clbits.begin(), clbits.end()}, {values.begin(), values.end()}};
}

/// Copies instructions out of the library.
inline std::vector<Instruction> read_instructions(const generated::Instructions& handle) {
    std::vector<Instruction> instructions;
    const std::size_t count = generated::instructions_get_count(handle);
    for (std::size_t index = 0; index < count; index++) {
        const auto qubits = generated::instructions_get_qubits(handle, index);
        const auto clbits = generated::instructions_get_clbits(handle, index);
        instructions.push_back({
            generated::instructions_get_name(handle, index).value(),
            generated::instructions_get_params(handle, index),
            {qubits.begin(), qubits.end()},
            {clbits.begin(), clbits.end()},
            read_condition(handle, index),
            read_instructions(generated::instructions_get_if_block(handle, index)),
            read_instructions(generated::instructions_get_else_block(handle, index)),
        });
    }
    return instructions;
}

}  // namespace detail

}  // namespace alqontrol
