// This code is part of rfqontrol.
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

//! Schedules, as rfqontrol passes them between its stages. Names are qblox-scheduler's.
//!
//! So far there is the timed schedule: pulses and acquisitions, each with its time. It names
//! no instrument.

mod complex;
mod pulse;
mod timed;

pub use num_complex::Complex64;
pub use pulse::{
    BASEBAND_CLOCK, Interpolation, PulseOperation, get_acq_label, get_clock, get_duration,
    get_port, is_acquisition,
};
pub use timed::{TimedOperation, TimedSchedule, check_timed_schedule};
