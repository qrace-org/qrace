// This code is part of rfqontrol.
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

using RfqontrolTwin.Generated;

namespace Rfqontrol;

/// <summary>The transmons, resonators and couplers of a chip, for a <see cref="Twin"/>.</summary>
public sealed class Chip : IDisposable
{
    private Chip(RfqTwinChip handle)
    {
        Handle = handle;
    }

    internal RfqTwinChip Handle { get; }

    /// <summary>
    /// Reads a file by the end of its name: <c>.toml</c>, <c>.json</c>, <c>.yaml</c> or <c>.yml</c>.
    /// </summary>
    public static Chip FromFile(string path)
    {
        var (text, format) = Document.ReadFile(path);
        // The two C ABIs number the formats alike.
        return new Chip(RfqTwinApi.ChipRead(text, (RfqFormat)format));
    }

    /// <summary>Reads the text of a TOML file.</summary>
    public static Chip FromToml(string text)
    {
        return new Chip(RfqTwinApi.ChipRead(Arguments.CheckText(text, nameof(text)), RfqFormat.Toml));
    }

    /// <summary>Gives what was read as the text of JSON.</summary>
    public string ToJson()
    {
        return RfqTwinApi.ChipToJson(Handle)!;
    }

    /// <summary>Gives the memory of the chip back now.</summary>
    public void Dispose()
    {
        Handle.Dispose();
    }
}
