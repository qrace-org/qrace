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

namespace Qrace.Control;

/// <summary>
/// Checks of arguments before they reach the library, which has no negative counts and stops reading a
/// text at a zero character. Each gives the argument as the library takes it, or throws an exception that
/// names it.
/// </summary>
internal static class Arguments
{
    private static readonly TimeSpan DefaultTimeout = TimeSpan.FromSeconds(10);

    /// <summary>How many there are, or which one: a number from 0.</summary>
    internal static uint CheckCount(int count, string name)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(count, name);
        return (uint)count;
    }

    /// <summary>The address of a module or the number of a DAC: a number from 0 to 255.</summary>
    internal static byte CheckByte(int number, string name)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(number, name);
        ArgumentOutOfRangeException.ThrowIfGreaterThan(number, byte.MaxValue, name);
        return (byte)number;
    }

    /// <summary>A text without a zero character.</summary>
    internal static string CheckText(string text, string name)
    {
        ArgumentNullException.ThrowIfNull(text, name);
        if (text.Contains('\0'))
        {
            throw new ArgumentException("The text has a zero character in it.", name);
        }
        return text;
    }

    /// <summary>A time to wait, in milliseconds: 10 seconds if it is left out.</summary>
    internal static uint CheckTimeout(TimeSpan? timeout, string name)
    {
        var milliseconds = Math.Ceiling((timeout ?? DefaultTimeout).TotalMilliseconds);
        if (milliseconds is <= 0 or > uint.MaxValue)
        {
            throw new ArgumentOutOfRangeException(name, timeout, "A timeout is above 0, and 49 days at most.");
        }
        return (uint)milliseconds;
    }
}
