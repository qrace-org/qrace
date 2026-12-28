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

namespace Alqontrol;

/// <summary>A circuit fitted to a target, and where its qubits are.</summary>
/// <param name="Circuit">
/// The circuit on the qubits of the target, which it names as hardware qubits: <c>$3</c>.
/// </param>
/// <param name="InitialLayout">The qubit of the target that each qubit of the circuit starts on.</param>
/// <param name="FinalLayout">
/// The one it is on at the end, which differs where qubits were swapped to meet.
/// </param>
public sealed record FittedCircuit(
    QuantumCircuit Circuit,
    IReadOnlyList<int> InitialLayout,
    IReadOnlyList<int> FinalLayout);
