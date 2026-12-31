# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

"""Bookings: times in which a quantum computer runs the jobs of one user."""

from __future__ import annotations

import dataclasses
import datetime

from qrace._layer import api


@dataclasses.dataclass(frozen=True)
class Booking:
    """A time in which a backend runs the jobs of one user. The times are in UTC."""

    id: str
    # Whose it is, or empty: only they and administrators are told.
    user_id: str
    starts_at: datetime.datetime
    ends_at: datetime.datetime


@dataclasses.dataclass(frozen=True)
class BookingRules:
    """What a backend allows in a booking. Lengths are in seconds."""

    min_length: float
    max_length: float
    # The bookings of one user that may start on a day, in UTC.
    max_per_day: int
    # How long the user may run nothing before the backend runs jobs of others meanwhile.
    max_idle_time: float
    # How many days ahead a booking may start.
    max_days_ahead: int


def read_bookings(handle: api.Bookings) -> list[Booking]:
    """Copies bookings out of the library, and frees what it has for them."""
    with handle:
        found = [api.bookings_get_booking(handle, index) for index in range(api.bookings_get_count(handle))]
    return [
        Booking(booking.id or "", booking.user_id or "", read_time(booking.starts_at), read_time(booking.ends_at))
        for booking in found
    ]


def read_booking_rules(rules: api.BookingRules) -> BookingRules:
    """Makes the rules of what the library has for them."""
    return BookingRules(**dataclasses.asdict(rules))


def read_time(seconds: float) -> datetime.datetime:
    """Makes a time in UTC of the seconds since 1970."""
    return datetime.datetime.fromtimestamp(seconds, datetime.timezone.utc)
