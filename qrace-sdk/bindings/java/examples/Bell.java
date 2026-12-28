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

import alqontrol.QuantumCircuit;
import alqontrol.SimulationOptions;
import alqontrol.SimulationResult;
import alqontrol.Simulator;
import java.util.List;

/** Builds a Bell pair, draws it, runs it and writes it as OpenQASM 3. */
public class Bell {
    public static void main(String[] args) {
        try (QuantumCircuit circuit = new QuantumCircuit(2, 2)) {
            circuit.h(0);
            circuit.cx(0, 1);
            circuit.measure(List.of(0, 1), List.of(0, 1));

            System.out.println(circuit.draw());

            SimulationOptions options = new SimulationOptions().withShots(1000).withSeed(7);
            SimulationResult result = Simulator.simulate(circuit, options);
            result.getCounts().forEach((bits, count) -> System.out.println(bits + ": " + count));

            System.out.println(circuit.toQasm());
        }
    }
}
