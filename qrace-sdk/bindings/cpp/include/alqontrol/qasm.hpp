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

#include <string>

#include <alqontrol/generated/alqontrol/api.hpp>

namespace alqontrol {

/// Writes a program the one way the library writes OpenQASM 3: a statement a line, blocks indented by four
/// spaces. Comments are not kept.
inline std::string format_qasm(const std::string& qasm) {
    return generated::format_qasm(qasm).value();
}

/// Writes an OpenQASM 2 program as OpenQASM 3, each statement on the line it was on.
inline std::string convert_qasm2(const std::string& qasm) {
    return generated::convert_qasm2(qasm).value();
}

}  // namespace alqontrol
