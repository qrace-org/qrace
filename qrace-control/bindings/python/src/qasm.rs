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

//! OpenQASM 3 programs from Python.

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash};

use pyo3::prelude::*;
use pyo3::types::{PyBool, PyFloat, PyInt, PyList};
use qrace_control::qasm::parse;
use qrace_control::schedule::{
    ConversionOptions, Input, Schedule as RustSchedule, convert_to_schedule_with,
};

use crate::documents::{CompiledInstructions, DeviceConfig, HardwareConfig, Schedule};
use crate::error::to_py_err;
use crate::record::{Field, Place, get_argument, get_optional_argument};

/// The value of an input: a bool, an int, a float, or a list of these for an array.
impl Field for Input {
    fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
        if let Ok(value) = value.cast::<PyBool>() {
            return Ok(Self::Bool(value.is_true()));
        }
        if value.is_instance_of::<PyInt>() {
            return i64::from_py(value, place).map(Self::Integer);
        }
        if value.is_instance_of::<PyFloat>() {
            return f64::from_py(value, place).map(Self::Float);
        }
        Vec::from_py(value, place)
            .map(Self::Array)
            .map_err(|_| place.get_type_err("a bool, an int, a float or a list of these", value))
    }

    fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        match self {
            Self::Bool(value) => value.to_object(py),
            Self::Integer(value) => value.to_object(py),
            Self::Float(value) => value.to_object(py),
            Self::Array(values) => {
                let items = (values.iter())
                    .map(|value| value.to_object(py))
                    .collect::<PyResult<Vec<_>>>()?;
                Ok(PyList::new(py, items)?.into_any())
            }
        }
    }

    fn is_same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::Integer(a), Self::Integer(b)) => a == b,
            (Self::Float(a), Self::Float(b)) => a.is_same(b),
            (Self::Array(a), Self::Array(b)) => a.is_same(b),
            _ => false,
        }
    }

    fn hash_into(&self, state: &mut DefaultHasher) {
        std::mem::discriminant(self).hash(state);
        match self {
            Self::Bool(value) => value.hash(state),
            Self::Integer(value) => value.hash(state),
            Self::Float(value) => value.hash_into(state),
            Self::Array(values) => values.hash_into(state),
        }
    }
}

/// What a program is given: the values of its inputs, the files it includes, the time step and
/// the device whose gates are timed.
pub(crate) fn get_options(
    inputs: Option<&Bound<'_, PyAny>>,
    includes: Option<&Bound<'_, PyAny>>,
    time_step: Option<&Bound<'_, PyAny>>,
    loop_strategy: Option<&Bound<'_, PyAny>>,
    device: Option<&Bound<'_, DeviceConfig>>,
    max_operations: Option<&Bound<'_, PyAny>>,
) -> PyResult<ConversionOptions> {
    let mut options = ConversionOptions::default();
    options.device = device.map(|device| device.get().inner.clone());
    if let Some(inputs) = inputs {
        options.inputs = get_argument::<BTreeMap<String, Input>>(inputs, "inputs")?;
    }
    if let Some(includes) = includes {
        options.includes = get_argument(includes, "includes")?;
    }
    options.time_step = get_optional_argument(time_step, "time_step")?;
    options.loop_strategy = get_optional_argument(loop_strategy, "loop_strategy")?;
    options.max_operations = get_optional_argument(max_operations, "max_operations")?;
    Ok(options)
}

/// Converts an OpenQASM 3 program to a schedule of gates, run `repetitions` times.
///
/// `inputs` is the value of each `input` of the program, by name: a number, `True` or
/// `False`, a duration as a number of seconds, and a list of these for an array. `includes` is
/// the text of each file the program includes, by the name it is included as. `time_step` is
/// how long `1dt` is, in seconds. A `for` over a range that the instrument can run is a
/// `LoopOperation` of the schedule; with the `loop_strategy` `LoopStrategy.UNROLLED` every loop
/// is written out. `device` is the device the program is for, which says how long its gates
/// take: a `durationof` or a `stretch` of them needs it.
#[pyfunction]
// The arguments are those of the Python function, which takes all but the first by name.
#[expect(clippy::too_many_arguments)]
#[pyo3(signature = (program, *, inputs=None, includes=None, time_step=None, loop_strategy=None, repetitions=None, device=None, max_operations=None))]
pub(crate) fn convert_to_schedule(
    py: Python<'_>,
    program: &str,
    inputs: Option<&Bound<'_, PyAny>>,
    includes: Option<&Bound<'_, PyAny>>,
    time_step: Option<&Bound<'_, PyAny>>,
    loop_strategy: Option<&Bound<'_, PyAny>>,
    repetitions: Option<&Bound<'_, PyAny>>,
    device: Option<&Bound<'_, DeviceConfig>>,
    max_operations: Option<&Bound<'_, PyAny>>,
) -> PyResult<Schedule> {
    let options = get_options(
        inputs,
        includes,
        time_step,
        loop_strategy,
        device,
        max_operations,
    )?;
    let repetitions: Option<u32> = get_optional_argument(repetitions, "repetitions")?;
    let inner = py
        .detach(|| convert_program(program, &options, repetitions))
        .map_err(|error| to_py_err(&error))?;
    Ok(Schedule { inner })
}

/// Compiles an OpenQASM 3 program to instructions, to be run `repetitions` times, for the
/// device and the hardware configuration. `inputs`, `includes`, `time_step` and
/// `loop_strategy` are as for `convert_to_schedule`.
// The arguments are those of the Python function, which takes the last three by name.
#[expect(clippy::too_many_arguments)]
#[pyfunction(name = "compile_program")]
#[pyo3(signature = (program, device_config, hardware_config, repetitions=None, *, inputs=None, includes=None, time_step=None, loop_strategy=None, max_operations=None))]
pub(crate) fn compile(
    py: Python<'_>,
    program: &str,
    device_config: &Bound<'_, DeviceConfig>,
    hardware_config: &Bound<'_, HardwareConfig>,
    repetitions: Option<&Bound<'_, PyAny>>,
    inputs: Option<&Bound<'_, PyAny>>,
    includes: Option<&Bound<'_, PyAny>>,
    time_step: Option<&Bound<'_, PyAny>>,
    loop_strategy: Option<&Bound<'_, PyAny>>,
    max_operations: Option<&Bound<'_, PyAny>>,
) -> PyResult<CompiledInstructions> {
    let (device, hardware) = (&device_config.get().inner, &hardware_config.get().inner);
    let repetitions: u32 = get_optional_argument(repetitions, "repetitions")?.unwrap_or(1);
    // `compile_with` times the gates on the device it compiles for.
    let options = get_options(
        inputs,
        includes,
        time_step,
        loop_strategy,
        None,
        max_operations,
    )?;
    let compiled = py
        .detach(|| qrace_control::compile_with(program, repetitions, device, hardware, &options))
        .map_err(|error| to_py_err(&error))?;
    CompiledInstructions::new(py, compiled)
}

/// The schedule of a program's text, run `repetitions` times if that is given.
fn convert_program(
    program: &str,
    options: &ConversionOptions,
    repetitions: Option<u32>,
) -> qrace_control::Result<RustSchedule> {
    let tree = parse(program)?;
    let mut schedule = convert_to_schedule_with(&tree, options)?;
    if let Some(repetitions) = repetitions {
        schedule.repetitions = repetitions;
        schedule.check()?;
    }
    Ok(schedule)
}
