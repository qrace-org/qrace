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

/// Quantum circuits as OpenQASM 3 programs: built with Qiskit's names, drawn, simulated and fitted to a device.
#pragma once

#include <qrace/algorithms.hpp>
#include <qrace/circuit.hpp>
#include <qrace/counts.hpp>
#include <qrace/drawing.hpp>
#include <qrace/error.hpp>
#include <qrace/observable.hpp>
#include <qrace/provider.hpp>
#include <qrace/qasm.hpp>
#include <qrace/simulation.hpp>
#include <qrace/statevector.hpp>
#include <qrace/transpiler.hpp>
#include <qrace/whole_number.hpp>

// The interpreters of Jupyter's notebooks, which bring the JSON library that this needs.
#if defined(__CLING__) || defined(__CLANG_REPL__)
#if __has_include(<nlohmann/json.hpp>)
#include <qrace/notebook.hpp>
#endif
#endif
