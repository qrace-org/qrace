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

//! The Python wrapper of qrace-control: `qrace.control._native`, re-exported by the Python package.
//!
//! Every type a Python caller builds or receives is a Rust one: a frozen class that holds the
//! Rust value (see `record`), a document read whole (see `documents`), or an `enum.Enum` made
//! from a Rust enum (see `enums`).
//!
//! For a reader new to PyO3: `#[pyfunction]`, `#[pyclass]` and `#[pymethods]` offer what they
//! mark to Python, where its `///` comment is the docstring. A `Bound<'py, T>` is a reference
//! to a Python object, good only while the interpreter lock is held, which `'py` stands for.
//! `py.detach(..)` lets go of the lock while Rust works, so that other Python threads go on.

mod documents;
mod enums;
mod error;
mod inspect;
mod interrupts;
mod operations;
mod outputs;
mod qasm;
mod qblox;
mod record;
mod schedule;
mod spirack;
mod twin;

use pyo3::prelude::*;

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let error = module.py().get_type::<error::ControlError>();
    module.add("ControlError", error)?;
    enums::add_enums(module)?;
    add_documents(module)?;
    operations::add_classes(module)?;
    add_qblox_classes(module)?;
    add_spirack_classes(module)?;
    add_twin_classes(module)?;
    add_program_summaries(module)?;
    add_functions(module)
}

/// Adds what is read whole from a dict, JSON or a file, and what comes with it.
fn add_documents(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<documents::HardwareConfig>()?;
    module.add_class::<documents::DeviceConfig>()?;
    module.add_class::<documents::Schedule>()?;
    module.add_class::<documents::TimedSchedule>()?;
    module.add_class::<documents::TimedOperation>()?;
    module.add_class::<documents::ClusterInstructions>()?;
    module.add_class::<documents::CompiledInstructions>()?;
    module.add_class::<documents::CalibrationBlock>()
}

/// Adds what a Qblox cluster is, is given and answers.
fn add_qblox_classes(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<qblox::Cluster>()?;
    module.add_class::<qblox::Waveform>()?;
    module.add_class::<qblox::AcquisitionSpec>()?;
    module.add_class::<qblox::Sequence>()?;
    module.add_class::<qblox::ScpiVersion>()?;
    module.add_class::<qblox::Identity>()?;
    module.add_class::<qblox::Module>()?;
    module.add_class::<qblox::SequencerStatus>()?;
    module.add_class::<qblox::ScopePath>()?;
    module.add_class::<qblox::Scope>()?;
    module.add_class::<qblox::Integration>()?;
    module.add_class::<qblox::Bins>()?;
    module.add_class::<qblox::AcquisitionData>()?;
    module.add_class::<qblox::Acquisition>()?;
    module.add_class::<qblox::Distribution>()?;
    module.add_class::<qblox::AcquisitionResult>()
}

/// Adds the SPI rack and its ramp.
fn add_spirack_classes(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<spirack::SpiRack>()?;
    module.add_class::<spirack::Ramp>()
}

/// Adds the twin, and what a chip and its wiring are made of.
fn add_twin_classes(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<twin::Transmon>()?;
    module.add_class::<twin::Resonator>()?;
    module.add_class::<twin::Coupler>()?;
    module.add_class::<twin::Chip>()?;
    module.add_class::<twin::Connector>()?;
    module.add_class::<twin::Feedline>()?;
    module.add_class::<twin::FluxLine>()?;
    module.add_class::<twin::BiasLine>()?;
    module.add_class::<twin::Crosstalk>()?;
    module.add_class::<twin::Wiring>()?;
    module.add_class::<twin::OtherCluster>()?;
    module.add_class::<twin::Twin>()
}

/// Adds what `inspect_program` and `compute_outputs` return.
fn add_program_summaries(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<inspect::ProgramSummary>()?;
    module.add_class::<inspect::RegisterSummary>()?;
    module.add_class::<inspect::CalibrationSummary>()?;
    module.add_class::<inspect::ExternSummary>()?;
    module.add_class::<outputs::OutputResult>()
}

/// Adds the functions of the module.
fn add_functions(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(qblox::compile, module)?)?;
    module.add_function(wrap_pyfunction!(qblox::join_bits, module)?)?;
    module.add_function(wrap_pyfunction!(schedule::compile_to_device, module)?)?;
    module.add_function(wrap_pyfunction!(qasm::convert_to_schedule, module)?)?;
    module.add_function(wrap_pyfunction!(inspect::inspect_program, module)?)?;
    module.add_function(wrap_pyfunction!(qasm::compile, module)?)?;
    module.add_function(wrap_pyfunction!(outputs::compute_outputs, module)?)?;
    Ok(())
}
