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

using System.Diagnostics.CodeAnalysis;
using Qrace.Generated;

namespace Qrace;

/// <summary>Whether a backend sends each shot or the mean of the shots.</summary>
public enum MeasReturnType
{
    /// <summary>Each shot.</summary>
    [SuppressMessage("Naming", "CA1720", Justification = "It is Qiskit's name, and no System.Single.")]
    Single,

    /// <summary>The mean of the shots.</summary>
    Average,
}

/// <summary>What a backend sends, as the library has it.</summary>
internal static class MeasReturnTypes
{
    internal static QraceMeasReturnType ToNative(this MeasReturnType measReturn)
    {
        return measReturn switch
        {
            MeasReturnType.Single => QraceMeasReturnType.Single,
            MeasReturnType.Average => QraceMeasReturnType.Average,
            _ => throw new ArgumentOutOfRangeException(
                nameof(measReturn),
                measReturn,
                "What a backend sends is Single or Average."),
        };
    }

    internal static MeasReturnType ToMeasReturnType(this QraceMeasReturnType measReturn)
    {
        return measReturn == QraceMeasReturnType.Average ? MeasReturnType.Average : MeasReturnType.Single;
    }
}
