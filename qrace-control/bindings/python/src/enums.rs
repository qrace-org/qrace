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

//! The enumerations of the wrapper: `enum.Enum` classes made from the variants of Rust's enums,
//! when they are first used.

use std::hash::{DefaultHasher, Hash};

use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyString, PyType};
use qrace_control::ErrorKind as RustErrorKind;
use qrace_control::qblox::{
    AcquisitionProtocol, BinMode, ModuleParameter as RustModuleParameter, SequencerStates,
    SequencerStatuses,
};
use qrace_control::schedule::OutputType;
use qrace_control::schedule::device::SchedulingStrategy;
use qrace_control::schedule::{
    Interpolation, LoopStrategy, ReferencePoint, TimeRef, TimeSource, TriggerCondition,
    TriggerOperator,
};
use qrace_control::spirack::{ModuleType as SpiModuleType, Span};
use qrace_control_emulator::qblox::ModuleType as ClusterModuleType;
use qrace_twin::PhaseDirection;
use serde::Serialize;

use crate::record::{Field, Place};

/// A Rust enum that is an `enum.Enum` in Python. A trait, which `py_enum!` below implements
/// for each such enum.
pub(crate) trait PyEnum: Copy + PartialEq + 'static {
    const NAME: &'static str;
    const MODULE: &'static str;
    const DOC: &'static str;
    /// The name of each member in Python, and its variant.
    const MEMBERS: &'static [(&'static str, Self)];

    /// The `value` of the member of a name.
    fn get_value(self, name: &str) -> String;

    fn get_cell() -> &'static PyOnceLock<Py<PyType>>;
}

/// The Python class of an enum.
pub(crate) fn get_class<T: PyEnum>(py: Python<'_>) -> PyResult<&Bound<'_, PyType>> {
    // Made once, so that every call gives the same class.
    let class = T::get_cell().get_or_try_init(py, || make_class::<T>(py))?;
    Ok(class.bind(py))
}

/// Makes the `enum.Enum` of an enum. `Py` is the form of a class that can be kept after the
/// interpreter lock is let go of.
fn make_class<T: PyEnum>(py: Python<'_>) -> PyResult<Py<PyType>> {
    let members: Vec<(&str, String)> = (T::MEMBERS.iter())
        .map(|(name, variant)| (*name, variant.get_value(name)))
        .collect();
    let options = PyDict::new(py);
    options.set_item("module", T::MODULE)?;
    options.set_item("qualname", T::NAME)?;
    let enum_class = py.import("enum")?.getattr("Enum")?;
    let class = enum_class.call((T::NAME, members), Some(&options))?;
    let doc: Vec<&str> = T::DOC.lines().map(str::trim).collect();
    class.setattr("__doc__", doc.join("\n").trim())?;
    Ok(class.cast_into::<PyType>()?.unbind())
}

/// The name of a variant's member.
fn get_name<T: PyEnum>(variant: T) -> &'static str {
    for (name, member) in T::MEMBERS {
        if *member == variant {
            return name;
        }
    }
    ""
}

/// The value of a variant that serde names.
fn get_serde_value<T: Serialize>(variant: T, _name: &str) -> String {
    match serde_json::to_value(variant) {
        Ok(serde_json::Value::String(value)) => value,
        _ => String::new(),
    }
}

fn get_lowercase_value<T>(_variant: T, name: &str) -> String {
    name.to_ascii_lowercase()
}

