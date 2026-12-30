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

//! How the bits of a circuit are measured, and what a backend sends of each.

use qrace_control_error::{Error, ErrorKind, Result};

/// How far a backend works out what it measures, as Qiskit names and numbers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MeasLevel {
    /// The signal itself, a complex number for each nanosecond of the readout.
    Raw = 0,
    /// The signal of a readout as one point in the IQ plane.
    Kerneled = 1,
    /// Whether each point is a 0 or a 1.
    #[default]
    Classified = 2,
}

/// Whether a backend sends each shot or their mean.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeasReturnType {
    /// Each shot.
    Single,
    /// The mean of the shots.
    Average,
}

impl MeasLevel {
    /// The level of a number: 0, 1 or 2.
    pub fn from_number(number: u64) -> Result<Self> {
        match number {
            0 => Ok(Self::Raw),
            1 => Ok(Self::Kerneled),
            2 => Ok(Self::Classified),
            _ => Err(Error::new(
                ErrorKind::InvalidInput,
                format!("a measurement level is 0, 1 or 2, and not {number}"),
            )),
        }
    }

    /// What is sent of each measurement unless something else is asked for: a trace is only ever
    /// recorded as the mean of the shots.
    pub(crate) fn get_default_return(self) -> MeasReturnType {
        match self {
            Self::Raw => MeasReturnType::Average,
            Self::Kerneled | Self::Classified => MeasReturnType::Single,
        }
    }
}

impl MeasReturnType {
    /// Its name in a job: `single` or `avg`.
    pub fn get_name(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Average => "avg",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        [Self::Single, Self::Average]
            .into_iter()
            .find(|found| found.get_name() == name)
    }
}
