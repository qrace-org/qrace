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

//! The enumerations of the wrapper: what a name stood for, as strings, is a value of a type.

use pyo3::prelude::*;
use rfqontrol::ErrorKind as RustErrorKind;
use rfqontrol::qblox::ModuleParameter as RustModuleParameter;
use rfqontrol::spirack::{ModuleType as RustModuleType, Span as RustSpan};

/// What kind of failure an `RfqontrolError` is.
#[pyclass(
    name = "ErrorKind",
    module = "rfqontrol",
    eq,
    eq_int,
    frozen,
    hash,
    from_py_object
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ErrorKind {
    #[pyo3(name = "CONNECTION")]
    Connection,
    #[pyo3(name = "TIMEOUT")]
    Timeout,
    #[pyo3(name = "PROTOCOL")]
    Protocol,
    #[pyo3(name = "INSTRUMENT")]
    Instrument,
    #[pyo3(name = "UNSUPPORTED")]
    Unsupported,
    #[pyo3(name = "INVALID_INPUT")]
    InvalidInput,
    #[pyo3(name = "STOPPED")]
    Stopped,
    #[pyo3(name = "INTERNAL")]
    Internal,
}

impl From<RustErrorKind> for ErrorKind {
    fn from(kind: RustErrorKind) -> Self {
        match kind {
            RustErrorKind::Connection => Self::Connection,
            RustErrorKind::Timeout => Self::Timeout,
            RustErrorKind::Protocol => Self::Protocol,
            RustErrorKind::Instrument => Self::Instrument,
            RustErrorKind::Unsupported => Self::Unsupported,
            RustErrorKind::InvalidInput => Self::InvalidInput,
            RustErrorKind::Stopped => Self::Stopped,
            _ => Self::Internal,
        }
    }
}

/// The kind of a module in an SPI rack.
#[pyclass(
    name = "SpiModuleType",
    module = "rfqontrol.spirack",
    eq,
    eq_int,
    frozen,
    hash,
    from_py_object
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ModuleType {
    /// Four current sources.
    #[pyo3(name = "S4G")]
    S4g,
    /// Sixteen voltage sources.
    #[pyo3(name = "D5A")]
    D5a,
}

impl From<ModuleType> for RustModuleType {
    fn from(module_type: ModuleType) -> Self {
        match module_type {
            ModuleType::S4g => Self::S4g,
            ModuleType::D5a => Self::D5a,
        }
    }
}

impl From<RustModuleType> for ModuleType {
    fn from(module_type: RustModuleType) -> Self {
        match module_type {
            RustModuleType::S4g => Self::S4g,
            RustModuleType::D5a => Self::D5a,
        }
    }
}

/// The range of a DAC of an SPI rack.
#[pyclass(
    name = "Span",
    module = "rfqontrol.spirack",
    eq,
    eq_int,
    frozen,
    hash,
    from_py_object
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Span {
    /// Of an S4g: 0 to 50 mA.
    #[pyo3(name = "RANGE_MAX_UNI")]
    RangeMaxUni,
    /// Of an S4g: -50 to 50 mA.
    #[pyo3(name = "RANGE_MAX_BI")]
    RangeMaxBi,
    /// Of an S4g: -25 to 25 mA.
    #[pyo3(name = "RANGE_MIN_BI")]
    RangeMinBi,
    /// Of a D5a: 0 to 4 V.
    #[pyo3(name = "RANGE_4V_UNI")]
    Range4VUni,
    /// Of a D5a: -4 to 4 V.
    #[pyo3(name = "RANGE_4V_BI")]
    Range4VBi,
    /// Of a D5a: 0 to 8 V.
    #[pyo3(name = "RANGE_8V_UNI")]
    Range8VUni,
    /// Of a D5a: -8 to 8 V.
    #[pyo3(name = "RANGE_8V_BI")]
    Range8VBi,
    /// Of a D5a: -2 to 2 V.
    #[pyo3(name = "RANGE_2V_BI")]
    Range2VBi,
}

