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

/// <summary>A time in which a backend runs the jobs of one user.</summary>
public sealed record Booking
{
    /// <summary>What the cloud knows it by.</summary>
    public required string Id { get; init; }

    /// <summary>Whose it is, or an empty text: only they and administrators are told.</summary>
    public required string UserId { get; init; }

    /// <summary>When it starts, in UTC.</summary>
    public required DateTimeOffset StartsAt { get; init; }

    /// <summary>When it ends, in UTC.</summary>
    public required DateTimeOffset EndsAt { get; init; }

    /// <summary>Copies bookings out of the library, and frees what it has for them.</summary>
    internal static IReadOnlyList<Booking> ReadAll(QraceBookings handle)
    {
        using var list = handle;
        var bookings = new List<Booking>();
        var count = QraceApi.BookingsGetCount(list);
        for (nuint index = 0; index < count; index++)
        {
            var found = QraceApi.BookingsGetBooking(list, index);
            bookings.Add(new Booking
            {
                Id = found.Id ?? "",
                UserId = found.UserId ?? "",
                StartsAt = UnixTime.Read(found.StartsAt),
                EndsAt = UnixTime.Read(found.EndsAt),
            });
        }
        return bookings;
    }
}
