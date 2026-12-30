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

/// <summary>What one measurement of a circuit gave, from <see cref="JobData.Measurements"/>.</summary>
public sealed class Measurement
{
    private readonly JobData data;
    private readonly int index;

    internal Measurement(JobData data, int index, QraceMeasurement info)
    {
        this.data = data;
        this.index = index;
        Circuit = (int)info.Circuit;
        Qubit = (int)info.Qubit;
        Clbit = (int)info.Clbit;
        if (data.MeasLevel == MeasLevel.Raw)
        {
            Frequency = info.Frequency;
            Start = info.Start;
        }
    }

    /// <summary>The place of the circuit in the job, from 0.</summary>
    public int Circuit { get; }

    /// <summary>The number that the backend's owners know the qubit by, as 12 of <c>q12</c>.</summary>
    public int Qubit { get; }

    /// <summary>The bit of the circuit that it was measured into.</summary>
    public int Clbit { get; }

    /// <summary>
    /// The frequency that the signal is still at, in Hz: at <see cref="MeasLevel.Raw"/>, and null at the others.
    /// </summary>
    public double? Frequency { get; }

    /// <summary>
    /// The seconds from where the phase of <see cref="Frequency"/> is zero to the first point: at
    /// <see cref="MeasLevel.Raw"/>, and null at the others.
    /// </summary>
    public double? Start { get; }

    /// <summary>
    /// Gives a point for each shot, or only their mean; at <see cref="MeasLevel.Raw"/>, the signal at each
    /// nanosecond. The data it is from must not be disposed of.
    /// </summary>
    public Complex[] Points()
    {
        return data.ReadPoints(index);
    }
}
