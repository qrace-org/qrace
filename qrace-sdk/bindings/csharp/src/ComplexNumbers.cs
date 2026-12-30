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

using System.Numerics;
using Qrace.Generated;

namespace Qrace;

/// <summary>Complex numbers of the library, as .NET has them.</summary>
internal static class ComplexNumbers
{
    /// <summary>Gives a number of the library as one of .NET.</summary>
    internal static Complex ToComplex(this QraceComplex number)
    {
        return new Complex(number.Re, number.Im);
    }

    /// <summary>Gives numbers of the library as those of .NET.</summary>
    internal static Complex[] ToComplex(this QraceComplex[] numbers)
    {
        return Array.ConvertAll(numbers, ToComplex);
    }
}
