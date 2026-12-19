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

//! Schedules from Python.

use pyo3::prelude::*;
use pythonize::pythonize;
use rfqontrol::schedule::{QuantumDevice, Schedule, compile_to_device as compile_schedule};

use crate::error::to_py_err;
use crate::text::get_json_text;

/// Compiles a schedule of gates and pulse-level operations to a timed schedule.
///
/// `schedule` is a dict, or JSON text, with `name`, `repetitions`, `clocks` and `operations`.
/// `device_config` is a qblox-scheduler device configuration: a dict, or the text of a JSON or
/// YAML file. Returns the timed schedule, for `rfqontrol.qblox.compile`.
#[pyfunction]
pub(crate) fn compile_to_device<'py>(
    py: Python<'py>,
    schedule: &Bound<'py, PyAny>,
    device_config: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let schedule = get_json_text(schedule, "schedule", false)?;
    let device_config = get_json_text(device_config, "device_config", true)?;
    let timed = py
        .detach(|| {
            let schedule = Schedule::from_json(&schedule)?;
            let device = QuantumDevice::from_json_or_yaml(&device_config)?;
            compile_schedule(&schedule, &device)
        })
        .map_err(|error| to_py_err(&error))?;
    Ok(pythonize(py, &timed)?)
}
