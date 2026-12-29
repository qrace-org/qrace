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

//! What a program of many CZs costs the twin of a chip, the first time it runs and the second:
//! twenty rounds of a drive on each of two transmons and a CZ, then both readings, as
//! tergite-backend compiles a circuit for its simulated 2-qubit chip, which its seed
//! `tests/fixtures/sim_2q.seed.toml` calibrates. The flux pulses' carrier runs on from one shot to
//! the next, so each shot plays the pulses at phases it has not played them at; the second run
//! plays the same shots again, each on the state the wait after the reading before it leaves: kept
//! from the first run when the pulses were played on it then, and played again when not. The second
//! program has a barrier between the drives of each round. Run with
//! `cargo bench -p qrace-twin --bench deep -- SHOTS`, 100 shots by default, and `bins=64` to
//! round the flux pulses' carrier phases, `dump=FILE` to write the readings.

use std::path::Path;
use std::time::{Duration, Instant};

use qrace_control::qblox::{AcquisitionValues, Cluster, HardwareConfig};
use qrace_control::schedule::QuantumDevice;
use qrace_twin::{Options, Twin};

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/deep");
const SHOTS: u32 = 100;
const TIMEOUT: Duration = Duration::from_secs(3600);

fn main() {
    let read = |name: &str| std::fs::read_to_string(Path::new(DATA).join(name)).unwrap();
    let options = Options {
        cluster: "clusterA".to_owned(),
        ..Options::default()
    };
    // `bins=64` rounds a flux pulse's carrier phase to 64 bins a turn.
    let bins = std::env::args().find_map(|arg| arg.strip_prefix("bins=").map(str::to_owned));
    // `dump=FILE` appends the readings of each first run to a file.
    let dump = std::env::args().find_map(|arg| arg.strip_prefix("dump=").map(str::to_owned));
    let chip = match bins {
        Some(bins) => format!("flux_phase_bins = {bins}\n{}", read("chip.toml")),
        None => read("chip.toml"),
    };
    let emulators = Twin::start_from_text(&chip, &read("wiring.toml"), &options).unwrap();
    let hardware = HardwareConfig::from_json_or_yaml(&read("hardware_config.json")).unwrap();
    let device = QuantumDevice::from_json_or_yaml(r#"{"elements": {}, "edges": {}}"#).unwrap();
    let shots = std::env::args()
        .skip(1)
        .find_map(|arg| arg.parse().ok())
        .unwrap_or(SHOTS);
    for (name, file) in [
        ("20 CZs", "cz_20.qasm"),
        ("20 CZs, barriers", "cz_20_barriers.qasm"),
    ] {
        let program = read(file);
        for run in ["first run", "second run"] {
            let compiled = qrace_control::compile(&program, shots, &device, &hardware).unwrap();
            let instructions = &compiled.clusters["clusterA"];
            let started = Instant::now();
            let mut cluster = Cluster::connect(&emulators.cluster.get_address(), TIMEOUT).unwrap();
            cluster.prepare(instructions).unwrap();
            cluster.start(instructions).unwrap();
            cluster.wait_done(instructions, TIMEOUT).unwrap();
            let results = cluster.get_results(instructions).unwrap();
            let seconds = started.elapsed().as_secs_f64();
            assert!(
                results
                    .values()
                    .all(|result| matches!(result.values, AcquisitionValues::Iq(_)))
            );
            if let Some(path) = &dump
                && run == "first run"
            {
                let mut text = String::new();
                for (label, result) in &results {
                    if let AcquisitionValues::Iq(points) = &result.values {
                        for point in points {
                            text += &format!("{name} {label} {:e} {:e}\n", point.re, point.im);
                        }
                    }
                }
                std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                    .and_then(|mut file| std::io::Write::write_all(&mut file, text.as_bytes()))
                    .unwrap();
            }
            println!(
                "{name:<18} {run:<10} {shots} shots {seconds:>7.2} s {:>7.1} ms a shot",
                seconds * 1e3 / f64::from(shots)
            );
        }
    }
}
