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

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict};
use pythonize::pythonize;
use rfqontrol::qasm::parse as parse_program;
use rfqontrol::qblox::HardwareConfig;
use rfqontrol::schedule::{
    ConversionOptions, QuantumDevice, convert_to_schedule_with as convert_program,
};

use crate::error::{get_invalid_input_err, to_py_err};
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

/// What a program is given: the values of its inputs, the files it includes and the time
/// step, any of which may be `None`.
fn get_options(
    py: Python<'_>,
    inputs: Option<&Bound<'_, PyDict>>,
    includes: Option<&Bound<'_, PyDict>>,
    time_step: Option<&Bound<'_, PyAny>>,
) -> PyResult<String> {
    let options = PyDict::new(py);
    if let Some(inputs) = inputs {
        options.set_item("inputs", inputs)?;
    }
    if let Some(includes) = includes {
        options.set_item("includes", includes)?;
    }
    if let Some(time_step) = time_step {
        // True is the number 1 to Python, and is no length of time.
        if time_step.is_instance_of::<PyBool>() {
            return Err(PyTypeError::new_err(
                "'time_step' is a number of seconds, not a bool",
            ));
        }
        let seconds: f64 = time_step.extract()?;
        if !seconds.is_finite() {
            let message = "the time step is a number of seconds above 0";
            return Err(get_invalid_input_err(message));
        }
        options.set_item("time_step", seconds)?;
    }
    get_json_text(options.as_any(), "inputs, includes and time_step", false)
}

/// Converts an OpenQASM 3 program to a schedule of gates that is run once.
///
/// `inputs` is the value of each `input` of the program, by name: a number, `True` or
/// `False`, a duration as a number of seconds, and a list of these for an array. `includes` is the text of each file the
/// program includes, by the name it is included as. `time_step` is how long `1dt` is, in
/// seconds. Returns the schedule, for `compile_to_device`.
#[pyfunction]
#[pyo3(signature = (program, *, inputs=None, includes=None, time_step=None))]
pub(crate) fn convert_to_schedule<'py>(
    py: Python<'py>,
    program: &str,
    inputs: Option<&Bound<'py, PyDict>>,
    includes: Option<&Bound<'py, PyDict>>,
    time_step: Option<&Bound<'_, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let options = get_options(py, inputs, includes, time_step)?;
    let schedule = py
        .detach(|| {
            let options = ConversionOptions::from_json(&options)?;
            convert_program(&parse_program(program)?, &options)
        })
        .map_err(|error| to_py_err(&error))?;
    Ok(pythonize(py, &schedule)?)
}

/// Compiles an OpenQASM 3 program to instructions, to be run `repetitions` times.
///
/// `device_config` and `hardware_config` are qblox-scheduler's configurations: each a dict,
/// or the text of a JSON or YAML file. `inputs`, `includes` and `time_step` are as for
/// `convert_to_schedule`. Returns the instructions of each cluster, by its name.
///
/// It is `rfqontrol.compile`; the timed schedule compiler of `rfqontrol.qblox` has the name here.
// The arguments are those of the Python function, which takes the last three by name.
#[expect(clippy::too_many_arguments)]
#[pyfunction(name = "compile_program")]
#[pyo3(signature = (program, device_config, hardware_config, repetitions=1, *, inputs=None, includes=None, time_step=None))]
pub(crate) fn compile<'py>(
    py: Python<'py>,
    program: &str,
    device_config: &Bound<'py, PyAny>,
    hardware_config: &Bound<'py, PyAny>,
    repetitions: u32,
    inputs: Option<&Bound<'py, PyDict>>,
    includes: Option<&Bound<'py, PyDict>>,
    time_step: Option<&Bound<'_, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let device_config = get_json_text(device_config, "device_config", true)?;
    let hardware_config = get_json_text(hardware_config, "hardware_config", false)?;
    let options = get_options(py, inputs, includes, time_step)?;
    let compiled = py
        .detach(|| {
            let device = QuantumDevice::from_json_or_yaml(&device_config)?;
            let hardware = HardwareConfig::from_json_or_yaml(&hardware_config)?;
            let options = ConversionOptions::from_json(&options)?;
            rfqontrol::compile_with(program, repetitions, &device, &hardware, &options)
        })
        .map_err(|error| to_py_err(&error))?;
    Ok(pythonize(py, &compiled)?)
}
