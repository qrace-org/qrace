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

using QraceTwin.Generated;

namespace Qrace.Control;

/// <summary>Which output and input of which instrument drives and reads each part of a chip.</summary>
public sealed class Wiring : IDisposable
{
    private Wiring(QraceTwinWiring handle)
    {
        Handle = handle;
    }

    internal QraceTwinWiring Handle { get; }

    /// <summary>A wiring of lines made of values.</summary>
    public static Wiring Create(WiringLines lines)
    {
        ArgumentNullException.ThrowIfNull(lines);
        var values = new QraceTwinWiringValues
        {
            Drives = [.. lines.Drives.Select(drive => new QraceTwinDrive
            {
                Transmon = Check(drive.Key),
                Connector = Write(drive.Value),
            })],
            Feedlines = [.. lines.Feedlines.Select(line => new QraceTwinFeedline
            {
                Transmons = [.. line.Transmons.Select(Check)],
                Source = Write(line.Source),
                Sink = Write(line.Sink),
                Noise = line.Noise,
                Delay = line.Delay,
            })],
            Fluxes = [.. lines.Fluxes.Select(line => new QraceTwinFluxLine
            {
                Coupler = Check(line.Key),
                Port = Write(line.Value.Port),
                MixerFrequency = line.Value.MixerFrequency,
            })],
            Biases = [.. lines.Biases.Select(line => new QraceTwinBiasLine
            {
                Coupler = Check(line.Key),
                Component = Check(line.Value.Component),
                Module = Arguments.CheckByte(line.Value.Module, nameof(lines)),
                Dac = Arguments.CheckByte(line.Value.Dac, nameof(lines)),
                Resistance = line.Value.Resistance,
            })],
            Crosstalk = [.. lines.Crosstalk.Select(crosstalk => new QraceTwinCrosstalk
            {
                Line = Check(crosstalk.Line),
                Transmon = Check(crosstalk.Transmon),
                Gain = crosstalk.Gain,
                Phase = crosstalk.Phase,
            })],
            Synq = [.. lines.Synq.Select(Check)],
        };
        return new Wiring(QraceTwinApi.WiringNew(values));
    }

    /// <summary>
    /// Reads a file by the end of its name: <c>.toml</c>, <c>.json</c>, <c>.yaml</c> or <c>.yml</c>.
    /// </summary>
    public static Wiring FromFile(string path)
    {
        var (text, format) = Document.ReadFile(path);
        // The two C ABIs number the formats alike.
        return new Wiring(QraceTwinApi.WiringRead(text, (QraceControlFormat)format));
    }

    /// <summary>Reads the text of a TOML file.</summary>
    public static Wiring FromToml(string text)
    {
        return new Wiring(QraceTwinApi.WiringRead(Arguments.CheckText(text, nameof(text)), QraceControlFormat.Toml));
    }

    /// <summary>Gives what was read as the text of JSON.</summary>
    public string ToJson()
    {
        return QraceTwinApi.WiringToJson(Handle)!;
    }

    /// <summary>Gives the memory of the wiring back now.</summary>
    public void Dispose()
    {
        Handle.Dispose();
    }

    private static string Check(string name)
    {
        return Arguments.CheckText(name, nameof(name));
    }

    private static QraceTwinConnector Write(Connector connector)
    {
        return new QraceTwinConnector
        {
            Component = Check(connector.Component),
            Slot = Arguments.CheckCount(connector.Slot, nameof(connector)),
            Index = Arguments.CheckCount(connector.Index, nameof(connector)),
            Gain = connector.Gain,
        };
    }
}
