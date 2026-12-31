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

namespace Qrace;

/// <summary>Times as the library has them: the seconds since 1970, in UTC.</summary>
internal static class UnixTime
{
    /// <summary>Reads a time to the microsecond.</summary>
    internal static DateTimeOffset Read(double seconds)
    {
        return DateTimeOffset.UnixEpoch.AddMicroseconds(Math.Round(seconds * 1e6));
    }

    /// <summary>The seconds since 1970 of a time.</summary>
    internal static double GetSeconds(DateTimeOffset time)
    {
        return (time - DateTimeOffset.UnixEpoch).TotalSeconds;
    }
}
