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

//! The C ABI's bookings: times in which a quantum computer runs the jobs of one user.

use std::ffi::{CString, c_char};

use qrace::{Booking, Result};

use crate::backend::QraceBackend;
use crate::error::{QraceStatus, get_invalid, run};
use crate::handles::{free, get, put, set};
use crate::text::{get_c_string, get_text, put_text};
use crate::time::{get_seconds, get_time};

/// The bookings a quantum computer had when it was asked.
pub struct QraceBookings(Vec<HeldBooking>);

/// A booking, with its text as C reads it.
struct HeldBooking {
    booking: Booking,
    id: CString,
    user_id: CString,
}

/// A time in which a quantum computer runs the jobs of one user.
#[repr(C)]
#[derive(Debug)]
pub struct QraceBooking {
    /// Zero-terminated text the bookings own, valid until they are freed, as is the one below.
    pub id: *const c_char,
    /// Whose it is, or empty text: only they and administrators are told.
    pub user_id: *const c_char,
    /// In seconds since 1970, in UTC, as is the one below.
    pub starts_at: f64,
    pub ends_at: f64,
}

/// What a quantum computer allows in a booking.
#[repr(C)]
#[derive(Debug)]
pub struct QraceBookingRules {
    /// In seconds, as is the one below.
    pub min_length: f64,
    pub max_length: f64,
    /// The bookings of one user that may start on a day, in UTC.
    pub max_per_day: u64,
    /// How many seconds the user may run nothing before jobs of others are run meanwhile.
    pub max_idle_time: f64,
    /// How far ahead a booking may start, in days.
    pub max_days_ahead: u64,
}

impl QraceBookings {
    /// Refuses a text that C cannot hold.
    fn new(bookings: Vec<Booking>) -> Result<Self> {
        let mut held = Vec::new();
        for booking in bookings {
            held.push(HeldBooking {
                id: get_c_string(&booking.id)?,
                user_id: get_c_string(&booking.user_id)?,
                booking,
            });
        }
        Ok(Self(held))
    }
}

/// Asks the cloud what the backend allows in a booking, and writes it to `*rules`.
///
/// # Safety
///
/// `backend` must be a handle of a backend, and `rules` must point to memory a `QraceBookingRules`
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_backend_get_booking_rules(
    backend: *const QraceBackend,
    rules: *mut QraceBookingRules,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let found = unsafe { get(backend, "backend") }?
            .backend
            .booking_rules()?;
        let found = QraceBookingRules {
            min_length: found.min_length.as_secs_f64(),
            max_length: found.max_length.as_secs_f64(),
            max_per_day: found.max_per_day,
            max_idle_time: found.max_idle_time.as_secs_f64(),
            max_days_ahead: found.max_days_ahead,
        };
        // SAFETY: as the caller guarantees.
        unsafe { set(rules, "rules", found) }
    })
}

/// Asks the cloud for the bookings of the backend that have not ended, by when they start.
///
/// On success `*bookings` is a handle to free with `qrace_bookings_free`; on failure it is null.
///
/// # Safety
///
/// `backend` must be a handle of a backend, and `bookings` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_backend_get_bookings(
    backend: *const QraceBackend,
    bookings: *mut *mut QraceBookings,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(bookings, "bookings", || {
            QraceBookings::new(get(backend, "backend")?.backend.bookings()?)
        })
    }
}

/// Asks the cloud for those bookings of the backend that are the token's user's own and have not
/// ended, by when they start.
///
/// On success `*bookings` is a handle to free with `qrace_bookings_free`; on failure it is null.
///
/// # Safety
///
/// `backend` must be a handle of a backend, and `bookings` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_backend_get_my_bookings(
    backend: *const QraceBackend,
    bookings: *mut *mut QraceBookings,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(bookings, "bookings", || {
            QraceBookings::new(get(backend, "backend")?.backend.my_bookings()?)
        })
    }
}

/// Books the backend from `starts_at` to `ends_at`, in seconds since 1970, in UTC. Meanwhile it runs
/// only the jobs of the token's user. The token must be for no project.
///
/// On success `*booking_id` is the id of the booking, text to free with `qrace_free_string`; on
/// failure it is null.
///
/// # Safety
///
/// `backend` must be a handle of a backend, and `booking_id` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_backend_create_booking(
    backend: *const QraceBackend,
    starts_at: f64,
    ends_at: f64,
    booking_id: *mut *mut c_char,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put_text(booking_id, "booking_id", || {
            let handle = get(backend, "backend")?;
            let starts_at = get_time(starts_at, "starts_at")?;
            let ends_at = get_time(ends_at, "ends_at")?;
            handle.backend.create_booking(starts_at, ends_at)
        })
    }
}

/// Moves a booking of the backend that has not started to other times, in seconds since 1970, in
/// UTC. One that cannot be moved there stays as it is.
///
/// # Safety
///
/// `backend` must be a handle of a backend, and `booking_id` zero-terminated text.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_backend_change_booking(
    backend: *const QraceBackend,
    booking_id: *const c_char,
    starts_at: f64,
    ends_at: f64,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(backend, "backend") }?;
        // SAFETY: as the caller guarantees.
        let booking_id = unsafe { get_text(booking_id, "booking_id") }?;
        let starts_at = get_time(starts_at, "starts_at")?;
        let ends_at = get_time(ends_at, "ends_at")?;
        handle
            .backend
            .change_booking(booking_id, starts_at, ends_at)
    })
}

/// Cancels a booking of the backend that has not started.
///
/// # Safety
///
/// `backend` must be a handle of a backend, and `booking_id` zero-terminated text.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_backend_cancel_booking(
    backend: *const QraceBackend,
    booking_id: *const c_char,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(backend, "backend") }?;
        // SAFETY: as the caller guarantees.
        let booking_id = unsafe { get_text(booking_id, "booking_id") }?;
        handle.backend.cancel_booking(booking_id)
    })
}

/// Writes to `*count` how many bookings there are.
///
/// # Safety
///
/// `bookings` must be a handle of bookings, and `count` must point to memory a `size_t` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_bookings_get_count(
    bookings: *const QraceBookings,
    count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let bookings = unsafe { get(bookings, "bookings") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(count, "count", bookings.0.len()) }
    })
}

/// Writes to `*booking` the booking at `index`, from 0.
///
/// # Safety
///
/// `bookings` must be a handle of bookings, and `booking` must point to memory a `QraceBooking` can
/// be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_bookings_get_booking(
    bookings: *const QraceBookings,
    index: usize,
    booking: *mut QraceBooking,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let bookings = unsafe { get(bookings, "bookings") }?;
        let Some(held) = bookings.0.get(index) else {
            let count = bookings.0.len();
            let message = format!("there is no booking {index}: there are {count}");
            return Err(get_invalid(message));
        };
        let found = QraceBooking {
            id: held.id.as_ptr(),
            user_id: held.user_id.as_ptr(),
            starts_at: get_seconds(held.booking.starts_at),
            ends_at: get_seconds(held.booking.ends_at),
        };
        // SAFETY: as the caller guarantees.
        unsafe { set(booking, "booking", found) }
    })
}

/// Frees bookings. Passing null does nothing.
///
/// # Safety
///
/// `bookings` must be null or a handle of bookings that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_bookings_free(bookings: *mut QraceBookings) {
    // SAFETY: as the caller guarantees.
    unsafe { free(bookings) }
}
