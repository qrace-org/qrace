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

namespace RfqontrolTuner;

/// <summary>
/// Checks of arguments before they reach the library, which stops reading a text at a zero character. Each gives
/// the argument as the library takes it, or throws an exception that names it.
/// </summary>
internal static class Arguments
{
    private static readonly TimeSpan DefaultTimeout = TimeSpan.FromSeconds(60);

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

    /// <summary>Texts without a zero character.</summary>
    internal static string[] CheckTexts(IEnumerable<string> texts, string name)
    {
        ArgumentNullException.ThrowIfNull(texts, name);
        return [.. texts.Select(text => CheckText(text, name))];
    }

    /// <summary>A time to wait, in milliseconds: a minute if it is left out.</summary>
    internal static ulong CheckTimeout(TimeSpan? timeout, string name)
    {
        var milliseconds = Math.Ceiling((timeout ?? DefaultTimeout).TotalMilliseconds);
        if (milliseconds is <= 0 or > uint.MaxValue)
        {
            throw new ArgumentOutOfRangeException(name, timeout, "A timeout is above 0, and 49 days at most.");
        }
        return (ulong)milliseconds;
    }
}
