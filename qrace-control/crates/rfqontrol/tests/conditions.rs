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

//! An `if` on what is measured, run on an emulated cluster for every outcome: what it plays is
//! what the program says.

mod utils;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use num_complex::Complex64;
use rfqontrol::compile;
use rfqontrol::qblox::{AcquisitionValues, Cluster, HardwareConfig};
use rfqontrol::schedule::QuantumDevice;
use rfqontrol_emulator::qblox::{ClusterConfig, Link, ModuleType, Outputs, Port, Tone};
use utils::{TIMEOUT, start_emulator};

const DEVICE: &str = include_str!("../examples/data/two_qubits_device_config.json");
const HARDWARE: &str = include_str!("../examples/data/two_qubits_hardware_config.json");
const QCM_SLOT: u32 = 2;
const QRM_SLOT: u32 = 4;
const FLUX_SLOT: u32 = 6;
const READOUT_LO: f64 = 7.65e9;
const READOUT_FREQUENCIES: [f64; 2] = [7.6e9, 7.7e9];
const DRIVE: Port = Port {
    slot: QCM_SLOT,
    index: 0,
};
/// The integration of a readout, in ns.
const READOUT: i64 = 1900;
/// A pulse of `q[0]`, in ns.
const PULSE: usize = 40;
/// A shot for each value of `c[1]` and `c[0]`.
const SHOTS: u32 = 4;

/// Reads out what each shot is to measure, and counts the pulses that `q[0]` was driven with
/// between the two readouts of a shot.
struct Script {
    /// When the readout before was.
    last: i64,
    /// How many readouts there were.
    readouts: usize,
    pulses: Arc<Mutex<Vec<usize>>>,
}

impl Link for Script {
    fn start_run(&mut self) {
        (self.last, self.readouts) = (-1, 0);
        self.pulses.lock().unwrap().clear();
    }

    fn get_arriving(
        &mut self,
        outputs: &dyn Outputs,
        _input: Port,
        start: i64,
        stop: i64,
    ) -> Vec<Tone> {
        // The scope asks for what arrives over a longer time, which no shot depends on.
        if stop - start != READOUT {
            return Vec::new();
        }
        if start != self.last {
            // The second readout of a shot is the one after what is played.
            if self.readouts % 2 == 1 {
                let samples = outputs
                    .get_tones(DRIVE, self.last, start)
                    .iter()
                    .flat_map(|tone| &tone.envelope)
                    .filter(|sample| sample.norm() > 1e-9)
                    .count();
                self.pulses
                    .lock()
                    .unwrap()
                    .push((samples + PULSE / 2) / PULSE);
            }
            self.last = start;
            self.readouts += 1;
        }
        let shot = (self.readouts - 1) / 2;
        let tones = READOUT_FREQUENCIES.iter().enumerate();
        tones
            .map(|(qubit, &frequency)| {
                let amplitude = if (shot >> qubit) & 1 == 1 { 0.2 } else { -0.2 };
                Tone {
                    start,
                    envelope: vec![Complex64::new(amplitude, 0.0); (stop - start) as usize],
                    frequency,
                    phase: (READOUT_LO * 1e-9 * start as f64).rem_euclid(1.0),
                    set_phase: 0.0,
                }
            })
            .collect()
    }
}

/// The device of the example, with both qubits read out alike: a condition on two results
/// needs them acquired at once.
fn get_device() -> QuantumDevice {
    let mut device: serde_json::Value =
        serde_json::from_str(&DEVICE.replace("NaN", "null")).unwrap();
    let elements = &mut device["elements"];
    let label = elements["q1"]["measure"]["acq_label"].clone();
    elements["q1"]["measure"] = elements["q0"]["measure"].clone();
    elements["q1"]["measure"]["acq_label"] = label;
    let text = device.to_string().replace("\"f12\":null", "\"f12\":NaN");
    QuantumDevice::from_json_or_yaml(&text).unwrap()
}

