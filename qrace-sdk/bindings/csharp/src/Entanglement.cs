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

using Qrace.Generated;

namespace Qrace;

/// <summary>Which qubits a layer of an ansatz ties together.</summary>
public enum Entanglement
{
    /// <summary>Each with the next, the last pair first: what <see cref="Full"/> does, with fewer gates.</summary>
    ReverseLinear,

    /// <summary>Each with the next, the first pair first.</summary>
    Linear,

    /// <summary>The last with the first, and then as <see cref="Linear"/>.</summary>
    Circular,

    /// <summary>Each with every one after it.</summary>
    Full,
}

/// <summary>An entanglement as the library has it.</summary>
internal static class Entanglements
{
    internal static QraceEntanglement ToNative(this Entanglement entanglement)
    {
        return entanglement switch
        {
            Entanglement.ReverseLinear => QraceEntanglement.ReverseLinear,
            Entanglement.Linear => QraceEntanglement.Linear,
            Entanglement.Circular => QraceEntanglement.Circular,
            Entanglement.Full => QraceEntanglement.Full,
            _ => throw new ArgumentOutOfRangeException(
                nameof(entanglement),
                entanglement,
                "An entanglement is ReverseLinear, Linear, Circular or Full."),
        };
    }
}
