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

//! What a program is refused for, in parts.

use serde::Serialize;

/// What a program is refused for. It adds to the message of an [`Error`](crate::Error): a
/// caller that words refusals itself reads this and need not read the message.
///
/// As JSON, an object with the variant under `kind`, in snake case, and its fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[non_exhaustive]
pub enum Detail {
    /// A two-qubit gate on two qubits that no edge of the device joins.
    UncoupledQubits { gate: String, qubits: [String; 2] },
    /// A gate on one qubit twice.
    RepeatedQubit { gate: String, qubit: String },
    /// A gate given another number of arguments or qubits than it takes. Qubits are counted
    /// as the operands that are written: a register is one.
    GateArity {
        gate: String,
        takes_arguments: u64,
        takes_qubits: u64,
        given_arguments: u64,
        given_qubits: u64,
    },
    /// A gate that only `defcal`s define, none of which is for these qubits and arguments.
    NoCalibration { gate: String, qubits: Vec<String> },
    /// A gate that is not built in, defined or given a `defcal`.
    UnknownGate { name: String },
    /// A function of a calibration, a waveform generator among them, given another number
    /// of arguments than it takes.
    ArgumentCount {
        function: String,
        takes: Vec<u64>,
        given: u64,
    },
    /// An expression that has no value.
    Computation {
        fault: ValueFault,
        /// The gate whose argument it is, if it is one of a gate without modifiers.
        gate: Option<String>,
    },
    /// A name used as a value that is no constant or variable.
    UnknownValue { name: String, gate: Option<String> },
    /// A value from what is measured, where it has to be known.
    MeasuredValue { name: String, gate: Option<String> },
    /// An index past the members of a register or an alias.
    IndexOutOfRange {
        /// None for an alias that is indexed where it is made.
        name: Option<String>,
        /// Whether its members are bits, and not qubits.
        is_of_bits: bool,
        size: u64,
        index: i64,
    },
    /// A qubit that is not declared.
    UndeclaredQubit { name: String },
    /// A bit that is not declared.
    UndeclaredBit { name: String },
    /// A frame that is neither the device's nor declared.
    UnknownFrame { name: String },
    /// A port or a frame declared for a device that publishes its own.
    FrameDeclaration { name: String },
    /// A function that makes no waveform there is.
    UnknownWaveform { name: String },
    /// A waveform, or a part of one, that lasts no time.
    EmptyWaveform {},
    /// A function a calibration does not have.
    UnknownFunction { name: String },
    /// An `extern` of what is not built in.
    UnknownExtern { name: String },
    /// A capture whose result is kept nowhere.
    DiscardedCapture { function: String },
    /// A capture that is not converted.
    UnsupportedCapture { function: String },
    /// A value that is no duration where one is needed.
    NotADuration {},
    /// An `input` that was given no value.
    MissingInput { name: String },
    /// An `include` of a file that was not given.
    MissingInclude { file: String },
    /// A `defcalgrammar` that is not known.
    UnknownGrammar { name: String },
    /// Qubits measured into another number of bits.
    MeasurementSize { qubits: u64, bits: u64 },
    /// A qubit past those of a device that numbers them.
    QubitNotOnDevice { number: u64, device_qubits: u64 },
    /// A register whose size is no whole number of 0 or more.
    RegisterSize {
        name: String,
        /// The size as the program writes it.
        written: String,
    },
    /// More operations than the conversion was allowed to write.
    TooManyOperations { max: u64 },
    /// A branch on a measurement that the device integrates and does not threshold.
    UnthresholdedCondition { bit: String },
}

/// Why an expression has no value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ValueFault {
    DivisionByZero,
    /// A whole number past what 64 bits hold.
    Overflow,
    /// What is not a finite number, as the square root or the logarithm of a negative one.
    NotFinite,
}
