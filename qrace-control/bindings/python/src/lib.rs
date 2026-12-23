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

//! The Python wrapper of rfqontrol: `rfqontrol._native`, re-exported by the Python package.
//!
//! Every type a Python caller builds or receives is a Rust one: a frozen class that holds the
//! Rust value (see `record`), a document read whole (see `documents`), or an `enum.Enum` made
//! from a Rust enum (see `enums`).

mod documents;
mod enums;
mod error;
mod inspect;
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
    module.add(
        "RfqontrolError",
        module.py().get_type::<error::RfqontrolError>(),
    )?;
    enums::add_enums(module)?;
    module.add_class::<documents::HardwareConfig>()?;
    module.add_class::<documents::DeviceConfig>()?;
    module.add_class::<documents::Schedule>()?;
    module.add_class::<documents::TimedSchedule>()?;
    module.add_class::<documents::TimedOperation>()?;
    module.add_class::<documents::ClusterInstructions>()?;
    module.add_class::<documents::CompiledInstructions>()?;
    operations::add_classes(module)?;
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
    module.add_class::<documents::CalibrationBlock>()?;
    module.add_class::<qblox::AcquisitionData>()?;
    module.add_class::<qblox::Acquisition>()?;
    module.add_class::<qblox::Distribution>()?;
    module.add_class::<qblox::AcquisitionResult>()?;
    module.add_class::<spirack::SpiRack>()?;
    module.add_class::<spirack::Ramp>()?;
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
    module.add_class::<twin::Twin>()?;
    module.add_function(wrap_pyfunction!(qblox::compile, module)?)?;
    module.add_function(wrap_pyfunction!(qblox::join_bits, module)?)?;
    module.add_function(wrap_pyfunction!(schedule::compile_to_device, module)?)?;
    module.add_function(wrap_pyfunction!(qasm::convert_to_schedule, module)?)?;
    module.add_function(wrap_pyfunction!(inspect::inspect_program, module)?)?;
    module.add_class::<inspect::ProgramSummary>()?;
    module.add_class::<inspect::RegisterSummary>()?;
    module.add_class::<inspect::CalibrationSummary>()?;
    module.add_class::<inspect::ExternSummary>()?;
    module.add_function(wrap_pyfunction!(qasm::compile, module)?)?;
    module.add_class::<outputs::OutputResult>()?;
    module.add_function(wrap_pyfunction!(outputs::compute_outputs, module)?)?;
    Ok(())
}
