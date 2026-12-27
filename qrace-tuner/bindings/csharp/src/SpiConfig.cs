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

/// <summary>
/// The DAC that biases each coupler, its ramp and its limit: tergite-tuner's <c>spi_config.toml</c>.
/// </summary>
public sealed class SpiConfig : IDisposable
{
    private SpiConfig(RfqTunerSpiConfig handle)
    {
        Handle = handle;
    }

    internal RfqTunerSpiConfig Handle { get; }

    /// <summary>Reads a file by the end of its name: <c>.toml</c> or <c>.json</c>.</summary>
    public static SpiConfig FromFile(string path)
    {
        var (text, format) = Document.ReadFile(path);
        return new SpiConfig(RfqTunerApi.SpiConfigRead(text, format));
    }

    /// <summary>Reads the text of a JSON file.</summary>
    public static SpiConfig FromJson(string text)
    {
        return Read(text, RfqFormat.Json);
    }

    /// <summary>Reads the text of a TOML file.</summary>
    public static SpiConfig FromToml(string text)
    {
        return Read(text, RfqFormat.Toml);
    }

    /// <summary>Gives what was read as the text of JSON.</summary>
    public string ToJson()
    {
        return RfqTunerApi.SpiConfigToJson(Handle)!;
    }

    /// <summary>Gives the memory of the configuration back now.</summary>
    public void Dispose()
    {
        Handle.Dispose();
    }

    private static SpiConfig Read(string text, RfqFormat format)
    {
        return new SpiConfig(RfqTunerApi.SpiConfigRead(Arguments.CheckText(text, nameof(text)), format));
    }
}
