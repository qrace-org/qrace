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

//! The operations of a schedule, each a frozen class made by keyword, and the builder that places
//! them in a schedule.
//!
//! An operation is checked by Rust when it is made ([`Operation::check`]), and a schedule when it
//! is built ([`RustSchedule::check`]): a value Rust refuses is an `RfqontrolError` of the kind
//! `INVALID_INPUT`, and a value of the wrong Python type, or a keyword an operation does not have,
//! a `TypeError`.

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash};

use pyo3::prelude::*;
use pyo3::types::PyMapping;
use pythonize::{depythonize, pythonize};
use rfqontrol::schedule::{
    BASEBAND_CLOCK, Complex64, ConditionalOperation as RustConditional, DIGITAL_CLOCK,
    DeferredOperation, DeviceOverrides, GateOperation, Interpolation, LoopOperation as RustLoop,
    LoopStrategy, Operation, PulseOperation, QubitGate, QubitsGate, ReferencePoint, Schedulable,
    Schedule as RustSchedule, TimeRef, TimeSource, TimingConstraint as RustTimingConstraint,
    TriggerCondition, TriggerOperator, TwoQubitGate,
};

use crate::documents::Schedule;
use crate::error::{get_invalid_input_err, to_py_err};
use crate::record::{Field, Place, get_argument, get_optional_argument, record};

/// Refuses an operation Rust refuses.
fn check_operation(operation: &Operation) -> PyResult<()> {
    (operation.check()).map_err(|fault| get_invalid_input_err(&format!("the operation {fault}")))
}

// A macro writes code from a pattern when the crate is compiled: here, a class for each operation.

