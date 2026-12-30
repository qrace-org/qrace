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

//! Schedules: programs converted to them, and compiled to a device.

mod arrays;
mod as_late_as_possible;
mod bits;
mod bounds;
mod calibrations;
mod convert;
mod depth;
mod device_compile;
mod device_config;
mod device_fixtures;
mod durations;
mod flow;
mod gate_definitions;
mod inputs;
mod openpulse;
mod outputs;
mod subroutines;
mod timing;
mod two_qubits;
mod variables;
