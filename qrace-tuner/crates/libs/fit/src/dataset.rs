// This code is part of rfqontrol-tuner.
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

//! A dataset: values over named axes, kept on disk as a `.npy` file for each axis and each variable, with a
//! `dataset.json` that names them.
//!
//! ```text
//! dataset/
//!   dataset.json         {"attributes": {...}, "axes": {"frequency": {...}}, "variables": {"q0": {"axes": ["frequency"], ...}}}
//!   frequency.npy        float64, one dimension
//!   q0.npy               complex128 or float64, one dimension per axis it is over, in C order
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use npyz::{DType, NpyFile, Order, WriterBuilder};
use num_complex::Complex64;
use serde::{Deserialize, Serialize};

use crate::{Error, ErrorKind};

/// The file that names a dataset's axes and variables, beside their `.npy` files.
pub const DESCRIPTION_FILE: &str = "dataset.json";
const REAL_TYPE: &str = "<f8";
const COMPLEX_TYPE: &str = "<c16";

/// Values a dataset, an axis or a variable is described by, such as the node that measured it.
pub type Attributes = BTreeMap<String, serde_json::Value>;

/// Measured values and the named axes they are over.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Dataset {
    pub attributes: Attributes,
    pub axes: BTreeMap<String, Axis>,
    pub variables: BTreeMap<String, Variable>,
}

/// What a sweep steps through.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Axis {
    pub values: Vec<f64>,
    pub attributes: Attributes,
}

/// What was measured, over the axes it names: its values are in C order, the last axis varying fastest.
#[derive(Debug, Clone, PartialEq)]
pub struct Variable {
    pub axes: Vec<String>,
    pub values: Values,
    pub attributes: Attributes,
}

/// A variable's numbers.
#[derive(Debug, Clone, PartialEq)]
pub enum Values {
    Real(Vec<f64>),
    Complex(Vec<Complex64>),
}

impl Values {
    /// How many numbers there are.
    pub fn len(&self) -> usize {
        match self {
            Self::Real(values) => values.len(),
            Self::Complex(values) => values.len(),
        }
    }

    /// Whether there are no numbers.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Reads the dataset in `folder`.
pub fn read(folder: &Path) -> Result<Dataset, Error> {
    let description = read_description(folder)?;
    let mut dataset = Dataset {
        attributes: description.attributes,
        ..Dataset::default()
    };
    // The axes first: each variable's shape is checked against them.
    for (name, axis) in description.axes {
        let axis = read_axis(folder, &name, axis)?;
        dataset.axes.insert(name, axis);
    }
    for (name, variable) in description.variables {
        let variable = read_variable(folder, &dataset, &name, variable)?;
        dataset.variables.insert(name, variable);
    }
    check(&dataset)?;
    Ok(dataset)
}

/// Writes `dataset` into `folder`, which is made if it does not exist. Files of the same names are replaced.
pub fn write(dataset: &Dataset, folder: &Path) -> Result<(), Error> {
    check(dataset)?;
    fs::create_dir_all(folder).map_err(|error| get_io_error(folder, error))?;
    write_axes(dataset, folder)?;
    write_variables(dataset, folder)?;
    write_description(dataset, folder)
}

/// Checks that each name is a plain file name used once, in any case, and that each variable has as many
/// values as its axes have points.
pub fn check(dataset: &Dataset) -> Result<(), Error> {
    let mut files = BTreeSet::new();
    for name in dataset.axes.keys().chain(dataset.variables.keys()) {
        check_name(name)?;
        // A disk may not tell `Y.npy` from `y.npy`.
        if !files.insert(name.to_lowercase()) {
            return Err(Error::invalid_input(format!(
                "{name} names the file of another axis or variable"
            )));
        }
    }
    for (name, variable) in &dataset.variables {
        let shape = get_shape(dataset, name, &variable.axes)?;
        let count: usize = shape.iter().product();
        if variable.values.len() != count {
            return Err(Error::invalid_input(format!(
                "{name} has {} values, but its axes {:?} have {count} points",
                variable.values.len(),
                variable.axes
            )));
        }
    }
    Ok(())
}

/// The values of the axis a variable is over, when it is over one.
// `'a`: the values returned are the dataset's own, borrowed, not a copy; they do not borrow from `variable`.
pub fn get_axis<'a>(dataset: &'a Dataset, variable: &Variable) -> Result<&'a [f64], Error> {
    let [axis] = variable.axes.as_slice() else {
        return Err(Error::invalid_input(format!(
            "a variable over one axis was expected, not over {:?}",
            variable.axes
        )));
    };
    match dataset.axes.get(axis) {
        Some(axis) => Ok(axis.values.as_slice()),
        None => Err(Error::invalid_input(format!(
            "{axis} is not an axis of the dataset"
        ))),
    }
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

