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

/// <summary>A value that a node found.</summary>
/// <param name="Value">The value.</param>
/// <param name="Error">Its standard error, or null if the fit gives none.</param>
public sealed record Fit(double Value, double? Error)
{
    /// <summary>Copies fits out of the library, by name.</summary>
    internal static Dictionary<string, Fit> CopyAll(QraceTunerFits handle)
    {
        var fits = new Dictionary<string, Fit>();
        var count = QraceTunerApi.FitsGetCount(handle);
        for (nuint index = 0; index < count; index++)
        {
            var fit = QraceTunerApi.FitsGet(handle, index);
            fits.Add(fit.Name!, new Fit(fit.Value, fit.HasError ? fit.Error : null));
        }
        return fits;
    }
}
