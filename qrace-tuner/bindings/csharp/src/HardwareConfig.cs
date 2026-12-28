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
/// The modules of each cluster, and what they are wired to: a hardware configuration of qblox-scheduler.
/// </summary>
public sealed class HardwareConfig : IDisposable
{
    private HardwareConfig(RfqTunerHardwareConfig handle)
    {
        Handle = handle;
    }

    internal RfqTunerHardwareConfig Handle { get; }

    /// <summary>Reads a file by the end of its name: <c>.json</c>, <c>.yaml</c> or <c>.yml</c>.</summary>
    public static HardwareConfig FromFile(string path)
    {
        var (text, format) = Document.ReadFile(path);
        return new HardwareConfig(RfqTunerApi.HardwareConfigRead(text, format));
    }

    /// <summary>Reads the text of a JSON file.</summary>
    public static HardwareConfig FromJson(string text)
    {
        return Read(text, RfqFormat.Json);
    }

    /// <summary>Reads the text of a YAML file.</summary>
    public static HardwareConfig FromYaml(string text)
    {
        return Read(text, RfqFormat.Yaml);
    }

    /// <summary>Gives what was read as the text of JSON.</summary>
    public string ToJson()
    {
        return RfqTunerApi.HardwareConfigToJson(Handle)!;
    }

    /// <summary>Gives the memory of the configuration back now.</summary>
    public void Dispose()
    {
        Handle.Dispose();
    }

    private static HardwareConfig Read(string text, RfqFormat format)
    {
        return new HardwareConfig(RfqTunerApi.HardwareConfigRead(Arguments.CheckText(text, nameof(text)), format));
    }
}
