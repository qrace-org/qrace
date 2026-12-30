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

//! The files a dataset is kept in: what is in each.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use npyz::{DType, NpyFile, Order, WriterBuilder};
use num_complex::Complex64;
use serde::{Deserialize, Serialize};

use crate::dataset::{
    Attributes, Axis, DESCRIPTION_FILE, Dataset, Error, Values, Variable, check, check_name,
    get_shape,
};

const REAL_TYPE: &str = "<f8";
const COMPLEX_TYPE: &str = "<c16";

/// The dataset in the files that `read_file` gives by name. `place` is where they are, for the errors.
// `impl FnMut` is a function given as an argument, which may change what it holds between its calls.
pub(crate) fn decode(
    place: &Path,
    mut read_file: impl FnMut(&str) -> Result<Vec<u8>, Error>,
) -> Result<Dataset, Error> {
    let description = decode_description(place, &read_file(DESCRIPTION_FILE)?)?;
    let mut dataset = Dataset {
        attributes: description.attributes,
        ..Dataset::default()
    };
    // The axes first: each variable's shape is checked against them.
    for (name, axis) in description.axes {
        check_name(&name)?;
        let file = get_file_name(&name);
        let array = decode_array(&place.join(&file), &read_file(&file)?)?;
        let values = get_axis_values(&name, array)?;
        let attributes = axis.attributes;
        dataset.axes.insert(name, Axis { values, attributes });
    }
    for (name, variable) in description.variables {
        check_name(&name)?;
        let file = get_file_name(&name);
        let array = decode_array(&place.join(&file), &read_file(&file)?)?;
        let variable = get_variable(&dataset, &name, variable, array)?;
        dataset.variables.insert(name, variable);
    }
    check(&dataset)?;
    Ok(dataset)
}

/// The files of `dataset`, each a name and its bytes.
pub(crate) fn encode(dataset: &Dataset) -> Result<Vec<(String, Vec<u8>)>, Error> {
    check(dataset)?;
    let mut files = Vec::new();
    for (name, axis) in &dataset.axes {
        let bytes = encode_array(&[axis.values.len()], &axis.values)?;
        files.push((get_file_name(name), bytes));
    }
    for (name, variable) in &dataset.variables {
        let shape = get_shape(dataset, name, &variable.axes)?;
        let bytes = match &variable.values {
            Values::Real(values) => encode_array(&shape, values),
            Values::Complex(values) => encode_array(&shape, values),
        };
        files.push((get_file_name(name), bytes?));
    }
    files.push((DESCRIPTION_FILE.to_owned(), encode_description(dataset)?));
    Ok(files)
}

/// What `dataset.json` holds.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Description {
    #[serde(default)]
    attributes: Attributes,
    axes: BTreeMap<String, AxisDescription>,
    variables: BTreeMap<String, VariableDescription>,
}

/// What `dataset.json` says of an axis.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AxisDescription {
    #[serde(default)]
    attributes: Attributes,
}

/// What `dataset.json` says of a variable.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct VariableDescription {
    axes: Vec<String>,
    #[serde(default)]
    attributes: Attributes,
}

/// What the `text` of `dataset.json` says.
fn decode_description(place: &Path, text: &[u8]) -> Result<Description, Error> {
    let path = place.join(DESCRIPTION_FILE);
    serde_json::from_slice(text)
        .map_err(|error| Error::invalid_input(format!("{}: {error}", path.display())))
}

/// The file that holds the axis or the variable of that name.
fn get_file_name(name: &str) -> String {
    format!("{name}.npy")
}

