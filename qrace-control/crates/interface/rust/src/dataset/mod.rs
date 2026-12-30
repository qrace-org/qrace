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

//! A dataset: values over named axes, kept as a `.npy` file for each axis and each variable, with a `dataset.json`
//! that names them. They are the files of a folder, or of one `.npz` file, which is a zip archive of them.
//!
//! ```text
//! dataset.json         {"attributes": {...}, "axes": {"frequency": {...}}, "variables": {"q0": {"axes": ["frequency"], ...}}}
//! frequency.npy        float64, one dimension
//! q0.npy               complex128 or float64, one dimension per axis it is over, in C order
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use num_complex::Complex64;

mod archive;
mod error;
mod files;

pub use error::{Error, ErrorKind};

/// The file that names a dataset's axes and variables, beside their `.npy` files.
pub const DESCRIPTION_FILE: &str = "dataset.json";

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
    files::decode(folder, |name| {
        let path = folder.join(name);
        fs::read(&path).map_err(|error| Error::from_io(&path, error))
    })
}

/// Writes `dataset` into `folder`, which is made if it does not exist. Files of the same names are replaced.
pub fn write(dataset: &Dataset, folder: &Path) -> Result<(), Error> {
    let files = files::encode(dataset)?;
    fs::create_dir_all(folder).map_err(|error| Error::from_io(folder, error))?;
    for (name, bytes) in files {
        let path = folder.join(name);
        fs::write(&path, bytes).map_err(|error| Error::from_io(&path, error))?;
    }
    Ok(())
}

/// Reads the dataset in one `.npz` file.
pub fn read_npz(path: &Path) -> Result<Dataset, Error> {
    let bytes = fs::read(path).map_err(|error| Error::from_io(path, error))?;
    archive::unpack(&bytes, path)
}

/// Writes `dataset` into one `.npz` file, in place of what is there.
pub fn write_npz(dataset: &Dataset, path: &Path) -> Result<(), Error> {
    let bytes = to_npz(dataset)?;
    fs::write(path, bytes).map_err(|error| Error::from_io(path, error))
}

/// The dataset in the bytes of a `.npz` file, such as one that was sent.
pub fn from_npz(bytes: &[u8]) -> Result<Dataset, Error> {
    archive::unpack(bytes, Path::new(""))
}

/// The bytes of the `.npz` file of `dataset`.
pub fn to_npz(dataset: &Dataset) -> Result<Vec<u8>, Error> {
    archive::pack(&files::encode(dataset)?)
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