/// Makes the frozen class of an operation: a struct of its fields, which is the operation's,
/// and the class that holds it. The struct's fields are those of the Rust operation, and so are
/// the keywords of the class.
macro_rules! operation {
    // An operation that is a struct, or a variant of an enum with fields.
    (
        $(#[$attribute:meta])*
        $class:ident($fields:ident) = $outer:ident($($path:ident)::+ {
            $($field:ident: $type:ty $(= $default:expr)?),* $(,)?
        })
    ) => {
        operation!(@make $(#[$attribute])* $class($fields) { $($field: $type $(= $default)?),* }
            to |fields| Operation::$outer($($path)::+ { $($field: fields.$field.clone()),* }),
            from |operation| match operation {
                Operation::$outer($($path)::+ { $($field),* }) => {
                    Some($fields { $($field: $field.clone()),* })
                }
                _ => None,
            });
    };
    // A gate whose variant holds the struct of its fields.
    (
        $(#[$attribute:meta])*
        $class:ident($fields:ident) = Gate($variant:ident($inner:ident {
            $($field:ident: $type:ty $(= $default:expr)?),* $(,)?
        }))
    ) => {
        operation!(@make $(#[$attribute])* $class($fields) { $($field: $type $(= $default)?),* }
            to |fields| Operation::Gate(GateOperation::$variant($inner {
                $($field: fields.$field.clone()),*
            })),
            from |operation| match operation {
                Operation::Gate(GateOperation::$variant($inner { $($field),* })) => {
                    Some($fields { $($field: $field.clone()),* })
                }
                _ => None,
            });
    };
    (
        @make $(#[$attribute:meta])* $class:ident($fields:ident) {
            $($field:ident: $type:ty $(= $default:expr)?),*
        }
        to |$self_:ident| $to:expr,
        from |$operation:ident| $from:expr
    ) => {
        #[derive(Clone)]
        pub(crate) struct $fields {
            $(pub(crate) $field: $type,)*
        }

        // A class with no fields reads none.
        #[allow(unused_variables)]
        impl $fields {
            pub(crate) fn to_operation(&self) -> Operation {
                let $self_ = self;
                $to
            }

            pub(crate) fn from_operation($operation: &Operation) -> Option<Self> {
                $from
            }
        }

        record! {
            $(#[$attribute])*
            $class($fields) in "rfqontrol.operations" {
                $($field $(= $default)?),*
            }
            check |value| check_operation(&value.to_operation());
        }
    };
}

fn baseband() -> String {
    BASEBAND_CLOCK.to_owned()
}

fn digital() -> String {
    DIGITAL_CLOCK.to_owned()
}

fn no_overrides() -> DeviceOverrides {
    DeviceOverrides::new()
}

operation! {
    /// Nothing, for `duration` seconds.
    IdlePulse(IdlePulseFields) = Pulse(PulseOperation::IdlePulse { duration: f64 })
}

operation! {
    /// A pulse of constant amplitude, a fraction of the output's full scale.
    SquarePulse(SquarePulseFields) = Pulse(PulseOperation::SquarePulse {
        amplitude: Complex64,
        duration: f64,
        port: String,
        clock: String = baseband(),
        phase: f64 = 0.0,
    })
}

operation! {
    /// A Gaussian with its derivative on the other quadrature; `sigma` is an eighth of the
    /// duration if it is not given.
    DRAGPulse(DragPulseFields) = Pulse(PulseOperation::DragPulse {
        amplitude: f64,
        beta: f64,
        duration: f64,
        port: String,
        clock: String,
        sigma: Option<f64> = None,
        phase: f64 = 0.0,
    })
}

operation! {
    /// A Gaussian; `sigma` is an eighth of the duration if it is not given.
    GaussPulse(GaussPulseFields) = Pulse(PulseOperation::GaussPulse {
        amplitude: f64,
        duration: f64,
        port: String,
        clock: String = baseband(),
        sigma: Option<f64> = None,
        phase: f64 = 0.0,
    })
}

operation! {
    /// A line from zero to the amplitude.
    RampPulse(RampPulseFields) = Pulse(PulseOperation::RampPulse {
        amplitude: f64,
        duration: f64,
        port: String,
        clock: String = baseband(),
        phase: f64 = 0.0,
    })
}

operation! {
    /// A square with Hann-shaped edges.
    SoftSquarePulse(SoftSquarePulseFields) = Pulse(PulseOperation::SoftSquarePulse {
        amplitude: f64,
        duration: f64,
        port: String,
        clock: String = baseband(),
        phase: f64 = 0.0,
    })
}

operation! {
    /// Samples, each at its time from the start of the pulse, interpolated onto the instrument's
    /// time grid.
    NumericalPulse(NumericalPulseFields) = Pulse(PulseOperation::NumericalPulse {
        samples: Vec<Complex64>,
        t_samples: Vec<f64>,
        port: String,
        clock: String = baseband(),
        amplitude: Complex64 = Complex64::new(1.0, 0.0),
        interpolation: Interpolation = Interpolation::Linear,
        phase: f64 = 0.0,
    })
}

operation! {
    /// Sets a constant output level, which holds until it is set again.
    VoltageOffset(VoltageOffsetFields) = Pulse(PulseOperation::VoltageOffset {
        offset_path_i: f64,
        offset_path_q: f64,
        port: String,
        clock: String = baseband(),
    })
}

operation! {
    /// Shifts the phase of a clock by `phase_shift` degrees.
    ShiftClockPhase(ShiftClockPhaseFields) = Pulse(PulseOperation::ShiftClockPhase {
        phase_shift: f64,
        clock: String,
    })
}

operation! {
    /// Sets the phase of a clock, in degrees, whatever it was shifted by before.
    SetClockPhase(SetClockPhaseFields) = Pulse(PulseOperation::SetClockPhase {
        phase: f64,
        clock: String,
    })
}

operation! {
    /// Sets the phase of a clock to 0.
    ResetClockPhase(ResetClockPhaseFields) = Pulse(PulseOperation::ResetClockPhase {
        clock: String,
    })
}

operation! {
    /// A wait of `duration` seconds and of each stretch, by its name, times its factor,
    /// which compiling for a device solves. An extension of rfqontrol.
    StretchDelay(StretchDelayFields) = Deferred(DeferredOperation::StretchDelay {
        duration: f64,
        stretches: BTreeMap<String, f64>,
    })
}

operation! {
    /// A point where lines meet, which the lines with a stretch end at. An extension of
    /// rfqontrol.
    Synchronize(SynchronizeFields) = Deferred(DeferredOperation::Synchronize {})
}

operation! {
    /// Keeps the phase a clock has by then under a name. An extension of rfqontrol.
    ReadClockPhase(ReadClockPhaseFields) = Deferred(DeferredOperation::ReadClockPhase {
        clock: String,
        reading: String,
    })
}

operation! {
    /// Shifts the phase of a clock by `phase_shift` degrees and by each reading times its
    /// factor. An extension of rfqontrol.
    ShiftClockPhaseByReadings(ShiftByReadingsFields) =
        Deferred(DeferredOperation::ShiftClockPhaseByReadings {
            clock: String,
            phase_shift: f64,
            readings: BTreeMap<String, f64>,
        })
}

operation! {
    /// Sets the phase of a clock to `phase` degrees and each reading times its factor. An
    /// extension of rfqontrol.
    SetClockPhaseByReadings(SetByReadingsFields) =
        Deferred(DeferredOperation::SetClockPhaseByReadings {
            clock: String,
            phase: f64,
            readings: BTreeMap<String, f64>,
        })
}

operation! {
    /// Sets the frequency of a clock, in hertz; `None` returns it to its own.
    SetClockFrequency(SetClockFrequencyFields) = Pulse(PulseOperation::SetClockFrequency {
        clock: String,
        frequency: Option<f64> = None,
    })
}

operation! {
    /// Integrates the input against weights, a square window unless they are given.
    IQIntegration(IqIntegrationFields) = Pulse(PulseOperation::IqIntegration {
        port: String,
        clock: String,
        duration: Option<f64> = None,
        acq_label: String,
        weights_a: Option<Vec<f64>> = None,
        weights_b: Option<Vec<f64>> = None,
        average_segment_repetitions: bool = true,
    })
}

operation! {
    /// Integrates the input and compares the rotated result with a threshold.
    ThresholdedIQIntegration(ThresholdedIqIntegrationFields) =
        Pulse(PulseOperation::ThresholdedIqIntegration {
            port: String,
            clock: String,
            duration: f64,
            acq_label: String,
            acq_rotation: f64 = 0.0,
            acq_threshold: f64 = 0.0,
            average_segment_repetitions: bool = true,
            feedback_trigger_label: Option<String> = None,
        })
}

operation! {
    /// Records the raw input.
    Trace(TraceFields) = Pulse(PulseOperation::Trace {
        duration: f64,
        port: String,
        clock: String,
        acq_label: String,
    })
}

operation! {
    /// Counts the triggers on an input.
    TriggerCount(TriggerCountFields) = Pulse(PulseOperation::TriggerCount {
        port: String,
        clock: String,
        duration: f64,
        acq_label: String,
        average_segment_repetitions: bool = true,
        fine_start_delay: f64 = 0.0,
        fine_end_delay: f64 = 0.0,
    })
}

operation! {
    /// Counts the triggers on an input, and keeps how many repetitions had each count.
    TriggerCountDistribution(TriggerCountDistributionFields) =
        Pulse(PulseOperation::TriggerCountDistribution {
            port: String,
            clock: String,
            duration: f64,
            acq_label: String,
            fine_start_delay: f64 = 0.0,
            fine_end_delay: f64 = 0.0,
        })
}

operation! {
    /// Counts the triggers on an input and compares the count with a threshold.
    ThresholdedTriggerCount(ThresholdedTriggerCountFields) =
        Pulse(PulseOperation::ThresholdedTriggerCount {
            port: String,
            clock: String,
            duration: f64,
            threshold: u32,
            feedback_trigger_condition: TriggerCondition = TriggerCondition::GreaterThanEqualTo,
            acq_label: String,
            average_segment_repetitions: bool = true,
            feedback_trigger_label: Option<String> = None,
        })
}

operation! {
    /// Records the time of one trigger on an input.
    Timetag(TimetagFields) = Pulse(PulseOperation::Timetag {
        duration: f64,
        port: String,
        clock: String = digital(),
        acq_label: String,
        average_segment_repetitions: bool = true,
        time_source: TimeSource = TimeSource::First,
        time_ref: TimeRef = TimeRef::Start,
        time_ref_port: Option<String> = None,
        fine_start_delay: f64 = 0.0,
        fine_end_delay: f64 = 0.0,
    })
}

operation! {
    /// Records the times of all the triggers on an input.
    TimetagTrace(TimetagTraceFields) = Pulse(PulseOperation::TimetagTrace {
        duration: f64,
        port: String,
        clock: String = digital(),
        acq_label: String,
        time_ref: TimeRef = TimeRef::Start,
        time_ref_port: Option<String> = None,
        fine_start_delay: f64 = 0.0,
        fine_end_delay: f64 = 0.0,
    })
}

operation! {
    /// Holds a digital output high for a while.
    MarkerPulse(MarkerPulseFields) = Pulse(PulseOperation::MarkerPulse {
        duration: f64,
        port: String,
        clock: String = digital(),
        fine_start_delay: f64 = 0.0,
        fine_end_delay: f64 = 0.0,
    })
}

operation! {
    /// Marks the instant that time tags with the `time_ref` `TimeRef.TIMESTAMP` are counted
    /// from.
    Timestamp(TimestampFields) = Pulse(PulseOperation::Timestamp {
        port: String,
        clock: String = digital(),
    })
}

operation! {
    /// A rotation by `theta` degrees about the axis in the equator at `phi` degrees from x.
    Rxy(RxyFields) = Gate(GateOperation::Rxy {
        theta: f64,
        phi: f64,
        qubit: String,
        device_overrides: DeviceOverrides = no_overrides(),
    })
}

operation! {
    /// A rotation by `theta` degrees about z.
    Rz(RzFields) = Gate(GateOperation::Rz {
        theta: f64,
        qubit: String,
        device_overrides: DeviceOverrides = no_overrides(),
    })
}

/// The gates on one qubit that have nothing but the qubit.
macro_rules! qubit_gates {
    ($($(#[$attribute:meta])* $class:ident($fields:ident);)*) => {$(
        operation! {
            $(#[$attribute])*
            $class($fields) = Gate($class(QubitGate {
                qubit: String,
                device_overrides: DeviceOverrides = no_overrides(),
            }))
        }
    )*};
}

qubit_gates! {
    /// A rotation by 180 degrees about x.
    X(XFields);
    /// A rotation by 180 degrees about y.
    Y(YFields);
    /// A rotation by 90 degrees about x.
    X90(X90Fields);
    /// A rotation by 90 degrees about y.
    Y90(Y90Fields);
    /// A rotation by 180 degrees about z.
    Z(ZFields);
    /// A rotation by 90 degrees about z.
    Z90(Z90Fields);
    /// A rotation by 90 degrees about z.
    S(SFields);
    /// A rotation by -90 degrees about z.
    SDagger(SDaggerFields);
    /// A rotation by 45 degrees about z.
    T(TFields);
    /// A rotation by -45 degrees about z.
    TDagger(TDaggerFields);
}

operation! {
    /// A Hadamard gate on each qubit.
    H(HFields) = Gate(H(QubitsGate {
        qubits: Vec<String>,
        device_overrides: DeviceOverrides = no_overrides(),
    }))
}

operation! {
    /// Waits for the qubits to relax.
    Reset(ResetFields) = Gate(Reset(QubitsGate {
        qubits: Vec<String>,
        device_overrides: DeviceOverrides = no_overrides(),
    }))
}

operation! {
    /// A controlled Z on two qubits an edge of the device joins: qblox-scheduler's `qC` is
    /// `control` and `qT` is `target`.
    CZ(CzFields) = Gate(Cz(TwoQubitGate {
        control: String,
        target: String,
        device_overrides: DeviceOverrides = no_overrides(),
    }))
}

operation! {
    /// A controlled X: `target` is flipped if `control` is 1.
    #[allow(clippy::upper_case_acronyms, reason = "qblox-scheduler's name")]
    CNOT(CnotFields) = Gate(Cnot(TwoQubitGate {
        control: String,
        target: String,
        device_overrides: DeviceOverrides = no_overrides(),
    }))
}

operation! {
    /// Measures the qubits. The result is returned under `acq_label`, the device's if there is
    /// none, by the protocol `acq_protocol`, `SSBIntegrationComplex` if there is none.
    Measure(MeasureFields) = Gate(GateOperation::Measure {
        qubits: Vec<String>,
        acq_label: Option<String> = None,
        acq_protocol: Option<String> = None,
        average_segment_repetitions: bool = true,
        feedback_trigger_label: Option<String> = None,
        device_overrides: DeviceOverrides = no_overrides(),
    })
}

operation! {
    /// Measures a qubit and, if it is found in 1, turns it to 0 with an `X`.
    ConditionalReset(ConditionalResetFields) = Gate(GateOperation::ConditionalReset {
        qubit: String,
        acq_label: Option<String> = None,
        average_segment_repetitions: bool = true,
    })
}

operation! {
    /// An operation done `repetitions` times, one after the other.
    LoopOperation(LoopFields) = Loop(RustLoop {
        body: Box<Operation>,
        repetitions: u32,
        strategy: Option<LoopStrategy> = None,
    })
}

operation! {
    /// A pulse of which a parameter steps each pass of the loop it is in: what `operation` is
    /// given in the first pass, and `step` more in each pass after it. The parameter is the
    /// amplitude of a pulse, the frequency of a `SetClockFrequency` in Hz, the shift of a
    /// `ShiftClockPhase` in degrees, or the duration of an `IdlePulse` in seconds.
    SteppedOperation(SteppedFields) = Pulse(PulseOperation::SteppedOperation {
        operation: Box<PulseOperation>,
        step: f64,
    })
}

operation! {
    /// An operation done only if the last measurement with the `feedback_trigger_label` came to
    /// 1, or, with `other_feedback_trigger_labels`, if the measurements of all the labels did as
    /// `feedback_trigger_operator` says.
    ConditionalOperation(ConditionalFields) = Conditional(RustConditional {
        body: Box<Operation>,
        feedback_trigger_label: String,
        other_feedback_trigger_labels: Vec<String> = Vec::new(),
        feedback_trigger_operator: TriggerOperator = TriggerOperator::Or,
    })
}

record! {
    /// One more place an operation may go: `rel_time` seconds from the point `ref_pt` of the
    /// operation labelled `ref_schedulable`, the start of the schedule if there is none, to its
    /// own point `ref_pt_new`. The operation starts at the latest of its places.
    TimingConstraint(RustTimingConstraint) in "rfqontrol" {
        rel_time = 0.0,
        ref_schedulable = None,
        ref_pt = None,
        ref_pt_new = None,
    }
    check |constraint| check_constraint(constraint);
}

fn check_constraint(constraint: &RustTimingConstraint) -> PyResult<()> {
    let mut schedulable = Schedulable::new(Operation::Pulse(PulseOperation::IdlePulse {
        duration: 0.0,
    }));
    schedulable.timing_constraints.push(constraint.clone());
    // What is not a reference of another operation is not checked here.
    (schedulable.check())
        .map_err(|fault| get_invalid_input_err(&format!("the timing constraint {fault}")))
}

/// Every class of an operation, by its struct: how an operation is taken from Python and given
/// back.
macro_rules! classes {
    ($($class:ident($fields:ident)),* $(,)?) => {
        /// The operation of an instance of one of the classes.
        fn from_instance(value: &Bound<'_, PyAny>) -> Option<Operation> {
            $(
                if let Ok(operation) = value.cast::<$class>() {
                    return Some(operation.get().inner.to_operation());
                }
            )*
            None
        }

        /// An operation as an instance of its class, if a class is for it.
        fn to_instance<'py>(
            py: Python<'py>,
            operation: &Operation,
        ) -> PyResult<Option<Bound<'py, PyAny>>> {
            $(
                if let Some(inner) = $fields::from_operation(operation) {
                    return Ok(Some(Bound::new(py, $class { inner })?.into_any()));
                }
            )*
            Ok(None)
        }

        /// Adds every class of an operation, and the classes of placing one, to the module.
        pub(crate) fn add_classes(module: &Bound<'_, PyModule>) -> PyResult<()> {
            $(module.add_class::<$class>()?;)*
            module.add_class::<TimingConstraint>()?;
            module.add_class::<ScheduleBuilder>()?;
            Ok(())
        }
    };
}

classes! {
    IdlePulse(IdlePulseFields),
    SquarePulse(SquarePulseFields),
    DRAGPulse(DragPulseFields),
    GaussPulse(GaussPulseFields),
    RampPulse(RampPulseFields),
    SoftSquarePulse(SoftSquarePulseFields),
    NumericalPulse(NumericalPulseFields),
    VoltageOffset(VoltageOffsetFields),
    ShiftClockPhase(ShiftClockPhaseFields),
    SetClockPhase(SetClockPhaseFields),
    ResetClockPhase(ResetClockPhaseFields),
    SetClockFrequency(SetClockFrequencyFields),
    StretchDelay(StretchDelayFields),
    Synchronize(SynchronizeFields),
    ReadClockPhase(ReadClockPhaseFields),
    ShiftClockPhaseByReadings(ShiftByReadingsFields),
    SetClockPhaseByReadings(SetByReadingsFields),
    IQIntegration(IqIntegrationFields),
    ThresholdedIQIntegration(ThresholdedIqIntegrationFields),
    Trace(TraceFields),
    TriggerCount(TriggerCountFields),
    TriggerCountDistribution(TriggerCountDistributionFields),
    ThresholdedTriggerCount(ThresholdedTriggerCountFields),
    Timetag(TimetagFields),
    TimetagTrace(TimetagTraceFields),
    MarkerPulse(MarkerPulseFields),
    Timestamp(TimestampFields),
    Rxy(RxyFields),
    Rz(RzFields),
    X(XFields),
    Y(YFields),
    X90(X90Fields),
    Y90(Y90Fields),
    Z(ZFields),
    Z90(Z90Fields),
    S(SFields),
    SDagger(SDaggerFields),
    T(TFields),
    TDagger(TDaggerFields),
    H(HFields),
    Reset(ResetFields),
    CZ(CzFields),
    CNOT(CnotFields),
    Measure(MeasureFields),
    ConditionalReset(ConditionalResetFields),
    LoopOperation(LoopFields),
    ConditionalOperation(ConditionalFields),
    SteppedOperation(SteppedFields),
}

/// An operation is one of the classes of this module, or a `Schedule`, which is done as one.
impl Field for Operation {
    fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
        if let Some(operation) = from_instance(value) {
            return Ok(operation);
        }
        if let Ok(schedule) = value.cast::<Schedule>() {
            return Ok(Operation::Schedule(Box::new(schedule.get().inner.clone())));
        }
        if place.is_read() && value.is_instance_of::<PyMapping>() {
            let operation: Operation = depythonize(value)
                .map_err(|error| place.get_value_err(&format!("is no operation: {error}")))?;
            operation
                .check()
                .map_err(|fault| place.get_value_err(&format!("is an operation that {fault}")))?;
            return Ok(operation);
        }
        Err(place.get_type_err("an operation", value))
    }

    fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        if let Operation::Schedule(schedule) = self {
            let schedule = Schedule {
                inner: (**schedule).clone(),
            };
            return Ok(Bound::new(py, schedule)?.into_any());
        }
        to_instance(py, self)?.ok_or_else(|| {
            get_invalid_input_err("the operation is of a timed schedule, not of a schedule")
        })
    }

    /// The operation as a schedule writes it, with its `name`.
    fn to_plain<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        Ok(pythonize(py, self)?)
    }

    fn is_same(&self, other: &Self) -> bool {
        self == other
    }

    fn hash_into(&self, state: &mut DefaultHasher) {
        serde_json::to_string(self).unwrap_or_default().hash(state);
    }
}

/// A pulse operation is one of the classes of this module that acts on a port or a clock, or
/// waits.
impl Field for PulseOperation {
    fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
        match Operation::from_py(value, place)? {
            Operation::Pulse(pulse) => Ok(pulse),
            _ => Err(place.get_type_err("a pulse operation", value)),
        }
    }

    fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        Operation::Pulse(self.clone()).to_object(py)
    }

    fn to_plain<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        Ok(pythonize(py, self)?)
    }

    fn is_same(&self, other: &Self) -> bool {
        self == other
    }

    fn hash_into(&self, state: &mut DefaultHasher) {
        serde_json::to_string(self).unwrap_or_default().hash(state);
    }
}