/// The shape and the numbers of the `.npy` file whose `bytes` are given. `path` is where it is.
fn decode_array(path: &Path, bytes: &[u8]) -> Result<(Vec<usize>, Values), Error> {
    let invalid = |message: String| Error::invalid_input(format!("{}: {message}", path.display()));
    let file = NpyFile::new(bytes).map_err(|error| invalid(error.to_string()))?;
    if file.order() != Order::C {
        return Err(invalid("is in Fortran order; C order is read".into()));
    }
    let shape = file.shape().iter().map(|&length| length as usize).collect();
    let type_name = match file.dtype() {
        DType::Plain(type_name) => type_name.to_string(),
        other => return Err(invalid(format!("holds {other:?}, not numbers"))),
    };
    let values = match type_name.as_str() {
        REAL_TYPE => file.into_vec::<f64>().map(Values::Real),
        COMPLEX_TYPE => file.into_vec::<Complex64>().map(Values::Complex),
        other => {
            return Err(invalid(format!(
                "holds {other}; {REAL_TYPE} and {COMPLEX_TYPE} are read"
            )));
        }
    };
    Ok((shape, values.map_err(|error| invalid(error.to_string()))?))
}

/// The numbers of an axis, which are real and in one dimension.
fn get_axis_values(name: &str, array: (Vec<usize>, Values)) -> Result<Vec<f64>, Error> {
    match array {
        (shape, Values::Real(values)) if shape.len() == 1 => Ok(values),
        (shape, Values::Real(_)) => Err(Error::invalid_input(format!(
            "axis {name} has the shape {shape:?}; an axis has one dimension"
        ))),
        (_, Values::Complex(_)) => Err(Error::invalid_input(format!("axis {name} is complex"))),
    }
}

/// The variable of an array, whose shape its axes give.
fn get_variable(
    dataset: &Dataset,
    name: &str,
    description: VariableDescription,
    (shape, values): (Vec<usize>, Values),
) -> Result<Variable, Error> {
    let expected = get_shape(dataset, name, &description.axes)?;
    if shape != expected {
        return Err(Error::invalid_input(format!(
            "{name}.npy has the shape {shape:?}, but its axes {:?} have {expected:?}",
            description.axes
        )));
    }
    Ok(Variable {
        axes: description.axes,
        values,
        attributes: description.attributes,
    })
}

/// The bytes of a `.npy` file of `values` in `shape`.
// `T: AutoSerialize` is any type `npyz` knows how to write: here `f64` and `Complex64`.
fn encode_array<T: npyz::AutoSerialize>(shape: &[usize], values: &[T]) -> Result<Vec<u8>, Error> {
    let shape: Vec<u64> = shape.iter().map(|&length| length as u64).collect();
    let mut bytes = Vec::new();
    write_values(&mut bytes, &shape, values)
        .map_err(|error| Error::new(crate::dataset::ErrorKind::Io, error.to_string()))?;
    Ok(bytes)
}

/// Writes `values` as the bytes of a `.npy` file of `shape`.
// `T: AutoSerialize` is any type `npyz` knows how to write: here `f64` and `Complex64`.
fn write_values<T: npyz::AutoSerialize>(
    bytes: &mut Vec<u8>,
    shape: &[u64],
    values: &[T],
) -> io::Result<()> {
    let mut writer = npyz::WriteOptions::new()
        .default_dtype()
        .shape(shape)
        .writer(bytes)
        .begin_nd()?;
    writer.extend(values)?;
    writer.finish()
}

/// The text of `dataset.json` for `dataset`.
fn encode_description(dataset: &Dataset) -> Result<Vec<u8>, Error> {
    let text = serde_json::to_string_pretty(&get_description(dataset))
        .map_err(|error| Error::new(crate::dataset::ErrorKind::Io, error.to_string()))?;
    Ok((text + "\n").into_bytes())
}

/// What `dataset.json` says of `dataset`.
fn get_description(dataset: &Dataset) -> Description {
    Description {
        attributes: dataset.attributes.clone(),
        axes: (dataset.axes.iter())
            .map(|(name, axis)| {
                let attributes = axis.attributes.clone();
                (name.clone(), AxisDescription { attributes })
            })
            .collect(),
        variables: (dataset.variables.iter())
            .map(|(name, variable)| {
                let (axes, attributes) = (variable.axes.clone(), variable.attributes.clone());
                (name.clone(), VariableDescription { axes, attributes })
            })
            .collect(),
    }
}
