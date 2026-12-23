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

//! Runs a sequence file on one sequencer of a cluster and prints what it acquired.
//!
//! ```text
//! cargo run --example run_sequence -- 127.0.0.1:5025 4 0 crates/interface/rust/examples/data/sequence.json
//! ```

use std::env;
use std::fs;
use std::process::ExitCode;
use std::time::Duration;

use rfqontrol::qblox::{Cluster, Sequence, has_acquisitions};
use rfqontrol::{Error, ErrorKind, Result};

const TIMEOUT: Duration = Duration::from_secs(10);
const USAGE: &str = "usage: run_sequence <address> <slot> <sequencer> <sequence file>";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    match run(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(arguments: &[String]) -> Result<()> {
    let [address, slot, sequencer, path] = arguments else {
        return Err(Error::new(ErrorKind::InvalidInput, USAGE));
    };
    let slot = parse_number(slot)?;
    let sequencer = parse_number(sequencer)?;
    let sequence = read_sequence(path)?;

    let mut cluster = Cluster::connect(address, TIMEOUT)?;
    let identity = cluster.get_identity();
    println!(
        "Connected to {} {} (firmware {})",
        identity.manufacturer,
        identity.model,
        identity.firmware_version.as_deref().unwrap_or("unknown")
    );
    for module in cluster.get_modules().values() {
        println!("  slot {}: {}", module.slot, module.model);
    }

    cluster.upload_sequence(slot, sequencer, &sequence)?;
    cluster.arm_sequencer(slot, sequencer)?;
    cluster.start_sequencer(slot, sequencer)?;
    let status = cluster.wait_for_sequencer(slot, sequencer, TIMEOUT)?;
    println!(
        "Sequencer {sequencer} in slot {slot}: {:?} ({:?}), flags: {}",
        status.state,
        status.status,
        [status.info_flags, status.warn_flags, status.err_flags]
            .concat()
            .join(", ")
    );

    let acquires = cluster
        .get_modules()
        .get(&slot)
        .is_some_and(has_acquisitions);
    if acquires {
        let acquisitions = cluster.get_acquisitions(slot, sequencer)?;
        let json = serde_json::to_string_pretty(&acquisitions)
            .map_err(|error| Error::new(ErrorKind::Protocol, error.to_string()))?;
        println!("{json}");
    }
    Ok(())
}

fn parse_number(text: &str) -> Result<u32> {
    text.parse().map_err(|_| {
        Error::new(
            ErrorKind::InvalidInput,
            format!("'{text}' is not a number; {USAGE}"),
        )
    })
}

fn read_sequence(path: &str) -> Result<Sequence> {
    let text = fs::read_to_string(path).map_err(|error| {
        Error::new(
            ErrorKind::InvalidInput,
            format!("could not read '{path}': {error}"),
        )
    })?;
    serde_json::from_str(&text).map_err(|error| {
        Error::new(
            ErrorKind::InvalidInput,
            format!("'{path}' is not a sequence file: {error}"),
        )
    })
}
