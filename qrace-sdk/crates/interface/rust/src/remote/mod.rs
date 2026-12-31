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

//! Sends circuits to quantum computers as jobs, and reads what they measured.
//!
//! A [`Provider`] is a server that knows some quantum computers: a `qrace-cloud`, or a
//! `qrace-runner` itself, asked with a key. Each of them is a [`Backend`], which runs circuits as
//! a [`Job`]. The server may be anywhere: on the internet, on the network of a lab, or on this
//! computer.
//!
//! ```no_run
//! use qrace::{Provider, QuantumCircuit, RunOptions};
//!
//! let provider = Provider::new("http://localhost:8012/api/v1", "my-token")?;
//! let backend = provider.get_backend("sim_2q")?;
//!
//! let mut circuit = QuantumCircuit::new(1, 0)?;
//! circuit.x(0)?;
//! circuit.measure_all()?;
//! let job = backend.run(&[circuit], &RunOptions::default())?;
//!
//! println!("{:?}", job.result()?.counts[0]);
//! # Ok::<(), qrace::Error>(())
//! ```

mod backend;
mod booking;
mod connection;
mod data;
mod job;
mod key;
mod measurement;
mod memory;
mod messages;
mod project;
mod provider;
mod time;

pub use backend::{Backend, RunOptions};
pub use booking::{Booking, BookingRules};
pub use data::{JobData, Measurement};
pub use job::{Job, JobResult, JobStatus};
pub use measurement::{MeasLevel, MeasReturnType};
pub use project::{Project, Request, RequestStatus};
pub use provider::Provider;
