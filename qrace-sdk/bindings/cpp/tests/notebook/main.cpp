// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2027
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

// A notebook shows a circuit as SVG. It is compiled as the kernel of one does: with its JSON library to be found.

#include <iostream>

#include <qrace.hpp>

int main() {
    qrace::QuantumCircuit circuit(2);
    circuit.h(0);
    circuit.cx(0, 1);

    const nlohmann::json shown = mime_bundle_repr(circuit);

    const nlohmann::json expected = {{"image/svg+xml", circuit.draw_svg()}, {"text/plain", circuit.draw()}};
    if (shown != expected) {
        std::cerr << "a notebook shows another drawing than that of the circuit\n";
        return 1;
    }
}
