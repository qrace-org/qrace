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

/// <summary>What is known of the chip before it is tuned: tergite-tuner's <c>device_config.toml</c>.</summary>
public sealed class DeviceConfig : IDisposable
{
    private DeviceConfig(RfqTunerDeviceConfig handle)
    {
        Handle = handle;
    }

    internal RfqTunerDeviceConfig Handle { get; }

    /// <summary>Reads a file by the end of its name: <c>.toml</c> or <c>.json</c>.</summary>
    public static DeviceConfig FromFile(string path)
    {
        var (text, format) = Document.ReadFile(path);
        return new DeviceConfig(RfqTunerApi.DeviceConfigRead(text, format));
    }

    /// <summary>Reads the text of a JSON file.</summary>
    public static DeviceConfig FromJson(string text)
    {
        return Read(text, RfqFormat.Json);
    }

    /// <summary>Reads the text of a TOML file.</summary>
    public static DeviceConfig FromToml(string text)
    {
        return Read(text, RfqFormat.Toml);
    }

    /// <summary>Gives what was read as the text of JSON.</summary>
    public string ToJson()
    {
        return RfqTunerApi.DeviceConfigToJson(Handle)!;
    }

    /// <summary>Gives the memory of the configuration back now.</summary>
    public void Dispose()
    {
        Handle.Dispose();
    }

    private static DeviceConfig Read(string text, RfqFormat format)
    {
        return new DeviceConfig(RfqTunerApi.DeviceConfigRead(Arguments.CheckText(text, nameof(text)), format));
    }
}
