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

// Builds a Bell pair, draws it, runs it and writes it as OpenQASM 3.

#include <iostream>

#include <alqontrol.hpp>

int main() {
    alqontrol::QuantumCircuit circuit(2, 2);
    circuit.h(0);
    circuit.cx(0, 1);
    circuit.measure({0, 1}, {0, 1});

    std::cout << circuit.draw() << "\n";

    alqontrol::SimulationOptions options;
    options.shots = 1000;
    options.seed = 7;
    for (const auto& [bits, count] : alqontrol::simulate(circuit, options).get_counts()) {
        std::cout << bits << ": " << count << "\n";
    }

    std::cout << circuit.to_qasm();
}
