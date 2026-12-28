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

/// <summary>The text of a file, and the format that the end of its name says it is in.</summary>
internal sealed record Document(string Text, RfqFormat Format)
{
    /// <summary>Reads a file whose name ends in <c>.json</c>, <c>.toml</c>, <c>.yaml</c> or <c>.yml</c>.</summary>
    internal static Document ReadFile(string path)
    {
        ArgumentNullException.ThrowIfNull(path);
        var format = Path.GetExtension(path).ToUpperInvariant() switch
        {
            ".JSON" => RfqFormat.Json,
            ".TOML" => RfqFormat.Toml,
            ".YAML" or ".YML" => RfqFormat.Yaml,
            _ => throw new ArgumentException("A file ends in .json, .toml, .yaml or .yml.", nameof(path)),
        };
        return new Document(Arguments.CheckText(File.ReadAllText(path), nameof(path)), format);
    }
}