/// Reads and parses the folder's `dataset.json`.
fn read_description(folder: &Path) -> Result<Description, Error> {
    let path = folder.join(DESCRIPTION_FILE);
    let text = fs::read_to_string(&path).map_err(|error| get_io_error(&path, error))?;
    serde_json::from_str(&text)
        .map_err(|error| Error::invalid_input(format!("{}: {error}", path.display())))
}

/// A name is a file name: letters, digits, `_`, `-` and `.`, not first.
fn check_name(name: &str) -> Result<(), Error> {
    let is_plain = name
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || "_-.".contains(character));
    if name.is_empty() || name.starts_with('.') || !is_plain {
        return Err(Error::invalid_input(format!(
            "{name:?} is not a name of an axis or a variable: use letters, digits, '_', '-' and '.', not first"
        )));
    }
    Ok(())
}

/// Reads an axis's `.npy` file, which holds real numbers in one dimension.
fn read_axis(folder: &Path, name: &str, description: AxisDescription) -> Result<Axis, Error> {
    check_name(name)?;
    let values = match read_array(folder, name)? {
        (shape, Values::Real(values)) if shape.len() == 1 => values,
        (shape, Values::Real(_)) => {
            return Err(Error::invalid_input(format!(
                "axis {name} has the shape {shape:?}; an axis has one dimension"
            )));
        }
        (_, Values::Complex(_)) => {
            return Err(Error::invalid_input(format!("axis {name} is complex")));
        }
    };
    let attributes = description.attributes;
    Ok(Axis { values, attributes })
}

/// Reads a variable's `.npy` file, whose shape its axes give.
fn read_variable(
    folder: &Path,
    dataset: &Dataset,
    name: &str,
    description: VariableDescription,
) -> Result<Variable, Error> {
    check_name(name)?;
    let (shape, values) = read_array(folder, name)?;
    let expected = get_shape(dataset, name, &description.axes)?;
    if shape != expected {
        return Err(Error::invalid_input(format!(
            "{name}.npy has the shape {shape:?}, but its axes {:?} have {expected:?}",
            description.axes
        )));
    }
    let (axes, attributes) = (description.axes, description.attributes);
    Ok(Variable {
        axes,
        values,
        attributes,
    })
}

/// Reads the shape and the numbers of `name.npy`.
fn read_array(folder: &Path, name: &str) -> Result<(Vec<usize>, Values), Error> {
    let path = folder.join(format!("{name}.npy"));
    let bytes = fs::read(&path).map_err(|error| get_io_error(&path, error))?;
    let invalid = |message: String| Error::invalid_input(format!("{}: {message}", path.display()));
    let file = NpyFile::new(bytes.as_slice()).map_err(|error| invalid(error.to_string()))?;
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

/// How many points each of the `axes` of the variable `name` has.
fn get_shape(dataset: &Dataset, name: &str, axes: &[String]) -> Result<Vec<usize>, Error> {
    let mut shape = Vec::new();
    for axis in axes {
        let Some(found) = dataset.axes.get(axis) else {
            return Err(Error::invalid_input(format!(
                "{name} is over {axis}, which is not an axis"
            )));
        };
        shape.push(found.values.len());
    }
    Ok(shape)
}

/// Writes each axis's `.npy` file.
fn write_axes(dataset: &Dataset, folder: &Path) -> Result<(), Error> {
    for (name, axis) in &dataset.axes {
        let values = Values::Real(axis.values.clone());
        write_array(folder, name, &[axis.values.len()], &values)?;
    }
    Ok(())
}

/// Writes each variable's `.npy` file.
fn write_variables(dataset: &Dataset, folder: &Path) -> Result<(), Error> {
    for (name, variable) in &dataset.variables {
        let shape = get_shape(dataset, name, &variable.axes)?;
        write_array(folder, name, &shape, &variable.values)?;
    }
    Ok(())
}

/// Writes `values` of `shape` to `name.npy`.
fn write_array(folder: &Path, name: &str, shape: &[usize], values: &Values) -> Result<(), Error> {
    let path = folder.join(format!("{name}.npy"));
    let shape: Vec<u64> = shape.iter().map(|&length| length as u64).collect();
    let mut bytes = Vec::new();
    let encoded = match values {
        Values::Real(values) => write_values(&mut bytes, &shape, values),
        Values::Complex(values) => write_values(&mut bytes, &shape, values),
    };
    encoded.map_err(|error| get_io_error(&path, error))?;
    fs::write(&path, bytes).map_err(|error| get_io_error(&path, error))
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

/// Writes the folder's `dataset.json`.
fn write_description(dataset: &Dataset, folder: &Path) -> Result<(), Error> {
    let description = get_description(dataset);
    let text = serde_json::to_string_pretty(&description)
        .map_err(|error| Error::new(ErrorKind::Io, error.to_string()))?;
    let path = folder.join(DESCRIPTION_FILE);
    fs::write(&path, text + "\n").map_err(|error| get_io_error(&path, error))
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

/// An error of reading or writing `path`.
fn get_io_error(path: &Path, error: io::Error) -> Error {
    Error::new(ErrorKind::Io, format!("{}: {error}", path.display()))
}
