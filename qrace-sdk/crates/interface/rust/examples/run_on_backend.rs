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

//! Runs a Bell pair on a quantum computer, or on a backend that simulates one.
//!
//! The cloud and the token are read from the environment:
//!
//! `QRACE_URL=https://cloud.example.com/api/v1 QRACE_TOKEN=... cargo run -p qrace --example run_on_backend sim_2q`
//!
//! With `QRACE_CLIENT` and `QRACE_KEY`, the URL is that of a runner itself, which knows
//! the client of that name by the public key of the one in that file:
//!
//! `QRACE_URL=http://localhost:8010 QRACE_CLIENT=lab QRACE_KEY=lab.key cargo run ...`

use std::env;

use qrace::{Error, ErrorKind, Provider, QuantumCircuit, Result, RunOptions};
use qrace::{TranspileOptions, transpile};

const DEFAULT_URL: &str = "http://localhost:8012/api/v1";
const DEFAULT_BACKEND: &str = "sim_2q";

fn main() -> Result<()> {
    let name = env::args().nth(1).unwrap_or(DEFAULT_BACKEND.to_owned());

    let provider = get_provider()?;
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

    let options = RunOptions {
        shots: 1000,
        ..RunOptions::default()
    };
    let job = backend.run(&[fitted.circuit], &options)?;
    println!("job {} was sent to {name}", job.job_id());
    for (bits, count) in &job.result()?.counts[0] {
        println!("{bits}: {count}");
    }
    Ok(())
}

fn get_provider() -> Result<Provider> {
    let url = env::var("QRACE_URL").unwrap_or(DEFAULT_URL.to_owned());
    if let Ok(client) = env::var("QRACE_CLIENT") {
        let key_file = env::var("QRACE_KEY").unwrap_or_default();
        return Provider::with_key(&url, &client, key_file);
    }
    let token = env::var("QRACE_TOKEN")
        .map_err(|_| Error::new(ErrorKind::InvalidInput, "set QRACE_TOKEN to a token"))?;
    Provider::new(&url, &token)
}
