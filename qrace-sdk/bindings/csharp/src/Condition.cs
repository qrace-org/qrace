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

/// <summary>What an <c>if_else</c> asks of bits: whether the number they make is one of some.</summary>
/// <param name="Clbits">The bits, the first of them the lowest bit of the number.</param>
/// <param name="Values">The numbers it holds for.</param>
public sealed record Condition(IReadOnlyList<int> Clbits, IReadOnlyList<int> Values)
{
    /// <summary>Whether another has the same values: a record compares lists by which list they are.</summary>
    public bool Equals(Condition? other)
    {
        return other is not null && Clbits.SequenceEqual(other.Clbits) && Values.SequenceEqual(other.Values);
    }

    /// <summary>A number that is the same for conditions that are equal.</summary>
    public override int GetHashCode()
    {
        return HashCode.Combine(Clbits.Count, Values.Count);
    }
}
