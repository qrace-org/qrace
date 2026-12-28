// This code is part of alqontrol.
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

using Alqontrol.Generated;

namespace Alqontrol;

/// <summary>The page a drawing is made for.</summary>
public enum Theme
{
    /// <summary>Dark lines on white.</summary>
    Light,

    /// <summary>Light lines on near black.</summary>
    Dark,
}

/// <summary>A theme as the library has it.</summary>
internal static class Themes
{
    internal static AlqTheme ToNative(this Theme theme)
    {
        return theme switch
        {
            Theme.Light => AlqTheme.Light,
            Theme.Dark => AlqTheme.Dark,
            _ => throw new ArgumentOutOfRangeException(nameof(theme), theme, "A theme is Light or Dark."),
        };
    }
}
