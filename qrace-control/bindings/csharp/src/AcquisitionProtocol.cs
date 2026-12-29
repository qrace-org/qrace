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

namespace Qrace.Control;

/// <summary>How an acquisition was made, by qblox-scheduler's names.</summary>
public enum AcquisitionProtocol
{
    /// <summary>Points of the IQ plane, demodulated and integrated with a square weight.</summary>
    SsbIntegrationComplex = 0,

    /// <summary>Points of the IQ plane, integrated with weights of their own.</summary>
    NumericalSeparatedWeightedIntegration = 1,

    /// <summary>A 0 or a 1, by the side of a threshold the point is on.</summary>
    ThresholdedIqIntegration = 2,

    /// <summary>The signal itself, sample by sample.</summary>
    Trace = 3,

    /// <summary>How many triggers there were.</summary>
    TriggerCount = 4,

    /// <summary>A 0 or a 1, by whether there were as many triggers as a threshold.</summary>
    ThresholdedTriggerCount = 5,

    /// <summary>When a trigger came.</summary>
    Timetag = 6,

    /// <summary>When each trigger of a window came.</summary>
    TimetagTrace = 7,
}
