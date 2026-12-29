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

//! What a reading leaves of a shot: a Bell pair of the calibrated 2-qubit chip of the `deep`
//! benchmark, its transmons read together and one after the other, on one feedline and on two,
//! and a superposition of one transmon through a reading of the other.

use std::path::Path;
use std::time::Duration;

use num_complex::Complex64;
use qrace_control::qblox::{AcquisitionValues, Cluster, HardwareConfig};
use qrace_control::schedule::QuantumDevice;
use qrace_twin::{Emulators, Options, Twin};

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/deep");
const TIMEOUT: Duration = Duration::from_secs(1800);
const SHOTS: u32 = 400;
const MEASURE: &str = "m[0] = measure q[0];\nm[1] = measure q[1];";
/// A Hadamard gate, as tergite-backend compiles one.
const H: [&str; 2] = [
    "rz(3.141592653589793) q[0]; rxy(1.5707963267948966, 1.5707963267948966) q[0];",
    "rz(3.141592653589793) q[1]; rxy(1.5707963267948966, 1.5707963267948966) q[1];",
];

fn read(name: &str) -> String {
    std::fs::read_to_string(Path::new(DATA).join(name)).unwrap()
}

/// The chip's twin, and the hardware configuration of its cluster: both transmons on the
/// feedline of slot 17, or q13 on its own of slot 16.
fn start(is_split: bool) -> (Emulators, HardwareConfig) {
    let options = Options {
        cluster: "clusterA".to_owned(),
        ..Options::default()
    };
    let (mut wiring, mut hardware) = (read("wiring.toml"), read("hardware_config.json"));
    if is_split {
        let feedline = wiring[..wiring.find("[drives.").unwrap()].to_owned();
        wiring = wiring.replace(
            &feedline,
            &format!(
                "{}{}",
                feedline.replace(r#""q12", "q13","#, r#""q12","#),
                feedline
                    .replace(r#""q12", "q13","#, r#""q13","#)
                    .replace("slot = 17", "slot = 16")
            ),
        );
        let mut config: serde_json::Value = serde_json::from_str(&hardware).unwrap();
        let graph = config["connectivity"]["graph"].as_array_mut().unwrap();
        let edge = graph.iter_mut().find(|edge| edge[1] == "q13:res").unwrap();
        edge[0] = "clusterA.module16.complex_output_0".into();
        hardware = config.to_string();
    }
    let emulators = Twin::start_from_text(&read("chip.toml"), &wiring, &options).unwrap();
    (
        emulators,
        HardwareConfig::from_json_or_yaml(&hardware).unwrap(),
    )
}

/// Runs the gates of a circuit on the chip's two qubits after its calibrations, and gives the
/// readings of `m[0]` and `m[1]` in each shot.
fn run((emulators, hardware): &(Emulators, HardwareConfig), gates: &str) -> Vec<[Complex64; 2]> {
    let calibrations = read("cz_20.qasm");
    let calibrations = &calibrations[..calibrations.find("qubit[2] q;").unwrap()];
    let program = format!("{calibrations}qubit[2] q;\nbit[2] m;\ndelay[500000ns];\n{gates}\n");
    let device = QuantumDevice::from_json_or_yaml(r#"{"elements": {}, "edges": {}}"#).unwrap();
    let compiled = qrace_control::compile(&program, SHOTS, &device, hardware).unwrap();
    let instructions = &compiled.clusters["clusterA"];
    let mut cluster = Cluster::connect(&emulators.cluster.get_address(), TIMEOUT).unwrap();
    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();
    let results = cluster.get_results(instructions).unwrap();
    let get_points = |label: &str| {
        let AcquisitionValues::Iq(points) = &results[label].values else {
            panic!("{label} is not a point in the IQ plane");
        };
        points.clone()
    };
    let (first, second) = (get_points("m[0]"), get_points("m[1]"));
    first.into_iter().zip(second).map(|(a, b)| [a, b]).collect()
}

/// The mean reading of each qubit over shots.
fn get_means(readings: &[[Complex64; 2]]) -> [Complex64; 2] {
    let count = readings.len() as f64;
    [0, 1].map(|qubit| readings.iter().map(|shot| shot[qubit]).sum::<Complex64>() / count)
}

/// The share of the shots in each of 00, 01, 10 and 11, `m[0]` first, each reading taken as the
/// level whose mean reading it is nearer.
fn get_shares(readings: &[[Complex64; 2]], levels: [[Complex64; 2]; 2]) -> [f64; 4] {
    let mut counts = [0.0; 4];
    for shot in readings {
        let bits = [0, 1].map(|qubit| {
            let [ground, excited] = levels.map(|level| (shot[qubit] - level[qubit]).norm());
            usize::from(excited < ground)
        });
        counts[2 * bits[0] + bits[1]] += 1.0;
    }
    counts.map(|count| count / readings.len() as f64)
}

/// The mean reading of each qubit in |0> and in |1>.
fn get_levels(emulators: &(Emulators, HardwareConfig)) -> [[Complex64; 2]; 2] {
    let ground = get_means(&run(emulators, MEASURE));
    let flipped = format!(
        "rxy(3.141592653589793, 0.0) q[0];\nrxy(3.141592653589793, 0.0) q[1];\n\
         barrier q[0], q[1];\n{MEASURE}"
    );
    [ground, get_means(&run(emulators, &flipped))]
}

/// A Bell pair, (|00> + |11>)/√2, reads 00 or 11 in each shot, about as often, whether its
/// qubits are read together or one after the other: the reading of the first leaves the second
/// in the level it is paired with.
fn check_bell_pair(is_split: bool) {
    let emulators = start(is_split);
    let measure = MEASURE;
    let levels = get_levels(&emulators);
    let bell = format!(
        "{}\n{}\ncz q[0], q[1];\n{}\nbarrier q[0], q[1];",
        H[0], H[1], H[1]
    );
    for (name, readout) in [
        ("together", measure.to_owned()),
        (
            "one after the other",
            "m[0] = measure q[0];\nbarrier q[0], q[1];\nm[1] = measure q[1];".to_owned(),
        ),
    ] {
        let shares = get_shares(&run(&emulators, &format!("{bell}\n{readout}")), levels);
        eprintln!("read {name}, split {is_split}: 00, 01, 10, 11 in {shares:?} of the shots");
        let [paired_ground, first, second, paired_excited] = shares;
        assert!(
            first + second < 0.15,
            "read {name}, a Bell pair reads 00, 01, 10 and 11 in {shares:?} of its shots"
        );
        assert!(
            (paired_ground - paired_excited).abs() < 0.2,
            "read {name}, a Bell pair reads 00, 01, 10 and 11 in {shares:?} of its shots"
        );
    }
}

#[test]
fn a_bell_pair_on_a_feedline_reads_alike_together_and_one_after_the_other() {
    check_bell_pair(false);
}

#[test]
fn a_bell_pair_on_two_feedlines_reads_alike_together_and_one_after_the_other() {
    check_bell_pair(true);
}

/// q1 in |+>, played with q0 through a CZ that leaves it so, keeps its superposition through a
/// reading of q0, as a projective measurement of q0 leaves it: turned about z before a Hadamard
/// gate, it reads 1 as often as the turn has it, in place of half the shots whatever the turn.
/// It precesses while q0 is read, so its fringe is taken at four turns, and its contrast is what
/// a reading would clear.
#[test]
fn a_superposition_outlasts_a_reading_of_the_transmon_it_is_played_with() {
    let emulators = start(false);
    let levels = get_levels(&emulators);
    let excited = [0.0, 0.5, 1.0, 1.5].map(|turn: f64| {
        let program = format!(
            "{}\ncz q[0], q[1];\nm[0] = measure q[0];\nbarrier q[0], q[1];\n\
             rz({}) q[1];\n{}\nm[1] = measure q[1];",
            H[1],
            turn * std::f64::consts::PI,
            H[1]
        );
        let shares = get_shares(&run(&emulators, &program), levels);
        eprintln!("turned by {turn}π: 00, 01, 10, 11 in {shares:?} of the shots");
        let [_, first, second, both] = shares;
        assert!(second + both < 0.1, "q0 reads 1 in {shares:?} of the shots");
        first + both
    });
    let contrast = (excited[0] - excited[2]).hypot(excited[1] - excited[3]);
    assert!(
        contrast > 0.6,
        "q1 reads 1 in {excited:?} of the shots as it is turned by 0, π/2, π and 3π/2: a \
         contrast of {contrast}"
    );
}
