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
using QraceTwin.Generated;

namespace Qrace.Control;

/// <summary>The library refused what it was asked, or an instrument failed.</summary>
public sealed class ControlException : Exception
{
    /// <summary>An exception as the library throws one, for a test of the code that catches it.</summary>
    public ControlException(string message, ErrorKind kind, int line = 0, int column = 0, string? detail = null)
        : base(message)
    {
        Kind = kind;
        Line = line;
        Column = column;
        Detail = detail;
    }

    /// <summary>The exception of a status of the C ABI, which the generated layer makes.</summary>
    internal ControlException(QraceControlStatus status, string message, uint line, uint column, string? detail)
        : this(message, GetKind(status), (int)line, (int)column, detail)
    {
    }

    /// <summary>The exception of a status of the twin's C ABI.</summary>
    internal ControlException(QraceTwinStatus status, string message, uint line, uint column, string? detail)
        : this(message, GetKind(status), (int)line, (int)column, detail)
    {
    }

    /// <summary>What went wrong.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The line of a program the mistake is at, from 1, or 0 if it is in none.</summary>
    public int Line { get; }

    /// <summary>The column of a program the mistake is at, from 1, or 0 if it is in none.</summary>
    public int Column { get; }

    /// <summary>What a program was refused for, as JSON, if the library says more of it.</summary>
    public string? Detail { get; }

    private static ErrorKind GetKind(QraceControlStatus status)
    {
        return status switch
        {
            QraceControlStatus.ConnectionError => ErrorKind.Connection,
            QraceControlStatus.Timeout => ErrorKind.Timeout,
            QraceControlStatus.ProtocolError => ErrorKind.Protocol,
            QraceControlStatus.InstrumentError => ErrorKind.Instrument,
            QraceControlStatus.Unsupported => ErrorKind.Unsupported,
            QraceControlStatus.InvalidInput => ErrorKind.InvalidInput,
            QraceControlStatus.Stopped => ErrorKind.Stopped,
            _ => ErrorKind.InternalError,
        };
    }

    private static ErrorKind GetKind(QraceTwinStatus status)
    {
        return status switch
        {
            QraceTwinStatus.InvalidInput => ErrorKind.InvalidInput,
            QraceTwinStatus.ListenError => ErrorKind.Connection,
            _ => ErrorKind.InternalError,
        };
    }
}
