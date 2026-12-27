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

using RfqontrolTuner.Generated;

namespace RfqontrolTuner;

/// <summary>
/// The library refused what it was asked, an instrument failed, or a node did not calibrate a qubit or coupler.
/// </summary>
public sealed class RfqontrolTunerException : Exception
{
    /// <summary>An exception as the library throws one, for a test of the code that catches it.</summary>
    public RfqontrolTunerException(string message, ErrorKind kind)
        : base(message)
    {
        Kind = kind;
    }

    /// <summary>The exception of a status of the C ABI, which the generated layer makes.</summary>
    internal RfqontrolTunerException(RfqTunerStatus status, string message, uint line, uint column, string? detail)
        : this(message, GetKind(status))
    {
    }

    /// <summary>What went wrong.</summary>
    public ErrorKind Kind { get; }

    /// <summary>What a status other than <c>Ok</c> says went wrong.</summary>
    internal static ErrorKind GetKind(RfqTunerStatus status)
    {
        return status switch
        {
            RfqTunerStatus.ConnectionError => ErrorKind.Connection,
            RfqTunerStatus.Timeout => ErrorKind.Timeout,
            RfqTunerStatus.ProtocolError => ErrorKind.Protocol,
            RfqTunerStatus.InstrumentError => ErrorKind.Instrument,
            RfqTunerStatus.Unsupported => ErrorKind.Unsupported,
            RfqTunerStatus.InvalidInput => ErrorKind.InvalidInput,
            RfqTunerStatus.Stopped => ErrorKind.Stopped,
            RfqTunerStatus.IoError => ErrorKind.Io,
            RfqTunerStatus.AnalysisFailed => ErrorKind.AnalysisFailed,
            _ => ErrorKind.InternalError,
        };
    }
}
