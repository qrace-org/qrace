// This code is part of rfqontrol-tuner.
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

using RfqontrolTuner.Generated;

namespace RfqontrolTuner;

/// <summary>A node of a tune that starts, or that has run.</summary>
/// <param name="Node">The name of the node.</param>
/// <param name="Elements">The qubits or couplers it runs for.</param>
/// <param name="Run">What it measured and found once it has run, or null as it starts.</param>
public sealed record Progress(string Node, IReadOnlyList<string> Elements, NodeRun? Run)
{
    /// <summary>Copies the event a tune is at out of the library.</summary>
    internal static Progress Copy(RfqTunerTune tune)
    {
        var progress = RfqTunerApi.TuneGetEvent(tune);
        string[] elements = [.. progress.Elements.Select(element => element!)];
        if (progress.Kind == RfqTunerEventKind.Started)
        {
            return new Progress(progress.Node!, elements, null);
        }
        using var run = RfqTunerApi.TuneGetRun(tune);
        return new Progress(progress.Node!, elements, NodeRun.Copy(run));
    }
}
