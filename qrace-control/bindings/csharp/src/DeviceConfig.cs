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

using QraceControl.Generated;

namespace Qrace.Control;

/// <summary>How each gate is played on each qubit of a chip: a device configuration of qblox-scheduler.</summary>
public sealed class DeviceConfig : IDisposable
{
    private DeviceConfig(QraceControlDeviceConfig handle)
    {
        Handle = handle;
    }

    internal QraceControlDeviceConfig Handle { get; }

    /// <summary>Reads a file by the end of its name: <c>.json</c>, <c>.yaml</c> or <c>.yml</c>.</summary>
    public static DeviceConfig FromFile(string path)
    {
        var (text, format) = Document.ReadFile(path);
        return new DeviceConfig(QraceControlApi.DeviceConfigRead(text, format));
    }

    /// <summary>Reads the text of a JSON file.</summary>
    public static DeviceConfig FromJson(string text)
    {
        return new DeviceConfig(QraceControlApi.DeviceConfigRead(Arguments.CheckText(text, nameof(text)), QraceControlFormat.Json));
    }

    /// <summary>Reads the text of a YAML file.</summary>
    public static DeviceConfig FromYaml(string text)
    {
        return new DeviceConfig(QraceControlApi.DeviceConfigRead(Arguments.CheckText(text, nameof(text)), QraceControlFormat.Yaml));
    }

    /// <summary>Gives what was read as the text of JSON.</summary>
    public string ToJson()
    {
        return QraceControlApi.DeviceConfigToJson(Handle)!;
    }

    /// <summary>Gives the memory of the configuration back now.</summary>
    public void Dispose()
    {
        Handle.Dispose();
    }
}
