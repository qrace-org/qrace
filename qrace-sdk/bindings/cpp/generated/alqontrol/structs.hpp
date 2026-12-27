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
//
// Generated from the abi.json of alqontrol by rfqontrol-bindgen. Do not edit.

#pragma once

#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>
#include <optional>
#include <string>
#include <vector>

#include <alqontrol.h>

#include "enums.hpp"
#include "runtime.hpp"

namespace alqontrol::generated {

/// A complex number: a real and an imaginary part.
struct Complex {
    double re{};
    double im{};
};

template <>
struct Convert<Complex> {
    using Native = ::AlqComplex;

    static Native to_native(const Complex& value, Arena& arena) {
        Native native{};
        native.re = generated::to_native(value.re, arena);
        native.im = generated::to_native(value.im, arena);
        return native;
    }

    static Complex from_native(const Native& native) {
        Complex value;
        value.re = generated::from_native<double>(native.re);
        value.im = generated::from_native<double>(native.im);
        return value;
    }
};

/// One key and its count: a value of the bits and how many shots measured it, or the name of
/// an operation and how many of it a circuit has.
struct Count {
    /// A value of the bits is written as Qiskit writes it: a character a bit, the first bit of
    /// a register last, and the registers apart by a space, the first register last.
    /// Zero-terminated text the counts own, valid until the counts are freed.
    std::optional<std::string> key{};
    std::uint64_t count{};
};

template <>
struct Convert<Count> {
    using Native = ::AlqCount;

    static Count from_native(const Native& native) {
        Count value;
        value.key = generated::from_native<std::optional<std::string>>(native.key);
        value.count = generated::from_native<std::uint64_t>(native.count);
        return value;
    }
};

/// Two qubits of a device that a gate can be on, whichever is the first.
struct Coupling {
    std::size_t qubit1{};
    std::size_t qubit2{};
};

template <>
struct Convert<Coupling> {
    using Native = ::AlqCoupling;

    static Native to_native(const Coupling& value, Arena& arena) {
        Native native{};
        native.qubit1 = generated::to_native(value.qubit1, arena);
        native.qubit2 = generated::to_native(value.qubit2, arena);
        return native;
    }

    static Coupling from_native(const Native& native) {
        Coupling value;
        value.qubit1 = generated::from_native<std::size_t>(native.qubit1);
        value.qubit2 = generated::from_native<std::size_t>(native.qubit2);
        return value;
    }
};

/// One Pauli string of an observable, and the number it is multiplied by.
struct PauliTerm {
    /// Zero-terminated text the observable owns, valid until the observable is freed.
    std::optional<std::string> label{};
    double coefficient{};
};

template <>
struct Convert<PauliTerm> {
    using Native = ::AlqPauliTerm;

    static PauliTerm from_native(const Native& native) {
        PauliTerm value;
        value.label = generated::from_native<std::optional<std::string>>(native.label);
        value.coefficient = generated::from_native<double>(native.coefficient);
        return value;
    }
};

/// Qubits or bits declared under one name.
struct Register {
    /// Zero-terminated text the circuit owns, valid until the circuit is freed.
    std::optional<std::string> name{};
    std::size_t size{};
    /// Whether it is declared with a size, as `qubit[2] q;`, so that its members are `q[0]` and
    /// `q[1]`. One declared without, as `qubit q;`, is `q`.
    bool is_indexed{};
};

template <>
struct Convert<Register> {
    using Native = ::AlqRegister;

    static Register from_native(const Native& native) {
        Register value;
        value.name = generated::from_native<std::optional<std::string>>(native.name);
        value.size = generated::from_native<std::size_t>(native.size);
        value.is_indexed = generated::from_native<bool>(native.is_indexed);
        return value;
    }
};

}  // namespace alqontrol::generated
