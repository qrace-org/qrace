// This code is part of rfqontrol.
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

#nullable enable

namespace __NAMESPACE__;

using System;

/// <summary>A failure the library reported.</summary>
public sealed class __PREFIX__Exception : Exception
{
    internal __PREFIX__Exception(__STATUS__ kind, string message, uint line, uint column, string? detail)
        : base(message)
    {
        Kind = kind;
        Line = line;
        Column = column;
        Detail = detail;
    }

    /// <summary>What kind of failure it is.</summary>
    public __STATUS__ Kind { get; }

    /// <summary>The line of a program's text the failure is at, from 1, or 0 if it is at none.</summary>
    public uint Line { get; }

    /// <summary>The column of a program's text the failure is at, from 1, or 0 if it is at none.</summary>
    public uint Column { get; }

    /// <summary>What a program is refused for, as JSON, or null.</summary>
    public string? Detail { get; }
}
