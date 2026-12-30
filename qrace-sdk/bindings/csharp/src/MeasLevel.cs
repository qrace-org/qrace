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

/// <summary>How far a backend works out what it measures, as Qiskit names and numbers it.</summary>
public enum MeasLevel
{
    /// <summary>The signal itself, a complex number for each nanosecond of the readout.</summary>
    Raw = 0,

    /// <summary>The signal of a readout as one point in the IQ plane.</summary>
    Kerneled = 1,

    /// <summary>Whether each point is a 0 or a 1.</summary>
    Classified = 2,
}

/// <summary>A measurement level as the library has it.</summary>
internal static class MeasLevels
{
    internal static QraceMeasLevel ToNative(this MeasLevel measLevel)
    {
        return measLevel switch
        {
            MeasLevel.Raw => QraceMeasLevel.Raw,
            MeasLevel.Kerneled => QraceMeasLevel.Kerneled,
            MeasLevel.Classified => QraceMeasLevel.Classified,
            _ => throw new ArgumentOutOfRangeException(
                nameof(measLevel),
                measLevel,
                "A measurement level is Raw, Kerneled or Classified."),
        };
    }

    internal static MeasLevel ToMeasLevel(this QraceMeasLevel measLevel)
    {
        return measLevel switch
        {
            QraceMeasLevel.Raw => MeasLevel.Raw,
            QraceMeasLevel.Kerneled => MeasLevel.Kerneled,
            _ => MeasLevel.Classified,
        };
    }
}