/// How many pulses `q[0]` is played in each shot between the readout of `c`, which `body`
/// starts with, and the readout that ends the shot.
///
/// Each shot starts with a `reset`, so that the result of the readout that ended the one before
/// is counted before this one sets its count back.
fn run(body: &str) -> Vec<usize> {
    let program =
        format!("OPENQASM 3; qubit[2] q; bit[2] c; bit e; reset q; {body} e = measure q[0];");
    let hardware = HardwareConfig::from_json_or_yaml(HARDWARE).unwrap();
    let compiled = compile(&program, SHOTS, &get_device(), &hardware)
        .unwrap_or_else(|error| panic!("{body}: {error}"));
    let instructions = &compiled.clusters["cluster0"];
    let emulator = start_emulator(&ClusterConfig {
        modules: BTreeMap::from([
            (QCM_SLOT, ModuleType::QcmRf),
            (QRM_SLOT, ModuleType::QrmRf),
            (FLUX_SLOT, ModuleType::Qcm),
        ]),
        ..ClusterConfig::default()
    });
    let pulses = Arc::new(Mutex::new(Vec::new()));
    emulator.set_link(Box::new(Script {
        last: -1,
        readouts: 0,
        pulses: Arc::clone(&pulses),
    }));
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();
    let results = cluster.get_results(instructions).unwrap();
    // What was measured is what the script says, so the conditions were on it.
    for (bit, shift) in [("c[0]", 0), ("c[1]", 1)] {
        let expected = (0..SHOTS).map(|shot| f64::from((shot >> shift) & 1));
        assert_eq!(
            results[bit].values,
            AcquisitionValues::Thresholded(expected.collect()),
            "{body}: {bit}"
        );
    }
    pulses.lock().unwrap().clone()
}

/// What a program plays in the shots where `c[1]` and `c[0]` are 00, 01, 10 and 11.
fn get_expected(pulses: impl Fn(bool, bool) -> usize) -> Vec<usize> {
    (0..SHOTS)
        .map(|shot| pulses(shot & 1 == 1, shot & 2 == 2))
        .collect()
}

#[test]
fn an_if_in_a_box_is_played_on_a_bit_measured_outside_it_or_in_another() {
    let outside = run("c = measure q; box[1us] { if (c[0]) { x q[0]; } }");
    assert_eq!(outside, get_expected(|a, _| usize::from(a)));
    let nested = run(
        "c = measure q; box[2us] { box[1us] { if (c[1]) { x q[0]; } else { x q[0]; x q[0]; } } }",
    );
    assert_eq!(nested, get_expected(|_, b| if b { 1 } else { 2 }));
    // Measured in one box and played on in the next, which is not on the qubit of the bit.
    let other = run("box[4us] { c = measure q; } box[1us] { if (c[1]) { x q[0]; } }");
    assert_eq!(other, get_expected(|_, b| usize::from(b)));
}

#[test]
fn an_if_in_another_is_played_on_both_conditions() {
    type Holds = fn(bool, bool) -> bool;
    let cases: [(&str, &str, Holds); 6] = [
        ("c[0]", "c[1]", |a, b| a && b),
        ("c[0]", "c", |a, _| a),
        ("c", "!c[0] || !c[1]", |a, b| a != b),
        ("c[0] ^ c[1]", "c", |a, b| a != b),
        ("c[0] == c[1]", "c[0]", |a, b| a && b),
        ("!c[0]", "c[0] == c[1]", |a, b| !a && !b),
    ];
    for (outer, inner, holds) in cases {
        let body = format!("c = measure q; if ({outer}) {{ if ({inner}) {{ x q[0]; }} }}");
        let expected = get_expected(|a, b| usize::from(holds(a, b)));
        assert_eq!(run(&body), expected, "{body}");
    }
}

#[test]
fn a_switch_whose_default_is_that_two_bits_differ_is_played_on_it() {
    let pulses = run(
        "c = measure q; switch (c) { case 0 { x q[0]; } case 3 { x q[0]; x q[0]; } \
         default { x q[0]; x q[0]; x q[0]; } }",
    );
    assert_eq!(
        pulses,
        get_expected(|a, b| match (a, b) {
            (false, false) => 1,
            (true, true) => 2,
            _ => 3,
        })
    );
}
