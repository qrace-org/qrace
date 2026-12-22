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

mod configs;
mod enums;
mod error;
mod qasm;
mod qblox;
mod schedule;
mod spirack;
mod text;
mod twin;

use pyo3::prelude::*;

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add(
        "RfqontrolError",
        module.py().get_type::<error::RfqontrolError>(),
    )?;
    module.add_class::<enums::ErrorKind>()?;
    module.add_class::<enums::ModuleParameter>()?;
    module.add_class::<enums::ModuleType>()?;
    module.add_class::<enums::Span>()?;
    module.add_class::<enums::Ramp>()?;
    module.add_class::<configs::HardwareConfig>()?;
    module.add_class::<configs::DeviceConfig>()?;
    module.add_class::<configs::Schedule>()?;
    module.add_class::<configs::TimedSchedule>()?;
    module.add_class::<configs::ClusterInstructions>()?;
    module.add_class::<configs::CompiledInstructions>()?;
    module.add_class::<qblox::Cluster>()?;
    module.add_class::<spirack::SpiRack>()?;
    module.add_class::<twin::Twin>()?;
    module.add_function(wrap_pyfunction!(twin::read_chip, module)?)?;
    module.add_function(wrap_pyfunction!(twin::read_wiring, module)?)?;
    module.add_function(wrap_pyfunction!(twin::check_chip, module)?)?;
    module.add_function(wrap_pyfunction!(twin::check_transmon, module)?)?;
    module.add_function(wrap_pyfunction!(twin::check_resonator, module)?)?;
    module.add_function(wrap_pyfunction!(twin::check_coupler, module)?)?;
    module.add_function(wrap_pyfunction!(twin::check_feedline, module)?)?;
    module.add_function(wrap_pyfunction!(twin::check_flux_line, module)?)?;
    module.add_function(wrap_pyfunction!(twin::check_bias_line, module)?)?;
    module.add_function(wrap_pyfunction!(twin::check_wiring, module)?)?;
    module.add_function(wrap_pyfunction!(qblox::compile, module)?)?;
    module.add_function(wrap_pyfunction!(qblox::join_bits, module)?)?;
    module.add_function(wrap_pyfunction!(qblox::check_sequence, module)?)?;
    module.add_function(wrap_pyfunction!(schedule::compile_to_device, module)?)?;
    module.add_function(wrap_pyfunction!(qasm::parse, module)?)?;
    module.add_function(wrap_pyfunction!(qasm::convert_to_schedule, module)?)?;
    module.add_function(wrap_pyfunction!(qasm::compile, module)?)?;
    Ok(())
}
