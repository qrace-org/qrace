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

//! What compiling for the device works out, played on an emulated cluster: the delays with a
//! stretch outside a box, and a `get_phase` of a clock that a virtual Z shifts.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use crate::utils::{TIMEOUT, start_emulator};
use qrace_control::compile;
use qrace_control::qblox::{Cluster, HardwareConfig};
use qrace_control::schedule::QuantumDevice;
use qrace_control_emulator::qblox::{ClusterConfig, Link, ModuleType, Outputs, Port, Tone};

const DEVICE: &str = include_str!("../../examples/data/two_qubits_device_config.json");
const HARDWARE: &str = include_str!("../../examples/data/two_qubits_hardware_config.json");
const QCM_SLOT: u32 = 2;
const QRM_SLOT: u32 = 4;
const FLUX_SLOT: u32 = 6;

/// What the drive outputs of `q[0]` and `q[1]` played.
type Played = Arc<Mutex<[Vec<Tone>; 2]>>;

/// Keeps what the drive outputs played by the time something is acquired.
struct Recorder(Played);

impl Link for Recorder {
    fn get_arriving(
        &mut self,
        outputs: &dyn Outputs,
        _input: Port,
        _start: i64,
        stop: i64,
    ) -> Vec<Tone> {
        *self.0.lock().unwrap() = [0, 1].map(|index| {
            let port = Port {
                cluster: 0,
                slot: QCM_SLOT,
                index,
            };
            outputs.get_tones(port, 0, stop)
        });
        Vec::new()
    }
}

/// When each pulse of an output starts, in ns, and the phase that was set on its carrier, in
/// turns. A pulse starts where something is played after at least 2 ns of nothing, or where
/// the set phase changes.
fn get_pulses(tones: &[Tone]) -> Vec<(i64, f64)> {
    let mut samples = BTreeMap::new();
    for tone in tones {
        for (offset, sample) in tone.envelope.iter().enumerate() {
            if sample.norm() > 1e-6 {
                samples.insert(tone.start + offset as i64, tone.set_phase);
            }
        }
    }
    let mut pulses = Vec::new();
    let mut last: Option<(i64, f64)> = None;
    for (time, phase) in samples {
        if last.is_none_or(|(before, of_before)| time > before + 2 || phase != of_before) {
            pulses.push((time, phase));
        }
        last = Some((time, phase));
    }
    pulses
}

#[test]
fn a_stretch_and_a_read_phase_are_played_as_the_device_times_them() {
    // Two echoes of `q[1]` spread over the three gates of `q[0]`, then a pulse on a frame of
    // the drive of `q[0]` shifted on by half of what a virtual Z made of its phase.
    let program = "OPENQASM 3; qubit[2] q; bit c; stretch a;
        cal { port q0_mw; frame q0_01 = newframe(q0_mw, 5.1e9, 0.0); }
        barrier q;
        x q[0]; x q[0]; x q[0];
        delay[a] q[1]; x q[1]; delay[2 * a] q[1]; x q[1]; delay[a] q[1];
        barrier q;
        rz(pi / 2) q[0];
        cal {
            barrier q0_01, q[0];
            shift_phase(q0_01, get_phase(q0_01) / 2);
            delay[100ns] q0_01;
            play(q0_01, constant(0.1, 40ns));
            barrier q0_01, q[0];
        }
        c = measure q[0];";
    let device = QuantumDevice::from_json_or_yaml(DEVICE).unwrap();
    let hardware = HardwareConfig::from_json_or_yaml(HARDWARE).unwrap();
    let compiled = compile(program, 1, &device, &hardware).unwrap();
    let instructions = &compiled.clusters["cluster0"];
    let emulator = start_emulator(&ClusterConfig {
        modules: BTreeMap::from([
            (QCM_SLOT, ModuleType::QcmRf),
            (QRM_SLOT, ModuleType::QrmRf),
            (FLUX_SLOT, ModuleType::Qcm),
        ]),
        ..ClusterConfig::default()
    });
    let played = Played::default();
    emulator.set_link(Box::new(Recorder(Arc::clone(&played))));
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();

    let [first, second] = played
        .lock()
        .unwrap()
        .clone()
        .map(|tones| get_pulses(&tones));
    let start = first[0].0;
    // `q[0]` plays 3 gates of 40 ns, and `q[1]` 2 of 20 ns: the stretch is 20 ns.
    let echoes: Vec<i64> = second.iter().map(|(time, _)| time - start).collect();
    assert_eq!(echoes.len(), 2, "{second:?}");
    for (time, expected) in echoes.iter().zip([20, 80]) {
        assert!((time - expected).abs() <= 2, "{echoes:?}");
    }
    let (time, phase) = *first.last().unwrap();
    assert!((time - start - 220).abs() <= 2, "{first:?}");
    // The rz leaves the phase at 270 degrees, and half of it on top is 45: an eighth of a
    // turn from that of the gates before.
    let turned = (phase - first[0].1).rem_euclid(1.0);
    assert!((turned - 0.125).abs() < 1e-3, "{first:?}");
}
