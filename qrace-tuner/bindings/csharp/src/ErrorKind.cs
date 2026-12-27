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

/// <summary>What went wrong, as a program may want to tell them apart.</summary>
public enum ErrorKind
{
    /// <summary>An instrument could not be reached, or the connection broke.</summary>
    Connection,

    /// <summary>An instrument took longer than it was given.</summary>
    Timeout,

    /// <summary>An instrument answered what it should not have.</summary>
    Protocol,

    /// <summary>An instrument says that something went wrong.</summary>
    Instrument,

    /// <summary>What is asked is not supported.</summary>
    Unsupported,

    /// <summary>A value cannot be used, or a configuration has a mistake in it.</summary>
    InvalidInput,

    /// <summary>A fault of rfqontrol-tuner's own.</summary>
    InternalError,

    /// <summary>It was stopped before it was done.</summary>
    Stopped,

    /// <summary>A file could not be read or written.</summary>
    Io,

    /// <summary>What was measured does not show what the node looks for.</summary>
    AnalysisFailed,
}
