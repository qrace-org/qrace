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

#include <stdexcept>

#include <alqontrol.h>

#include "runtime.hpp"

namespace alqontrol::generated {

/// Which qubits a layer of an ansatz ties together, each pair with a `cx`.
enum class Entanglement {
    /// Each qubit with the next, the last pair first. It gives the same as
    /// `ALQ_ENTANGLEMENT_FULL`, with fewer gates.
    reverse_linear = 0,
    /// Each qubit with the next, the first pair first.
    linear = 1,
    /// The last qubit with the first, and then as `ALQ_ENTANGLEMENT_LINEAR`.
    circular = 2,
    /// Each qubit with every one after it.
    full = 3,
};

template <>
struct Convert<Entanglement> {
    using Native = ::AlqEntanglement;

    static ::AlqEntanglement to_native(Entanglement value, Arena&) {
        switch (value) {
        case Entanglement::reverse_linear:
            return ::ALQ_ENTANGLEMENT_REVERSE_LINEAR;
        case Entanglement::linear:
            return ::ALQ_ENTANGLEMENT_LINEAR;
        case Entanglement::circular:
            return ::ALQ_ENTANGLEMENT_CIRCULAR;
        case Entanglement::full:
            return ::ALQ_ENTANGLEMENT_FULL;
        }
        throw std::invalid_argument("no value of Entanglement is " + std::to_string(static_cast<int>(value)));
    }

    static Entanglement from_native(::AlqEntanglement native) {
        return static_cast<Entanglement>(native);
    }
};

/// What a call came to. Anything but `ALQ_OK` is a failure.
///
/// The numbers are those of rfqontrol's `RfqStatus`, which has more of them: alqontrol has no
/// instrument to fail.
enum class Status {
    ok = 0,
    /// What is asked is not supported: a statement that is not simulated yet, or a circuit of
    /// more qubits than fit in memory.
    unsupported = 5,
    /// The caller passed a value that cannot be used.
    invalid_input = 6,
    /// A fault in alqontrol itself.
    internal_error = 7,
};

template <>
struct Convert<Status> {
    using Native = ::AlqStatus;

    static ::AlqStatus to_native(Status value, Arena&) {
        switch (value) {
        case Status::ok:
            return ::ALQ_OK;
        case Status::unsupported:
            return ::ALQ_UNSUPPORTED;
        case Status::invalid_input:
            return ::ALQ_INVALID_INPUT;
        case Status::internal_error:
            return ::ALQ_INTERNAL_ERROR;
        }
        throw std::invalid_argument("no value of Status is " + std::to_string(static_cast<int>(value)));
    }

    static Status from_native(::AlqStatus native) {
        return static_cast<Status>(native);
    }
};

/// The page a drawing is made for.
enum class Theme {
    /// Dark lines on white.
    light = 0,
    /// Light lines on near black.
    dark = 1,
};

template <>
struct Convert<Theme> {
    using Native = ::AlqTheme;

    static ::AlqTheme to_native(Theme value, Arena&) {
        switch (value) {
        case Theme::light:
            return ::ALQ_THEME_LIGHT;
        case Theme::dark:
            return ::ALQ_THEME_DARK;
        }
        throw std::invalid_argument("no value of Theme is " + std::to_string(static_cast<int>(value)));
    }

    static Theme from_native(::AlqTheme native) {
        return static_cast<Theme>(native);
    }
};

}  // namespace alqontrol::generated