impl From<Span> for RustSpan {
    fn from(span: Span) -> Self {
        match span {
            Span::RangeMaxUni => Self::RangeMaxUni,
            Span::RangeMaxBi => Self::RangeMaxBi,
            Span::RangeMinBi => Self::RangeMinBi,
            Span::Range4VUni => Self::Range4VUni,
            Span::Range4VBi => Self::Range4VBi,
            Span::Range8VUni => Self::Range8VUni,
            Span::Range8VBi => Self::Range8VBi,
            Span::Range2VBi => Self::Range2VBi,
        }
    }
}

impl From<RustSpan> for Span {
    fn from(span: RustSpan) -> Self {
        match span {
            RustSpan::RangeMaxUni => Self::RangeMaxUni,
            RustSpan::RangeMaxBi => Self::RangeMaxBi,
            RustSpan::RangeMinBi => Self::RangeMinBi,
            RustSpan::Range4VUni => Self::Range4VUni,
            RustSpan::Range4VBi => Self::Range4VBi,
            RustSpan::Range8VUni => Self::Range8VUni,
            RustSpan::Range8VBi => Self::Range8VBi,
            RustSpan::Range2VBi => Self::Range2VBi,
        }
    }
}

/// A setting of a module of a cluster that is one number.
#[pyclass(
    name = "ModuleParameter",
    module = "rfqontrol.qblox",
    eq,
    eq_int,
    frozen,
    hash,
    from_py_object
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ModuleParameter {
    /// Decibels, a whole even number. RF modules only.
    #[pyo3(name = "OUTPUT_ATTENUATION")]
    OutputAttenuation,
    /// Decibels, a whole even number. RF readout modules only.
    #[pyo3(name = "INPUT_ATTENUATION")]
    InputAttenuation,
    /// Decibels, a whole number. Baseband readout modules only.
    #[pyo3(name = "INPUT_GAIN")]
    InputGain,
    /// Volts, on a baseband module's output.
    #[pyo3(name = "DAC_OFFSET")]
    DacOffset,
    /// Millivolts, on one path of an RF module's output.
    #[pyo3(name = "OUTPUT_AMPLIFIER_OFFSET")]
    OutputAmplifierOffset,
    /// Volts, on a readout module's input.
    #[pyo3(name = "INPUT_OFFSET")]
    InputOffset,
    /// Hertz, a whole number. RF modules only.
    #[pyo3(name = "LO_FREQUENCY")]
    LoFrequency,
    /// 1 if the local oscillator is on, else 0. RF modules only.
    #[pyo3(name = "LO_ENABLED")]
    LoEnabled,
}

impl ModuleParameter {
    /// The parameter of the output, the input or the oscillator with an index.
    pub(crate) fn at(self, index: u32) -> RustModuleParameter {
        match self {
            Self::OutputAttenuation => RustModuleParameter::OutputAttenuation(index),
            Self::InputAttenuation => RustModuleParameter::InputAttenuation(index),
            Self::InputGain => RustModuleParameter::InputGain(index),
            Self::DacOffset => RustModuleParameter::DacOffset(index),
            Self::OutputAmplifierOffset => RustModuleParameter::OutputAmplifierOffset(index),
            Self::InputOffset => RustModuleParameter::InputOffset(index),
            Self::LoFrequency => RustModuleParameter::LoFrequency(index),
            Self::LoEnabled => RustModuleParameter::LoEnabled(index),
        }
    }
}

/// How a DAC ramps to a new value: in steps of at most `max_step` amperes or volts, at `rate`
/// of them a second.
#[pyclass(
    name = "Ramp",
    module = "rfqontrol.spirack",
    eq,
    frozen,
    get_all,
    hash,
    from_py_object
)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct Ramp {
    pub(crate) rate: f64,
    pub(crate) max_step: f64,
}

impl PartialEq for Ramp {
    fn eq(&self, other: &Self) -> bool {
        self.rate == other.rate && self.max_step == other.max_step
    }
}

impl std::hash::Hash for Ramp {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.rate.to_bits().hash(state);
        self.max_step.to_bits().hash(state);
    }
}

#[pymethods]
impl Ramp {
    #[new]
    #[pyo3(signature = (rate, max_step))]
    fn new(rate: f64, max_step: f64) -> Self {
        Self { rate, max_step }
    }

    fn __repr__(&self) -> String {
        format!("Ramp(rate={}, max_step={})", self.rate, self.max_step)
    }
}