/// Builds a schedule: operations are added one by one, each where it goes, and the schedule is
/// checked when it is built. A builder can be added to and built again.
#[pyclass(module = "rfqontrol")]
pub(crate) struct ScheduleBuilder {
    inner: RustSchedule,
}

#[pymethods]
impl ScheduleBuilder {
    /// A schedule with no operations, which is run `repetitions` times. `clocks` gives the
    /// frequency, in hertz, of clocks the device configuration does not have, or has with
    /// another frequency; `duration`, in seconds, how long it lasts, if it is given a length.
    #[new]
    #[pyo3(signature = (*, name=None, repetitions=None, clocks=None, duration=None))]
    fn new(
        name: Option<&Bound<'_, PyAny>>,
        repetitions: Option<&Bound<'_, PyAny>>,
        clocks: Option<&Bound<'_, PyAny>>,
        duration: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        let name: Option<String> = get_optional_argument(name, "name")?;
        let repetitions = get_optional_argument(repetitions, "repetitions")?;
        let mut inner = RustSchedule::new(&name.unwrap_or_default(), repetitions.unwrap_or(1));
        if let Some(clocks) = clocks {
            inner.clocks = get_argument::<BTreeMap<String, f64>>(clocks, "clocks")?;
        }
        if let Some(duration) = duration {
            inner.duration = get_argument(duration, "duration")?;
        }
        inner.check().map_err(|error| to_py_err(&error))?;
        Ok(Self { inner })
    }

