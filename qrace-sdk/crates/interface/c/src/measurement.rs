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

use qrace_sdk::{MeasLevel, MeasReturnType};

/// How far a backend works out what it measures, as Qiskit names and numbers it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceMeasLevel {
    /// The signal itself, a complex number for each nanosecond of the readout.
    QRACE_MEAS_RAW = 0,
    /// The signal of a readout as one point in the IQ plane.
    QRACE_MEAS_KERNELED = 1,
    /// Whether each point is a 0 or a 1.
    QRACE_MEAS_CLASSIFIED = 2,
}

/// Whether a backend sends each shot or their mean.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceMeasReturnType {
    /// Each shot.
    QRACE_MEAS_SINGLE = 0,
    /// The mean of the shots.
    QRACE_MEAS_AVERAGE = 1,
}

impl From<QraceMeasLevel> for MeasLevel {
    fn from(level: QraceMeasLevel) -> Self {
        match level {
            QraceMeasLevel::QRACE_MEAS_RAW => Self::Raw,
            QraceMeasLevel::QRACE_MEAS_KERNELED => Self::Kerneled,
            QraceMeasLevel::QRACE_MEAS_CLASSIFIED => Self::Classified,
        }
    }
}

impl From<MeasLevel> for QraceMeasLevel {
    fn from(level: MeasLevel) -> Self {
        match level {
            MeasLevel::Raw => Self::QRACE_MEAS_RAW,
            MeasLevel::Kerneled => Self::QRACE_MEAS_KERNELED,
            MeasLevel::Classified => Self::QRACE_MEAS_CLASSIFIED,
        }
    }
}

impl From<QraceMeasReturnType> for MeasReturnType {
    fn from(meas_return: QraceMeasReturnType) -> Self {
        match meas_return {
            QraceMeasReturnType::QRACE_MEAS_SINGLE => Self::Single,
            QraceMeasReturnType::QRACE_MEAS_AVERAGE => Self::Average,
        }
    }
}

impl From<MeasReturnType> for QraceMeasReturnType {
    fn from(meas_return: MeasReturnType) -> Self {
        match meas_return {
            MeasReturnType::Single => Self::QRACE_MEAS_SINGLE,
            MeasReturnType::Average => Self::QRACE_MEAS_AVERAGE,
        }
    }
}
