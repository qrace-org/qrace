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

//! The `output` variables of a program, worked out from what a run measured.

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash};

use pyo3::prelude::*;
use rfqontrol::qblox::AcquisitionResult;
use rfqontrol::schedule::{OutputResult as RustOutputResult, OutputType, OutputValues};

use crate::documents::DeviceConfig;
use crate::error::{get_invalid_input_err, to_py_err};
use crate::qasm::get_options;
use crate::record::{Field, Place, get_argument, record};

impl Field for OutputValues {
    fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
        if let Ok(values) = Vec::<bool>::from_py(value, place) {
            return Ok(Self::Bool(values));
        }
        if let Ok(values) = Vec::<i64>::from_py(value, place) {
            return Ok(Self::Int(values));
        }
        Vec::<f64>::from_py(value, place)
            .map(Self::Float)
            .map_err(|_| place.get_type_err("a sequence of bools, of ints or of floats", value))
    }

    fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        match self {
            Self::Bool(values) => values.to_object(py),
            Self::Int(values) => values.to_object(py),
            Self::Float(values) => values.to_object(py),
        }
    }

    fn to_plain<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        match self {
            Self::Bool(values) => values.to_plain(py),
            Self::Int(values) => values.to_plain(py),
            Self::Float(values) => values.to_plain(py),
        }
    }

    fn is_same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Bool(a), Self::Bool(b)) => a.is_same(b),
            (Self::Int(a), Self::Int(b)) => a.is_same(b),
            (Self::Float(a), Self::Float(b)) => a.is_same(b),
            _ => false,
        }
    }

    fn hash_into(&self, state: &mut DefaultHasher) {
        std::mem::discriminant(self).hash(state);
        match self {
            Self::Bool(values) => values.hash_into(state),
            Self::Int(values) => values.hash_into(state),
            Self::Float(values) => values.hash_into(state),
        }
    }
}

/// Puts the values of a result in the form its type has.
fn read_values(result: &mut RustOutputResult) -> PyResult<()> {
    // Takes the values out, leaving an empty list, so that they can be moved and not copied.
    let values = std::mem::replace(&mut result.values, OutputValues::Bool(Vec::new()));
    result.values = fit_values(result.kind, values)?;
    Ok(())
}

/// The values as an output of a type holds them: whole numbers become floats where the type
/// is a float, and no values at all fit any number type.
fn fit_values(kind: OutputType, values: OutputValues) -> PyResult<OutputValues> {
    let is_empty = match &values {
        OutputValues::Bool(values) => values.is_empty(),
        OutputValues::Int(values) => values.is_empty(),
        OutputValues::Float(values) => values.is_empty(),
    };
    Ok(match (kind, values) {
        (OutputType::Bool | OutputType::Bit, values @ OutputValues::Bool(_)) => values,
        (OutputType::Int | OutputType::Uint, values @ OutputValues::Int(_)) => values,
        (OutputType::Float | OutputType::Angle, values @ OutputValues::Float(_)) => values,
        (OutputType::Float | OutputType::Angle, OutputValues::Int(values)) => {
            OutputValues::Float(values.into_iter().map(|value| value as f64).collect())
        }
        (OutputType::Int | OutputType::Uint, _) if is_empty => OutputValues::Int(Vec::new()),
        (OutputType::Float | OutputType::Angle, _) if is_empty => OutputValues::Float(Vec::new()),
        _ => {
            return Err(get_invalid_input_err(
                "the values of the output do not fit its type",
            ));
        }
    })
}

record! {
    /// What one `output` of a program is in each repetition.
    OutputResult(RustOutputResult) in "rfqontrol" {
        kind,
        width,
        shape,
        values,
    }
    check |result| read_values(result);
}

/// Works out the `output` variables of an OpenQASM 3 program from what a run of it measured.
///
/// `results` are those of all the clusters that ran the program, `repetitions` is what it was
/// compiled for, and `inputs`, `includes`, `time_step` and `loop_strategy` are those it was
/// compiled with. `device` is the device it was compiled for, which a program with a
/// `durationof` or a `stretch` of its gates needs.
#[pyfunction]
#[expect(clippy::too_many_arguments, reason = "the keywords of a conversion")]
#[pyo3(signature = (program, results, repetitions, *, inputs=None, includes=None, time_step=None, loop_strategy=None, device=None))]
pub(crate) fn compute_outputs<'py>(
    py: Python<'py>,
    program: &str,
    results: &Bound<'py, PyAny>,
    repetitions: &Bound<'py, PyAny>,
    inputs: Option<&Bound<'py, PyAny>>,
    includes: Option<&Bound<'py, PyAny>>,
    time_step: Option<&Bound<'py, PyAny>>,
    loop_strategy: Option<&Bound<'py, PyAny>>,
    device: Option<&Bound<'py, DeviceConfig>>,
) -> PyResult<BTreeMap<String, OutputResult>> {
    let results: BTreeMap<String, AcquisitionResult> = get_argument(results, "results")?;
    let repetitions: u32 = get_argument(repetitions, "repetitions")?;
    let options = get_options(inputs, includes, time_step, loop_strategy, device, None)?;
    let outputs = py
        .detach(|| rfqontrol::compute_outputs(program, &results, repetitions, &options))
        .map_err(|error| to_py_err(&error))?;
    Ok((outputs.into_iter())
        .map(|(name, inner)| (name, OutputResult { inner }))
        .collect())
}
