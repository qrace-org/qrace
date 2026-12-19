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

//! OpenQASM 3 programs from Python.

use pyo3::prelude::*;
use pythonize::pythonize;
use rfqontrol::qasm::parse as parse_program;
use rfqontrol::qblox::HardwareConfig;
use rfqontrol::schedule::{QuantumDevice, convert_to_schedule as convert_program};

use crate::error::to_py_err;
use crate::text::get_json_text;

/// Parses an OpenQASM 3 program.
///
/// Returns the syntax tree, in the shape of the package `openqasm3`: each node a dict with
/// its type under `node`.
#[pyfunction]
pub(crate) fn parse<'py>(py: Python<'py>, program: &str) -> PyResult<Bound<'py, PyAny>> {
    let tree = py
        .detach(|| parse_program(program))
        .map_err(|error| to_py_err(&error))?;
    Ok(pythonize(py, &tree)?)
}

/// Converts an OpenQASM 3 program to a schedule of gates that is run once.
///
/// Returns the schedule, for `compile_to_device`.
#[pyfunction]
pub(crate) fn convert_to_schedule<'py>(
    py: Python<'py>,
    program: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let schedule = py
        .detach(|| convert_program(&parse_program(program)?))
        .map_err(|error| to_py_err(&error))?;
    Ok(pythonize(py, &schedule)?)
}

/// Compiles an OpenQASM 3 program to instructions, to be run `repetitions` times.
///
/// `device_config` and `hardware_config` are qblox-scheduler's configurations: each a dict,
/// or the text of a JSON or YAML file. Returns the instructions of each cluster, by its name.
///
/// It is `rfqontrol.compile`; the timed schedule compiler of `rfqontrol.qblox` has the name here.
#[pyfunction(name = "compile_program")]
#[pyo3(signature = (program, device_config, hardware_config, repetitions=1))]
pub(crate) fn compile<'py>(
    py: Python<'py>,
    program: &str,
    device_config: &Bound<'py, PyAny>,
    hardware_config: &Bound<'py, PyAny>,
    repetitions: u32,
) -> PyResult<Bound<'py, PyAny>> {
    let device_config = get_json_text(device_config, "device_config", true)?;
    let hardware_config = get_json_text(hardware_config, "hardware_config", false)?;
    let compiled = py
        .detach(|| {
            let device = QuantumDevice::from_json_or_yaml(&device_config)?;
            let hardware = HardwareConfig::from_json_or_yaml(&hardware_config)?;
            rfqontrol::compile(program, repetitions, &device, &hardware)
        })
        .map_err(|error| to_py_err(&error))?;
    Ok(pythonize(py, &compiled)?)
}
