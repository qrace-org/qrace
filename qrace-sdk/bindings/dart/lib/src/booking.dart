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

/// Bookings: times in which a quantum computer runs the jobs of one user.
library;

import 'generated/qrace/api.dart' as layer;

/// A time in which a backend runs the jobs of one user. The times are in UTC.
final class Booking {
  const Booking._({required this.id, required this.userId, required this.startsAt, required this.endsAt});

  final String id;

  /// Whose it is, or an empty text: only they and administrators are told.
  final String userId;

  final DateTime startsAt;
  final DateTime endsAt;

  @override
  String toString() => 'Booking($startsAt to $endsAt)';
}

/// What a backend allows in a booking.
final class BookingRules {
  const BookingRules._({
    required this.minLength,
    required this.maxLength,
    required this.maxPerDay,
    required this.maxIdleTime,
    required this.maxDaysAhead,
  });

  final Duration minLength;
  final Duration maxLength;

  /// The bookings of one user that may start on a day, in UTC.
  final int maxPerDay;

  /// How long the user may run nothing before the backend runs jobs of others meanwhile.
  final Duration maxIdleTime;

  /// How many days ahead a booking may start.
  final int maxDaysAhead;
}

/// Copies bookings out of the library.
List<Booking> readBookings(layer.Bookings list) => List.generate(layer.bookingsGetCount(list), (index) {
  final found = layer.bookingsGetBooking(list, index);
  return Booking._(
    id: found.id ?? '',
    userId: found.userId ?? '',
    startsAt: readTime(found.startsAt),
    endsAt: readTime(found.endsAt),
  );
});

/// Reads the rules that the library gives.
BookingRules readBookingRules(layer.BookingRules rules) => BookingRules._(
  minLength: _readDuration(rules.minLength),
  maxLength: _readDuration(rules.maxLength),
  maxPerDay: rules.maxPerDay,
  maxIdleTime: _readDuration(rules.maxIdleTime),
  maxDaysAhead: rules.maxDaysAhead,
);

/// The time in UTC that is so many seconds after 1970 began.
DateTime readTime(double seconds) =>
    DateTime.fromMicrosecondsSinceEpoch((seconds * 1e6).round(), isUtc: true);

/// The seconds from 1970 to a time.
double getSeconds(DateTime time) => time.microsecondsSinceEpoch / 1e6;

Duration _readDuration(double seconds) => Duration(microseconds: (seconds * 1e6).round());
