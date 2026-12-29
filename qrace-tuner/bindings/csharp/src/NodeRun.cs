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

using QraceTuner.Generated;

namespace Qrace.Tuner;

/// <summary>What a node measured, and what it found in that.</summary>
/// <param name="Node">The name of the node.</param>
/// <param name="Dataset">What it measured.</param>
/// <param name="Fits">What it found of each qubit or coupler that it calibrated, by name.</param>
/// <param name="Failures">Why each other one is not calibrated.</param>
public sealed record NodeRun(
    string Node,
    Dataset Dataset,
    IReadOnlyDictionary<string, IReadOnlyDictionary<string, Fit>> Fits,
    IReadOnlyDictionary<string, TunerException> Failures)
{
    /// <summary>Copies a run out of the library.</summary>
    internal static NodeRun Copy(QraceTunerRun handle)
    {
        var fits = new Dictionary<string, IReadOnlyDictionary<string, Fit>>();
        var failures = new Dictionary<string, TunerException>();
        var count = QraceTunerApi.RunGetCount(handle);
        for (nuint index = 0; index < count; index++)
        {
            var outcome = QraceTunerApi.RunGet(handle, index);
            if (outcome.Status == QraceTunerStatus.Ok)
            {
                using var found = QraceTunerApi.RunGetFits(handle, index);
                fits.Add(outcome.Element!, Fit.CopyAll(found));
            }
            else
            {
                failures.Add(outcome.Element!, GetFailure(outcome));
            }
        }
        using var dataset = QraceTunerApi.RunGetDataset(handle);
        return new NodeRun(QraceTunerApi.RunGetNode(handle)!, Dataset.Copy(dataset), fits, failures);
    }

    private static TunerException GetFailure(QraceTunerOutcome outcome)
    {
        return new TunerException(outcome.Message!, TunerException.GetKind(outcome.Status));
    }
}
