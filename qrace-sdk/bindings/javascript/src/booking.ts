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

/** Bookings: times in which a quantum computer runs the jobs of one user. */

import type { QraceBookingRules, QraceBookings } from '../generated/qrace/index.js';
import { checkInstance } from './arguments.js';
import { native } from './native.js';

/** A time in which a backend runs the jobs of one user. */
export interface Booking {
  id: string;
  /** Whose it is, or an empty text: only they and administrators are told. */
  userId: string;
  startsAt: Date;
  endsAt: Date;
}

/** What a backend allows in a booking. Lengths are in seconds. */
export interface BookingRules {
  minLength: number;
  maxLength: number;
  /** The bookings of one user that may start on a day, in UTC. */
  maxPerDay: number;
  /** How long the user may run nothing before the backend runs jobs of others meanwhile. */
  maxIdleTime: number;
  /** How many days ahead a booking may start. */
  maxDaysAhead: number;
}

/**
 * Copies bookings out of the library.
 *
 * @internal
 */
export function readBookings(list: QraceBookings): Booking[] {
  return Array.from({ length: native.bookingsGetCount(list) }, (_, index) => {
    const found = native.bookingsGetBooking(list, index);
    return {
      id: found.id ?? '',
      userId: found.userId ?? '',
      startsAt: readTime(found.startsAt),
      endsAt: readTime(found.endsAt),
    };
  });
}

/**
 * Reads the rules that the library gives.
 *
 * @internal
 */
export function readBookingRules(rules: QraceBookingRules): BookingRules {
  return {
    ...rules,
    maxPerDay: Number(rules.maxPerDay),
    maxDaysAhead: Number(rules.maxDaysAhead),
  };
}

/**
 * The time that is so many seconds after 1970 began, in UTC.
 *
 * @internal
 */
export function readTime(seconds: number): Date {
  return new Date(Math.round(seconds * 1000));
}

/**
 * The seconds from 1970 to a time.
 *
 * @internal
 */
export function getSeconds(time: unknown, name: string): number {
  return checkInstance(time, Date, name).getTime() / 1000;
}
