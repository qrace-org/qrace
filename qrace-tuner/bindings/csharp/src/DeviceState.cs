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

/// <summary>
/// What the nodes found of each qubit and coupler, and which nodes it is calibrated for: tergite-tuner's
/// <c>results.json</c>.
/// </summary>
public sealed class DeviceState : IDisposable
{
    internal DeviceState(QraceTunerDeviceState handle)
    {
        Handle = handle;
    }

    internal QraceTunerDeviceState Handle { get; }

    /// <summary>Reads a file by the end of its name: <c>.toml</c> or <c>.json</c>.</summary>
    public static DeviceState FromFile(string path)
    {
        var (text, format) = Document.ReadFile(path);
        return new DeviceState(QraceTunerApi.DeviceStateRead(text, format));
    }

    /// <summary>Reads the text of a JSON file.</summary>
    public static DeviceState FromJson(string text)
    {
        return Read(text, QraceControlFormat.Json);
    }

    /// <summary>Reads the text of a TOML file.</summary>
    public static DeviceState FromToml(string text)
    {
        return Read(text, QraceControlFormat.Toml);
    }

    /// <summary>Gives it as the text of JSON.</summary>
    public string ToJson()
    {
        return QraceTunerApi.DeviceStateToJson(Handle)!;
    }

    /// <summary>
    /// Gives it as the text of a calibration seed file, <c>calibration.seed.toml</c>, which qrace-backend starts from.
    /// </summary>
    public string ToCalibrationSeed()
    {
        return QraceTunerApi.DeviceStateToCalibrationSeed(Handle)!;
    }

    /// <summary>Gives the memory of the state back now.</summary>
    public void Dispose()
    {
        Handle.Dispose();
    }

    private static DeviceState Read(string text, QraceControlFormat format)
    {
        return new DeviceState(QraceTunerApi.DeviceStateRead(Arguments.CheckText(text, nameof(text)), format));
    }
}
