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

/// <summary>A value that replaces the device configuration's for one gate: a number, a truth value or a text.</summary>
public sealed class DeviceOverride
{
    private readonly QraceControlDeviceOverride value;

    private DeviceOverride(QraceControlDeviceOverride value)
    {
        this.value = value;
    }

    /// <summary>A number.</summary>
    public static implicit operator DeviceOverride(double number)
    {
        return new DeviceOverride(new QraceControlDeviceOverride { Kind = (uint)QraceControlOverrideKind.Number, Number = number });
    }

    /// <summary>A truth value.</summary>
    public static implicit operator DeviceOverride(bool flag)
    {
        return new DeviceOverride(new QraceControlDeviceOverride { Kind = (uint)QraceControlOverrideKind.Flag, Flag = flag });
    }

    /// <summary>A text.</summary>
    public static implicit operator DeviceOverride(string text)
    {
        var checkedText = Arguments.CheckText(text, nameof(text));
        return new DeviceOverride(new QraceControlDeviceOverride { Kind = (uint)QraceControlOverrideKind.Text, Text = checkedText });
    }

    /// <summary>The overrides as the library takes them.</summary>
    internal static QraceControlDeviceOverride[] WriteAll(IReadOnlyDictionary<string, DeviceOverride>? overrides)
    {
        return [.. (overrides ?? new Dictionary<string, DeviceOverride>())
            .Select(named => named.Value.value with { Name = Arguments.CheckText(named.Key, nameof(overrides)) })];
    }
}