    /// Adds an operation, or a `Schedule` to be done as one. It starts `rel_time` seconds from
    /// the point `ref_pt` of the operation labelled `ref_op` to its own point `ref_pt_new`: by
    /// default, when the operation before it ends, or at the start of the schedule for the
    /// first. `label` is a name other operations are placed against, which no other operation
    /// of the schedule has. `timing_constraints` are more places it may go; it starts at the
    /// latest of them all.
    #[pyo3(signature = (
        operation, /, *, label=None, rel_time=None, ref_op=None, ref_pt=None, ref_pt_new=None,
        timing_constraints=None
    ))]
    #[expect(clippy::too_many_arguments, reason = "the keywords of a placement")]
    fn add(
        &mut self,
        operation: &Bound<'_, PyAny>,
        label: Option<&Bound<'_, PyAny>>,
        rel_time: Option<&Bound<'_, PyAny>>,
        ref_op: Option<&Bound<'_, PyAny>>,
        ref_pt: Option<&Bound<'_, PyAny>>,
        ref_pt_new: Option<&Bound<'_, PyAny>>,
        timing_constraints: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<()> {
        let schedulable = get_schedulable(
            operation,
            label,
            rel_time,
            ref_op,
            ref_pt,
            ref_pt_new,
            timing_constraints,
        )?;
        (schedulable.check())
            .map_err(|fault| get_invalid_input_err(&format!("the operation {fault}")))?;
        self.check_label_is_free(&schedulable)?;
        self.inner.operations.push(schedulable);
        Ok(())
    }

    /// The schedule of the operations added so far, checked: each label an operation is placed
    /// against must be one of them.
    fn build(&self, py: Python<'_>) -> PyResult<Schedule> {
        let inner = self.inner.clone();
        py.detach(|| inner.check())
            .map_err(|error| to_py_err(&error))?;
        Ok(Schedule { inner })
    }

    /// How many operations were added.
    fn __len__(&self) -> usize {
        self.inner.operations.len()
    }

    fn __repr__(&self) -> String {
        format!(
            "<ScheduleBuilder {:?} of {} operations>",
            self.inner.name,
            self.inner.operations.len()
        )
    }
}