pub(crate) fn extract_member<T: PyEnum>(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<T> {
    let class = get_class::<T>(value.py())?;
    if value.is_instance(class)? {
        let name: String = value.getattr("name")?.extract()?;
        if let Some((_, variant)) = T::MEMBERS.iter().find(|(member, _)| *member == name) {
            return Ok(*variant);
        }
    }
    // A document names a member by its value.
    if place.is_read()
        && let Ok(text) = value.cast::<PyString>()
    {
        return find_by_value(text.to_str()?, place);
    }
    Err(place.get_type_err(T::NAME, value))
}

/// The variant whose member has a value.
fn find_by_value<T: PyEnum>(text: &str, place: &Place) -> PyResult<T> {
    for (name, variant) in T::MEMBERS {
        if variant.get_value(name) == text {
            return Ok(*variant);
        }
    }
    let values: Vec<String> = (T::MEMBERS.iter())
        .map(|(name, variant)| format!("'{}'", variant.get_value(name)))
        .collect();
    Err(place.get_value_err(&format!(
        "is '{text}', and must be one of {}",
        values.join(", ")
    )))
}

pub(crate) fn to_member<T: PyEnum>(py: Python<'_>, variant: T) -> PyResult<Bound<'_, PyAny>> {
    get_class::<T>(py)?.getattr(get_name(variant))
}

/// Makes a Rust enum an `enum.Enum` of Python: its members by the names given, which cover every
/// variant, with the values `value` gives.
macro_rules! py_enum {
    (
        $(#[doc = $doc:literal])*
        $rust:ident as $name:literal in $module:literal, value = $value:path,
        { $($variant:ident = $member:literal),* $(,)? }
    ) => {
        impl PyEnum for $rust {
            const NAME: &'static str = $name;
            const MODULE: &'static str = $module;
            const DOC: &'static str = concat!($($doc, "\n"),*);
            const MEMBERS: &'static [(&'static str, Self)] = &[$(($member, $rust::$variant)),*];

            fn get_value(self, name: &str) -> String {
                // A variant that is not a member fails to compile here.
                match self {
                    $($rust::$variant => {})*
                }
                $value(self, name)
            }

            fn get_cell() -> &'static PyOnceLock<Py<PyType>> {
                static CELL: PyOnceLock<Py<PyType>> = PyOnceLock::new();
                &CELL
            }
        }

        impl Field for $rust {
            fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
                extract_member(value, place)
            }

            fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
                to_member(py, *self)
            }

            fn to_plain<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
                Ok(PyString::new(py, &self.get_value(get_name(*self))).into_any())
            }

            fn is_same(&self, other: &Self) -> bool {
                self == other
            }

            fn hash_into(&self, state: &mut DefaultHasher) {
                get_name(*self).hash(state);
            }
        }
    };
}

/// What kind of failure an `ControlError` is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ErrorKind {
    Connection,
    Timeout,
    Protocol,
    Instrument,
    Unsupported,
    InvalidInput,
    Stopped,
    /// A kind Rust has that this wrapper does not know.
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

py_enum! {
    /// What kind of failure an `ControlError` is.
    ErrorKind as "ErrorKind" in "qrace.control", value = get_lowercase_value, {
        Connection = "CONNECTION",
        Timeout = "TIMEOUT",
        Protocol = "PROTOCOL",
        Instrument = "INSTRUMENT",
        Unsupported = "UNSUPPORTED",
        InvalidInput = "INVALID_INPUT",
        Stopped = "STOPPED",
        Internal = "INTERNAL",
    }
}

/// A setting of a module of a cluster that is one number: Rust's, without the index of the
/// output, the input or the oscillator, which is given apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ModuleParameter {
    OutputAttenuation,
    InputAttenuation,
    InputGain,
    DacOffset,
    OutputAmplifierOffset,
    InputOffset,
    LoFrequency,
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

py_enum! {
    /// A setting of a module of a cluster that is one number.
    ModuleParameter as "ModuleParameter" in "qrace.control.qblox", value = get_lowercase_value, {
        OutputAttenuation = "OUTPUT_ATTENUATION",
        InputAttenuation = "INPUT_ATTENUATION",
        InputGain = "INPUT_GAIN",
        DacOffset = "DAC_OFFSET",
        OutputAmplifierOffset = "OUTPUT_AMPLIFIER_OFFSET",
        InputOffset = "INPUT_OFFSET",
        LoFrequency = "LO_FREQUENCY",
        LoEnabled = "LO_ENABLED",
    }
}

