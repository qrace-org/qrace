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

/// <summary>What a session with an output recorded, read and analysed again. It needs no instrument.</summary>
public static class Recordings
{
    /// <summary>Reads the dataset recorded in a folder.</summary>
    public static Dataset ReadDataset(string folder)
    {
        using var dataset = RfqTunerApi.DatasetRead(Arguments.CheckText(folder, nameof(folder)));
        return Dataset.Copy(dataset);
    }

    /// <summary>
    /// Finds in the dataset recorded in a folder what a node would, for one qubit or coupler, by name.
    /// </summary>
    public static IReadOnlyDictionary<string, Fit> Analyse(string node, string folder, string element)
    {
        Arguments.CheckText(node, nameof(node));
        Arguments.CheckText(element, nameof(element));
        using var dataset = RfqTunerApi.DatasetRead(Arguments.CheckText(folder, nameof(folder)));
        using var fits = RfqTunerApi.Analyse(node, dataset, element);
        return Fit.CopyAll(fits);
    }
}
