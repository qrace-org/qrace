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

namespace Alqontrol.Tests.Utils;

/// <summary>Circuits that several tests use.</summary>
internal static class Circuits
{
    /// <summary>Two qubits that are always measured alike.</summary>
    internal static QuantumCircuit NewBellPair()
    {
        var circuit = new QuantumCircuit(2, 2);
        circuit.H(0);
        circuit.Cx(0, 1);
        circuit.Measure([0, 1], [0, 1]);
        return circuit;
    }
}
