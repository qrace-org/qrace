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

//! Types and the arguments of definitions: `int[32]`, `array[float, 3]`, `qubit[2] q`.

use super::Printer;
use crate::qasm::ast::{
    AccessControl, ArrayReferenceDimensions, ClassicalArgument, ClassicalType, ClassicalTypeKind,
    Expression, ExternArgument, QuantumArgument,
};

impl Printer {
    /// A type as a program writes it.
    pub(super) fn write_type(&mut self, classical_type: &ClassicalType) {
        match &classical_type.kind {
            ClassicalTypeKind::IntType { size } => self.write_sized_type("int", size),
            ClassicalTypeKind::UintType { size } => self.write_sized_type("uint", size),
            ClassicalTypeKind::FloatType { size } => self.write_sized_type("float", size),
            ClassicalTypeKind::AngleType { size } => self.write_sized_type("angle", size),
            ClassicalTypeKind::BitType { size } => self.write_sized_type("bit", size),
            ClassicalTypeKind::BoolType => self.write("bool"),
            ClassicalTypeKind::DurationType => self.write("duration"),
            ClassicalTypeKind::StretchType => self.write("stretch"),
            ClassicalTypeKind::PortType => self.write("port"),
            ClassicalTypeKind::FrameType => self.write("frame"),
            ClassicalTypeKind::WaveformType => self.write("waveform"),
            ClassicalTypeKind::ComplexType { base_type } => {
                self.write("complex");
                if let Some(base_type) = base_type {
                    self.write("[");
                    self.write_type(base_type);
                    self.write("]");
                }
            }
            ClassicalTypeKind::ArrayType {
                base_type,
                dimensions,
            } => {
                self.write("array[");
                self.write_type(base_type);
                self.write(", ");
                self.write_expressions(dimensions);
                self.write("]");
            }
            ClassicalTypeKind::ArrayReferenceType {
                base_type,
                dimensions,
            } => {
                self.write("array[");
                self.write_type(base_type);
                self.write(", ");
                match dimensions {
                    ArrayReferenceDimensions::Count(count) => {
                        self.write("#dim = ");
                        self.write_expression(count);
                    }
                    ArrayReferenceDimensions::Sizes(sizes) => self.write_expressions(sizes),
                }
                self.write("]");
            }
        }
    }

    /// `[expression]`: a size or a duration.
    pub(super) fn write_designator(&mut self, expression: &Expression) {
        self.write("[");
        self.write_expression(expression);
        self.write("]");
    }

    /// `[expression]`, or nothing for None.
    pub(super) fn write_optional_designator(&mut self, expression: Option<&Expression>) {
        if let Some(expression) = expression {
            self.write_designator(expression);
        }
    }

    /// `type name`, with `readonly` or `mutable` before the type of an array.
    pub(super) fn write_classical_argument(&mut self, argument: &ClassicalArgument) {
        self.write_access(argument.access);
        self.write_type(&argument.classical_type);
        self.write(" ");
        self.write(&argument.name.name);
    }

    /// `qubit[size] name`
    pub(super) fn write_quantum_argument(&mut self, argument: &QuantumArgument) {
        self.write("qubit");
        self.write_optional_designator(argument.size.as_ref());
        self.write(" ");
        self.write(&argument.name.name);
    }

    /// The type of an argument of an `extern`, with `readonly` or `mutable` if it has one.
    pub(super) fn write_extern_argument(&mut self, argument: &ExternArgument) {
        self.write_access(argument.access);
        self.write_type(&argument.classical_type);
    }

    /// `name` or `name[size]`.
    fn write_sized_type(&mut self, name: &str, size: &Option<Box<Expression>>) {
        self.write(name);
        self.write_optional_designator(size.as_deref());
    }

    /// The word before the type of an array argument, and a space.
    fn write_access(&mut self, access: Option<AccessControl>) {
        match access {
            Some(AccessControl::Readonly) => self.write("readonly "),
            Some(AccessControl::Mutable) => self.write("mutable "),
            None => {}
        }
    }
}
