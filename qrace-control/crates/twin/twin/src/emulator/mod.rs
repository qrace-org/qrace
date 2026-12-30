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

//! Emulators of the instruments qrace-control controls, speaking their wire protocols.
//!
//! They stand in for hardware in tests: a client cannot tell one from an instrument by the
//! bytes it exchanges, though nothing is played or measured.

pub mod qblox;
pub mod spirack;
