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

namespace RfqontrolTuner.Tests.Utils;

/// <summary>A folder for what a session records, which is deleted when this is disposed of.</summary>
internal sealed class OutputFolder : IDisposable
{
    internal string Path { get; } = Directory.CreateTempSubdirectory("rfqontrol-tuner-").FullName;

    /// <summary>The folder of each dataset recorded.</summary>
    internal IEnumerable<string> FindDatasets()
    {
        var files = Directory.GetFiles(Path, "dataset.json", SearchOption.AllDirectories);
        return files.Select(file => System.IO.Path.GetDirectoryName(file)!);
    }

    public void Dispose()
    {
        Directory.Delete(Path, recursive: true);
    }
}