fn get_spi_module_value(variant: SpiModuleType, _name: &str) -> String {
    variant.get_name().to_owned()
}

py_enum! {
    /// The kind of a module in an SPI rack.
    SpiModuleType as "SpiModuleType" in "qrace.control.spirack", value = get_spi_module_value, {
        S4g = "S4G",
        D5a = "D5A",
    }
}

fn get_span_value(variant: Span, _name: &str) -> String {
    variant.get_name().to_owned()
}

py_enum! {
    /// The range of a DAC of an SPI rack.
    Span as "Span" in "qrace.control.spirack", value = get_span_value, {
        RangeMaxUni = "RANGE_MAX_UNI",
        RangeMaxBi = "RANGE_MAX_BI",
        RangeMinBi = "RANGE_MIN_BI",
        Range4VUni = "RANGE_4V_UNI",
        Range4VBi = "RANGE_4V_BI",
        Range8VUni = "RANGE_8V_UNI",
        Range8VBi = "RANGE_8V_BI",
        Range2VBi = "RANGE_2V_BI",
    }
}

py_enum! {
    /// Where a drive's carrier goes by a positive phase shift.
    PhaseDirection as "PhaseDirection" in "qrace.twin", value = get_serde_value, {
        Ahead = "AHEAD",
        Behind = "BEHIND",
    }
}

/// The name the twin reads a module type by, such as `qcm-rf`.
fn get_cluster_module_value(_variant: ClusterModuleType, name: &str) -> String {
    name.to_ascii_lowercase().replace('_', "-")
}

py_enum! {
    /// The type of a module of a cluster.
    ClusterModuleType as "ModuleType" in "qrace.twin", value = get_cluster_module_value, {
        Qcm = "QCM",
        QcmRf = "QCM_RF",
        Qrm = "QRM",
        QrmRf = "QRM_RF",
        Qtm = "QTM",
    }
}

py_enum! {
    /// How bad a sequencer's flags are.
    SequencerStatuses as "SequencerStatuses" in "qrace.control.qblox", value = get_serde_value, {
        Okay = "OKAY",
        Warning = "WARNING",
        Error = "ERROR",
    }
}

py_enum! {
    /// Where a sequencer is in a run.
    SequencerStates as "SequencerState" in "qrace.control.qblox", value = get_serde_value, {
        Idle = "IDLE",
        Armed = "ARMED",
        Running = "RUNNING",
        Q1Stopped = "Q1_STOPPED",
        Stopped = "STOPPED",
    }
}

py_enum! {
    /// What an acquisition measures, as qblox-scheduler names it.
    AcquisitionProtocol as "AcquisitionProtocol" in "qrace.control.qblox", value = get_serde_value, {
        SsbIntegrationComplex = "SSB_INTEGRATION_COMPLEX",
        NumericalSeparatedWeightedIntegration = "NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION",
        ThresholdedIqIntegration = "THRESHOLDED_IQ_INTEGRATION",
        Trace = "TRACE",
        TriggerCount = "TRIGGER_COUNT",
        ThresholdedTriggerCount = "THRESHOLDED_TRIGGER_COUNT",
        Timetag = "TIMETAG",
        TimetagTrace = "TIMETAG_TRACE",
    }
}

py_enum! {
    /// What repeating the schedule does to an acquisition.
    BinMode as "BinMode" in "qrace.control.qblox", value = get_serde_value, {
        Average = "AVERAGE",
        Append = "APPEND",
        Distribution = "DISTRIBUTION",
    }
}

py_enum! {
    /// The type an `output` of a program is declared with, or the type of its elements. An
    /// angle is in radians.
    OutputType as "OutputType" in "qrace.control", value = get_serde_value, {
        Bool = "BOOL",
        Int = "INT",
        Uint = "UINT",
        Float = "FLOAT",
        Angle = "ANGLE",
        Bit = "BIT",
    }
}

