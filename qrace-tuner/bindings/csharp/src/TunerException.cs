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
/// The library refused what it was asked, an instrument failed, or a node did not calibrate a qubit or coupler.
/// </summary>
public sealed class TunerException : Exception
{
    /// <summary>An exception as the library throws one, for a test of the code that catches it.</summary>
    public TunerException(string message, ErrorKind kind)
        : base(message)
    {
        Kind = kind;
    }

    /// <summary>The exception of a status of the C ABI, which the generated layer makes.</summary>
    internal TunerException(QraceTunerStatus status, string message, uint line, uint column, string? detail)
        : this(message, GetKind(status))
    {
    }

    /// <summary>What went wrong.</summary>
    public ErrorKind Kind { get; }

    /// <summary>What a status other than <c>Ok</c> says went wrong.</summary>
    internal static ErrorKind GetKind(QraceTunerStatus status)
    {
        return status switch
        {
            QraceTunerStatus.ConnectionError => ErrorKind.Connection,
            QraceTunerStatus.Timeout => ErrorKind.Timeout,
            QraceTunerStatus.ProtocolError => ErrorKind.Protocol,
            QraceTunerStatus.InstrumentError => ErrorKind.Instrument,
            QraceTunerStatus.Unsupported => ErrorKind.Unsupported,
            QraceTunerStatus.InvalidInput => ErrorKind.InvalidInput,
            QraceTunerStatus.Stopped => ErrorKind.Stopped,
            QraceTunerStatus.IoError => ErrorKind.Io,
            QraceTunerStatus.AnalysisFailed => ErrorKind.AnalysisFailed,
            _ => ErrorKind.InternalError,
        };
    }
}
