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

//! Datasets, models and least squares: the analysis a calibration node needs, knowing nothing of nodes,
//! instruments or rfqontrol.

pub mod dataset;
pub mod discriminant;
mod error;
pub mod least_squares;
pub mod models;

pub use dataset::{Attributes, Axis, Dataset, Values, Variable};
pub use error::{Error, ErrorKind};
pub use least_squares::{Fit, Fitted, Parameter};
