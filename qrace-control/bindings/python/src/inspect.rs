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

//! What a program declares, without converting it.

use std::collections::BTreeMap;

use pyo3::prelude::*;
use qrace_control::schedule::{self, inspect_program as inspect};

use crate::error::to_py_err;
use crate::record::get_optional_argument;

/// Makes a frozen class that reads a Rust struct of a program's summary.
macro_rules! summary {
    ($(#[$doc:meta])* $class:ident { $($(#[$field_doc:meta])* $field:ident: $type:ty),* $(,)? }) => {
        $(#[$doc])*
        #[pyclass(module = "qrace.control", frozen, eq, get_all)]
        #[derive(Clone, Debug, PartialEq)]
        pub(crate) struct $class {
            $($(#[$field_doc])* $field: $type),*
        }

        #[pymethods]
        impl $class {
            fn __repr__(&self) -> String {
                format!("{self:?}")
            }
        }
    };
}

summary! {
    /// A register a program declares.
    RegisterSummary {
        name: String,
        /// How many it has: 1 if it is declared without a size.
        size: u64,
        /// Whether it is declared outside every block.
        is_global: bool,
    }
}

summary! {
    /// A `defcal` of a program.
    CalibrationSummary {
        /// The gate, `measure`, `reset` or `delay`.
        name: String,
        /// What it is defined on, as written: `$0`, or a name that stands for any qubit.
        qubits: Vec<String>,
        argument_count: u64,
        /// Whether it returns something, as a `defcal measure` does.
        has_result: bool,
    }
}

summary! {
    /// An `extern` declaration of a program.
    ExternSummary {
        name: String,
        argument_count: u64,
    }
}

summary! {
    /// What a program declares.
    ProgramSummary {
        /// The qubit registers, `qubit` and `qreg`, in the order they are declared in.
        qubit_registers: Vec<RegisterSummary>,
        /// The bit registers, `bit` and `creg`, inputs and outputs among them.
        bit_registers: Vec<RegisterSummary>,
        /// The highest `i` of a hardware qubit `$i` that is named anywhere.
        highest_hardware_qubit: Option<u64>,
        calibrations: Vec<CalibrationSummary>,
        externs: Vec<ExternSummary>,
        /// The frames that `cal`s and `defcal`s name, in the order they are first named.
        frames: Vec<String>,
    }
}

/// Reads what a program, and the files it includes, declare, without converting it.
#[pyfunction]
#[pyo3(signature = (program, *, includes=None))]
pub(crate) fn inspect_program(
    py: Python<'_>,
    program: &str,
    includes: Option<&Bound<'_, PyAny>>,
) -> PyResult<ProgramSummary> {
    let includes: BTreeMap<String, String> =
        get_optional_argument(includes, "includes")?.unwrap_or_default();
    let summary = py
        .detach(|| inspect(program, &includes))
        .map_err(|error| to_py_err(&error))?;
    Ok(get_program_summary(summary))
}

/// The class of a summary, of Rust's summary.
fn get_program_summary(summary: schedule::ProgramSummary) -> ProgramSummary {
    let qubit_registers = summary.qubit_registers.into_iter().map(get_register);
    let bit_registers = summary.bit_registers.into_iter().map(get_register);
    let calibrations = summary.calibrations.into_iter().map(get_calibration);
    let externs = summary.externs.into_iter().map(get_extern);
    ProgramSummary {
        qubit_registers: qubit_registers.collect(),
        bit_registers: bit_registers.collect(),
        highest_hardware_qubit: summary.highest_hardware_qubit,
        frames: summary.frames,
        calibrations: calibrations.collect(),
        externs: externs.collect(),
    }
}

/// The class of a register's summary.
fn get_register(register: schedule::RegisterSummary) -> RegisterSummary {
    RegisterSummary {
        name: register.name,
        size: register.size,
        is_global: register.is_global,
    }
}

/// The class of a calibration's summary.
fn get_calibration(calibration: schedule::CalibrationSummary) -> CalibrationSummary {
    CalibrationSummary {
        name: calibration.name,
        qubits: calibration.qubits,
        argument_count: calibration.argument_count,
        has_result: calibration.has_result,
    }
}

/// The class of an `extern`'s summary.
fn get_extern(declaration: schedule::ExternSummary) -> ExternSummary {
    ExternSummary {
        name: declaration.name,
        argument_count: declaration.argument_count,
    }
}
