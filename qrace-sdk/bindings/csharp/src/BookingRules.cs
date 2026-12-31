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

using Qrace.Generated;

namespace Qrace;

/// <summary>What a backend allows in a booking.</summary>
public sealed record BookingRules
{
    /// <summary>The shortest that a booking may be.</summary>
    public required TimeSpan MinLength { get; init; }

    /// <summary>The longest that a booking may be.</summary>
    public required TimeSpan MaxLength { get; init; }

    /// <summary>How many bookings of one user may start on a day, in UTC.</summary>
    public required int MaxPerDay { get; init; }

    /// <summary>
    /// How long the user may run nothing before the backend runs jobs of others meanwhile.
    /// </summary>
    public required TimeSpan MaxIdleTime { get; init; }

    /// <summary>How many days ahead a booking may start.</summary>
    public required int MaxDaysAhead { get; init; }

    /// <summary>Reads the rules that the library gives.</summary>
    internal static BookingRules Read(QraceBookingRules rules)
    {
        return new BookingRules
        {
            MinLength = TimeSpan.FromSeconds(rules.MinLength),
            MaxLength = TimeSpan.FromSeconds(rules.MaxLength),
            MaxPerDay = (int)rules.MaxPerDay,
            MaxIdleTime = TimeSpan.FromSeconds(rules.MaxIdleTime),
            MaxDaysAhead = (int)rules.MaxDaysAhead,
        };
    }
}
