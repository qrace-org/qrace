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

//! Schedules from Python.

use pyo3::prelude::*;
use qrace_control::schedule::compile_to_device as compile_schedule;

use crate::documents::{DeviceConfig, Schedule, TimedSchedule};
use crate::error::to_py_err;

/// Compiles a schedule of gates and pulse-level operations to a timed schedule, for the device
/// configuration. Returns the timed schedule, for `qrace.control.qblox.compile`.
#[pyfunction]
pub(crate) fn compile_to_device(
    py: Python<'_>,
    schedule: &Bound<'_, Schedule>,
    device_config: &Bound<'_, DeviceConfig>,
) -> PyResult<TimedSchedule> {
    let (schedule, device) = (&schedule.get().inner, &device_config.get().inner);
    let inner = py
        .detach(|| compile_schedule(schedule, device))
        .map_err(|error| to_py_err(&error))?;
    Ok(TimedSchedule { inner })
}
