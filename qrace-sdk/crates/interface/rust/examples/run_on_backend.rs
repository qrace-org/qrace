// This code is part of alqontrol.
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

//! Runs a Bell pair on a quantum computer, or on a backend that simulates one.
//!
//! The server and the token are read from the environment:
//!
//! `ALQONTROL_URL=http://localhost:8002 ALQONTROL_TOKEN=... cargo run -p alqontrol --example run_on_backend sim_2q`

use std::env;

use alqontrol::{Error, ErrorKind, Provider, QuantumCircuit, Result, RunOptions};
use alqontrol::{TranspileOptions, transpile};

const DEFAULT_URL: &str = "http://localhost:8002";
const DEFAULT_BACKEND: &str = "sim_2q";

fn main() -> Result<()> {
    let url = env::var("ALQONTROL_URL").unwrap_or(DEFAULT_URL.to_owned());
    let token = env::var("ALQONTROL_TOKEN").ok();
    let name = env::args().nth(1).unwrap_or(DEFAULT_BACKEND.to_owned());

    let provider = Provider::new(&url, token.as_deref())?;
    let backend = provider.get_backend(&name)?;
    if !backend.is_online {
        let message = format!("the backend {name} is offline");
        return Err(Error::new(ErrorKind::Connection, message));
    }

    let mut circuit = QuantumCircuit::new(2, 2)?;
    circuit.h(0)?;
    circuit.cx(0, 1)?;
    circuit.measure(0, 0)?;
    circuit.measure(1, 1)?;
    let fitted = transpile(&circuit, &backend.target()?, &TranspileOptions::default())?;

    let job = backend.run(&[fitted.circuit], &RunOptions { shots: 1000 })?;
    println!("job {} was sent to {name}", job.job_id());
    for (bits, count) in &job.result()?.counts[0] {
        println!("{bits}: {count}");
    }
    Ok(())
}