impl ScheduleBuilder {
    /// Refuses an operation whose label another operation of the schedule has.
    fn check_label_is_free(&self, schedulable: &Schedulable) -> PyResult<()> {
        let Some(label) = &schedulable.label else {
            return Ok(());
        };
        if (self.inner.operations.iter()).any(|other| other.label.as_ref() == Some(label)) {
            return Err(get_invalid_input_err(&format!(
                "an operation of the schedule has the label '{label}' already"
            )));
        }
        Ok(())
    }
}

/// An operation and where it goes, of the arguments of `ScheduleBuilder.add`.
fn get_schedulable(
    operation: &Bound<'_, PyAny>,
    label: Option<&Bound<'_, PyAny>>,
    rel_time: Option<&Bound<'_, PyAny>>,
    ref_op: Option<&Bound<'_, PyAny>>,
    ref_pt: Option<&Bound<'_, PyAny>>,
    ref_pt_new: Option<&Bound<'_, PyAny>>,
    timing_constraints: Option<&Bound<'_, PyAny>>,
) -> PyResult<Schedulable> {
    let mut schedulable = Schedulable::new(get_argument::<Operation>(operation, "operation")?);
    schedulable.label = get_optional_argument(label, "label")?;
    schedulable.ref_op = get_optional_argument(ref_op, "ref_op")?;
    if let Some(rel_time) = rel_time {
        schedulable.rel_time = get_argument(rel_time, "rel_time")?;
    }
    if let Some(ref_pt) = ref_pt {
        schedulable.ref_pt = get_argument::<Option<ReferencePoint>>(ref_pt, "ref_pt")?;
    }
    if let Some(ref_pt_new) = ref_pt_new {
        schedulable.ref_pt_new = get_argument(ref_pt_new, "ref_pt_new")?;
    }
    if let Some(constraints) = timing_constraints {
        schedulable.timing_constraints = get_argument(constraints, "timing_constraints")?;
    }
    Ok(schedulable)
}
