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

/// <summary>The library refused what it was asked.</summary>
public sealed class AlqontrolException : Exception
{
    /// <summary>An exception as the library throws one, for a test of the code that catches it.</summary>
    public AlqontrolException(string message, ErrorKind kind, int line = 0, int column = 0)
        : base(message)
    {
        Kind = kind;
        Line = line;
        Column = column;
    }

    /// <summary>The exception of a status of the C ABI, which the generated layer makes.</summary>
    internal AlqontrolException(AlqStatus status, string message, uint line, uint column, string? detail)
        : this(message, GetKind(status), (int)line, (int)column)
    {
        // The C ABI of alqontrol gives no detail.
        _ = detail;
    }

    /// <summary>What went wrong.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The line of a program the mistake is at, from 1, or 0 if it is in none.</summary>
    public int Line { get; }

    /// <summary>The column of a program the mistake is at, from 1, or 0 if it is in none.</summary>
    public int Column { get; }

    private static ErrorKind GetKind(AlqStatus status)
    {
        return status switch
        {
            AlqStatus.ConnectionError => ErrorKind.ConnectionError,
            AlqStatus.Timeout => ErrorKind.Timeout,
            AlqStatus.BackendError => ErrorKind.BackendError,
            AlqStatus.InvalidInput => ErrorKind.InvalidInput,
            AlqStatus.Unsupported => ErrorKind.Unsupported,
            _ => ErrorKind.InternalError,
        };
    }
}