py_enum! {
    /// How a device places the operations of a schedule in time.
    SchedulingStrategy as "SchedulingStrategy" in "qrace.control", value = get_serde_value, {
        Asap = "ASAP",
        Alap = "ALAP",
    }
}

py_enum! {
    /// A point of an operation that another is placed against.
    ReferencePoint as "ReferencePoint" in "qrace.control", value = get_serde_value, {
        Start = "START",
        Center = "CENTER",
        End = "END",
    }
}

py_enum! {
    /// How a loop is run. What is acquired is the same either way: each pass has its own.
    LoopStrategy as "LoopStrategy" in "qrace.control.operations", value = get_serde_value, {
        Realtime = "REALTIME",
        Unrolled = "UNROLLED",
    }
}

py_enum! {
    /// Which of the measurements a `ConditionalOperation` is on came to 1 for it to be done.
    TriggerOperator as "TriggerOperator" in "qrace.control.operations", value = get_serde_value, {
        Or = "OR",
        Nor = "NOR",
        And = "AND",
        Nand = "NAND",
        Xor = "XOR",
        Xnor = "XNOR",
    }
}

py_enum! {
    /// The counts of triggers that a thresholded count is 1 for.
    TriggerCondition as "TriggerCondition" in "qrace.control.operations", value = get_serde_value, {
        LessThan = "LESS_THAN",
        GreaterThanEqualTo = "GREATER_THAN_EQUAL_TO",
    }
}

py_enum! {
    /// The trigger of a window whose time a time tag is.
    TimeSource as "TimeSource" in "qrace.control.operations", value = get_serde_value, {
        First = "FIRST",
        Second = "SECOND",
        Last = "LAST",
    }
}

py_enum! {
    /// What the time of a time tag is counted from.
    TimeRef as "TimeRef" in "qrace.control.operations", value = get_serde_value, {
        Start = "START",
        End = "END",
        First = "FIRST",
        Timestamp = "TIMESTAMP",
        Port = "PORT",
    }
}

py_enum! {
    /// How a numerical pulse's samples become samples on the instrument's time grid.
    Interpolation as "Interpolation" in "qrace.control.operations", value = get_serde_value, {
        Linear = "LINEAR",
        Nearest = "NEAREST",
        Zero = "ZERO",
        Slinear = "SLINEAR",
        Quadratic = "QUADRATIC",
        Cubic = "CUBIC",
    }
}

/// Adds every enum to the module, by its Python name.
pub(crate) fn add_enums(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    module.add("ErrorKind", get_class::<ErrorKind>(py)?)?;
    module.add("ModuleParameter", get_class::<ModuleParameter>(py)?)?;
    module.add("SpiModuleType", get_class::<SpiModuleType>(py)?)?;
    module.add("Span", get_class::<Span>(py)?)?;
    module.add("PhaseDirection", get_class::<PhaseDirection>(py)?)?;
    module.add("ModuleType", get_class::<ClusterModuleType>(py)?)?;
    module.add("SequencerStatuses", get_class::<SequencerStatuses>(py)?)?;
    module.add("SequencerState", get_class::<SequencerStates>(py)?)?;
    module.add("AcquisitionProtocol", get_class::<AcquisitionProtocol>(py)?)?;
    module.add("BinMode", get_class::<BinMode>(py)?)?;
    module.add("OutputType", get_class::<OutputType>(py)?)?;
    module.add("SchedulingStrategy", get_class::<SchedulingStrategy>(py)?)?;
    module.add("ReferencePoint", get_class::<ReferencePoint>(py)?)?;
    module.add("LoopStrategy", get_class::<LoopStrategy>(py)?)?;
    module.add("TriggerOperator", get_class::<TriggerOperator>(py)?)?;
    module.add("TriggerCondition", get_class::<TriggerCondition>(py)?)?;
    module.add("TimeSource", get_class::<TimeSource>(py)?)?;
    module.add("TimeRef", get_class::<TimeRef>(py)?)?;
    module.add("Interpolation", get_class::<Interpolation>(py)?)?;
    Ok(())
}
