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

//! A lab's first measurements of a transmon, as OpenQASM 3 programs that qrace-control compiles and
//! runs on a cluster with the twin behind it. Each finds a value of the chip within what its
//! shots and its steps allow. The programs in `tests/data/cluster` read as tergite-twin's own
//! cluster reads them, from `tests/fixtures/twin_cluster.json`.

use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::path::Path;
use std::time::Duration;

use nalgebra::{Matrix3, Vector3};
use num_complex::Complex64;
use qrace_control::qblox::{AcquisitionValues, Cluster, HardwareConfig};
use qrace_control::schedule::QuantumDevice;
use qrace_control_emulator::qblox::{ClusterConfig, ClusterEmulator, DEFAULT_IDN, ModuleType};
use qrace_twin::{Chip, PhaseDirection, Twin, Wiring};
use serde_json::Value;

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");
const TIMEOUT: Duration = Duration::from_secs(60);
const SHOTS: u32 = 200;
/// The readout frequency between the dips of |0> and |1>, where they read farthest apart.
const READOUT_FREQUENCY: f64 = 6.4995e9;
/// The duration of a drive pulse, in ns, and the amplitude at which it is a pi pulse.
const PULSE_DURATION: u32 = 40;
const PI_AMPLITUDE: f64 = 0.5;
/// What tergite-twin's cluster reads of the programs in `tests/data/cluster`.
const CLUSTER_FIXTURE: &str = include_str!("fixtures/twin_cluster.json");
/// What tergite-twin's cluster scales its readings by: it writes a bin's integration times 2047
/// squared, where a driver of qblox-instruments divides it by 2048 squared.
const TERGITE_SCALE: f64 = (2047.0 / 2048.0) * (2047.0 / 2048.0);
/// What lets a transmon relax between shots, in µs: five times its T1.
const RESET: u32 = 300;

fn get_chip() -> Chip {
    Chip::read(&Path::new(DATA).join("chip.toml")).unwrap()
}

fn start(chip: Chip) -> ClusterEmulator {
    let wiring = Wiring::read(&Path::new(DATA).join("wiring.toml")).unwrap();
    let config = ClusterConfig {
        port: 0,
        idn: DEFAULT_IDN.to_owned(),
        modules: BTreeMap::from([(2, ModuleType::QcmRf), (4, ModuleType::QrmRf)]),
    };
    Twin::start(chip, wiring, "cluster", &config)
        .unwrap()
        .cluster
}

/// Runs a program of captures `c[0]`, `c[1]` and so on, and gives the mean of each over the
/// shots.
fn run(emulator: &ClusterEmulator, program: &str) -> Vec<Complex64> {
    run_shots(emulator, program, SHOTS)
}

fn run_shots(emulator: &ClusterEmulator, program: &str, shots: u32) -> Vec<Complex64> {
    let read = |name: &str| std::fs::read_to_string(Path::new(DATA).join(name)).unwrap();
    let device = QuantumDevice::from_json_or_yaml(&read("device_config.yaml")).unwrap();
    let hardware = HardwareConfig::from_json_or_yaml(&read("hardware_config.json")).unwrap();
    let compiled = qrace_control::compile(program, shots, &device, &hardware).unwrap();
    let instructions = &compiled.clusters["cluster"];
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();
    let mut values = BTreeMap::new();
    for (label, result) in cluster.get_results(instructions).unwrap() {
        let AcquisitionValues::Iq(points) = result.values else {
            panic!("{label} is not a point in the IQ plane");
        };
        let index: usize = label[2..label.len() - 1].parse().unwrap();
        values.insert(
            index,
            points.iter().sum::<Complex64>() / points.len() as f64,
        );
    }
    values.into_values().collect()
}

/// A program of `count` steps, each `step` with `i` the index of the step, then read out at
/// a frequency into `c[i]`. The transmon relaxes before each step.
fn get_program(count: usize, drive_frequency: f64, readout_frequency: f64, step: &str) -> String {
    format!(
        "OPENQASM 3;
defcalgrammar \"openpulse\";
bit[{count}] c;
cal {{
    port q0_mw;
    port q0_res;
    frame q0_01 = newframe(q0_mw, {drive_frequency:e}, 0.0);
    frame q0_ro = newframe(q0_res, {readout_frequency:e}, 0.0);
    @qrace.clock q0.ro
    frame q0_acquire = newframe(q0_res, {readout_frequency:e}, 0.0);
}}
cal {{
    for int i in [0:{last}] {{
        delay[{RESET}us] q0_01, q0_ro, q0_acquire;
        barrier q0_01, q0_ro, q0_acquire;
        {step}
        barrier q0_01, q0_ro, q0_acquire;
        play(q0_ro, constant(0.05, 1200ns));
        delay[100ns] q0_acquire;
        c[i] = capture_v1(q0_acquire, 1us);
    }}
}}
",
        last = count - 1,
    )
}

/// How far each reading is from the first towards the farthest, from 0 to 1.
fn get_contrast(readings: &[Complex64]) -> Vec<f64> {
    let distances: Vec<f64> = readings
        .iter()
        .map(|reading| (reading - readings[0]).norm())
        .collect();
    let farthest = distances.iter().copied().fold(0.0, f64::max);
    distances
        .iter()
        .map(|distance| distance / farthest)
        .collect()
}

fn get_index_of_least(values: &[f64]) -> usize {
    let mut indices: Vec<usize> = (0..values.len()).collect();
    indices.sort_by(|left, right| values[*left].total_cmp(&values[*right]));
    indices[0]
}

/// The frequency, in cycles a step up to the highest, of the sinusoid of any offset, amplitude
/// and phase that fits the values best by least squares.
fn get_frequency(values: &[f64], highest: f64) -> f64 {
    let steps = 4000;
    let get_residual = |frequency: f64| {
        let rows: Vec<Vector3<f64>> = (0..values.len())
            .map(|index| {
                let angle = TAU * frequency * index as f64;
                Vector3::new(1.0, angle.cos(), angle.sin())
            })
            .collect();
        let normal: Matrix3<f64> = rows.iter().map(|row| row * row.transpose()).sum();
        let projected: Vector3<f64> = rows
            .iter()
            .zip(values)
            .map(|(row, value)| row * *value)
            .sum();
        let Some(fit) = normal.lu().solve(&projected) else {
            return f64::INFINITY;
        };
        rows.iter()
            .zip(values)
            .map(|(row, value)| (value - row.dot(&fit)).powi(2))
            .sum::<f64>()
    };
    let frequencies = (1..=steps).map(|step| highest * f64::from(step) / f64::from(steps));
    frequencies
        .min_by(|left, right| get_residual(*left).total_cmp(&get_residual(*right)))
        .unwrap()
}

#[test]
fn resonator_spectroscopy_finds_the_dip_of_the_ground_state() {
    let emulator = start(get_chip());
    let frequencies: Vec<f64> = (0..41)
        .map(|step| 6.496e9 + f64::from(step) * 0.2e6)
        .collect();
    let steps: String = frequencies
        .iter()
        .enumerate()
        .map(|(index, frequency)| {
            format!("if (i == {index}) {{ set_frequency(q0_ro, {frequency:e}); }}")
        })
        .collect();
    let program = get_program(frequencies.len(), 4.8e9, frequencies[0], &steps);

    let readings = run(&emulator, &program);

    let magnitudes: Vec<f64> = readings.iter().map(|reading| reading.norm()).collect();
    let found = frequencies[get_index_of_least(&magnitudes)];
    assert!((found - 6.5e9).abs() <= 0.2e6, "the dip is at {found}");
}

#[test]
fn qubit_spectroscopy_finds_the_frequency_of_the_transmon() {
    let emulator = start(get_chip());
    let frequencies: Vec<f64> = (0..41)
        .map(|step| 4.79e9 + f64::from(step) * 0.5e6)
        .collect();
    let step = "set_frequency(q0_01, 4.79e9 + 0.5e6 * i); delay[4ns] q0_01; \
                play(q0_01, constant(0.02, 2us));";
    let program = get_program(frequencies.len(), 4.79e9, READOUT_FREQUENCY, step);

    let readings = run(&emulator, &program);

    let contrast = get_contrast(&readings);
    let inverted: Vec<f64> = contrast.iter().map(|value| -value).collect();
    let found = frequencies[get_index_of_least(&inverted)];
    assert!((found - 4.8e9).abs() <= 0.5e6, "the transmon is at {found}");
}

#[test]
fn a_rabi_oscillation_finds_the_pi_pulse() {
    let emulator = start(get_chip());
    let amplitudes: Vec<f64> = (0..21).map(|step| f64::from(step) * 0.05).collect();
    let step = format!("play(q0_01, constant(0.05 * i + 0.0, {PULSE_DURATION}ns));");
    let program = get_program(amplitudes.len(), 4.8e9, READOUT_FREQUENCY, &step);

    let readings = run(&emulator, &program);

    // The transmon is turned a whole turn at twice the pi pulse's amplitude.
    let contrast = get_contrast(&readings);
    let turns_per_step = get_frequency(&contrast, 0.25);
    let found = 0.05 / turns_per_step / 2.0;
    assert!(
        (found - PI_AMPLITUDE).abs() < 0.02,
        "the pi pulse is at {found}"
    );
}

/// The fringes of a Ramsey measurement: two half pi pulses, on a frame detuned by 1 MHz,
/// `wait` steps of 50 ns apart, the second turned by a phase that grows at a rate in Hz.
fn get_fringe_frequency(chip: Chip, phase_rate: f64) -> f64 {
    let emulator = start(chip);
    let count = 40;
    let half = PI_AMPLITUDE / 2.0;
    let step = format!(
        "play(q0_01, constant({half}, {PULSE_DURATION}ns));
        delay[50ns * i + 4ns] q0_01;
        shift_phase(q0_01, {phase} * i);
        play(q0_01, constant({half}, {PULSE_DURATION}ns));
        shift_phase(q0_01, -{phase} * i);",
        phase = TAU * phase_rate * 50e-9,
    );
    let program = get_program(count, 4.801e9, READOUT_FREQUENCY, &step);

    let readings = run(&emulator, &program);

    let contrast = get_contrast(&readings);
    get_frequency(&contrast, 0.25) / 50e-9
}

#[test]
fn a_ramsey_measurement_finds_the_detuning() {
    let found = get_fringe_frequency(get_chip(), 0.0);
    assert!((found - 1e6).abs() < 0.03e6, "the fringes are at {found}");
}

#[test]
fn a_phase_shift_turns_the_drive_the_way_its_transmon_has_it() {
    // A phase that grows at 0.4 MHz turns the carrier ahead, adding to the detuning, or behind,
    // taking from it.
    let mut ahead = get_chip();
    ahead.transmons.get_mut("q0").unwrap().phase_direction = PhaseDirection::Ahead;
    let behind = get_chip();

    let found = [
        get_fringe_frequency(ahead, 0.4e6),
        get_fringe_frequency(behind, 0.4e6),
    ];

    assert!((found[0] - 1.4e6).abs() < 0.03e6, "ahead: {}", found[0]);
    assert!((found[1] - 0.6e6).abs() < 0.03e6, "behind: {}", found[1]);
}

#[test]
fn a_relaxation_finds_t1() {
    let emulator = start(get_chip());
    let waits: Vec<f64> = (0..16).map(|step| f64::from(step) * 10e-6).collect();
    let step = format!(
        "play(q0_01, constant({PI_AMPLITUDE}, {PULSE_DURATION}ns));
        delay[10us * i + 4ns] q0_01;"
    );
    let mut program = get_program(waits.len() + 1, 4.8e9, READOUT_FREQUENCY, &step);
    // The last step reads the ground state, as the first reads the excited one.
    program = program.replace("for int i in [0:16]", "for int i in [0:15]");
    program = program.replace(
        "    }\n}\n",
        "    }\n    delay[300us] q0_01, q0_ro, q0_acquire;\n    barrier q0_01, q0_ro, q0_acquire;\n    \
         play(q0_ro, constant(0.05, 1200ns));\n    delay[100ns] q0_acquire;\n    \
         c[16] = capture_v1(q0_acquire, 1us);\n}\n",
    );

    let readings = run(&emulator, &program);

    let ground = readings[16];
    let span = readings[0] - ground;
    let excited: Vec<f64> = readings[..16]
        .iter()
        .map(|reading| ((reading - ground) * span.conj()).re / span.norm_sqr())
        .collect();
    // The slope of the logarithm, over the first 100 µs where the population is well above
    // its noise.
    let points: Vec<(f64, f64)> = waits[..11]
        .iter()
        .zip(&excited)
        .map(|(wait, population)| (*wait, population.max(1e-3).ln()))
        .collect();
    let mean_x = points.iter().map(|point| point.0).sum::<f64>() / points.len() as f64;
    let mean_y = points.iter().map(|point| point.1).sum::<f64>() / points.len() as f64;
    let slope = points
        .iter()
        .map(|(x, y)| (x - mean_x) * (y - mean_y))
        .sum::<f64>()
        / points
            .iter()
            .map(|(x, _)| (x - mean_x).powi(2))
            .sum::<f64>();
    let found = -1.0 / slope;
    assert!((found - 60e-6).abs() < 6e-6, "T1 is {found}");
}

/// Each reading is that of tergite-twin's cluster, but for the noise: the two draw the level
/// of every shot and the noise on it from generators of their own. A reading is between those of
/// |0> and |1>, `population` of the way, and the two differ along and across that line by at
/// most five standard deviations of the difference, and by about one in the mean.
#[test]
fn programs_read_as_on_the_cluster_of_tergite_twin() {
    let fixture: Value = serde_json::from_str(CLUSTER_FIXTURE).unwrap();
    let shots = u32::try_from(fixture["shots"].as_u64().unwrap()).unwrap();
    let get_readings = |name: &str| -> Vec<Complex64> {
        serde_json::from_value::<Vec<[f64; 2]>>(fixture["readings"][name].clone())
            .unwrap()
            .into_iter()
            .map(|[re, im]| Complex64::new(re, im) / TERGITE_SCALE)
            .collect()
    };
    // The Rabi oscillation starts with no drive, and has a pi pulse as its sixth step.
    let rabi = get_readings("rabi");
    let (ground, span) = (rabi[0], rabi[5] - rabi[0]);
    let count = f64::from(shots);
    let wiring = Wiring::read(&Path::new(DATA).join("wiring.toml")).unwrap();
    // The feedline's noise is given over 1 µs, as long as each capture.
    let readout_noise = wiring.feedlines[0].noise;
    let emulator = start(get_chip());
    let mut squares = Vec::new();
    for name in ["rabi", "t1", "ramsey"] {
        let program =
            std::fs::read_to_string(Path::new(DATA).join(format!("cluster/{name}.qasm"))).unwrap();
        let expected = get_readings(name);

        let readings = run_shots(&emulator, &program, shots);

        assert_eq!(readings.len(), expected.len());
        for (index, (reading, expected)) in readings.iter().zip(&expected).enumerate() {
            let get_population = |value: Complex64| ((value - ground) / span).re;
            let population = ((get_population(*reading) + get_population(*expected)) / 2.0)
                .clamp(1.0 / count, 1.0 - 1.0 / count);
            // Each mean has the variance of its drawn levels along the line, and of the noise.
            let noise = (readout_noise / span.norm()).powi(2) / count;
            let along = 2.0 * (population * (1.0 - population) / count + noise);
            let across = 2.0 * noise;
            let difference = (reading - expected) / span;
            for (part, variance) in [(difference.re, along), (difference.im, across)] {
                let deviations = part / variance.sqrt();
                assert!(
                    deviations.abs() < 5.0,
                    "{name}[{index}] is {reading}, and on tergite-twin {expected}: \
                     {deviations:.1} standard deviations"
                );
                squares.push(deviations * deviations);
            }
        }
    }
    let mean = squares.iter().sum::<f64>() / squares.len() as f64;
    eprintln!(
        "mean square {mean:.2}, largest {:.2}",
        squares.iter().copied().fold(0.0, f64::max).sqrt()
    );
    assert!(
        mean < 2.0,
        "the readings differ by {mean:.2} variances in the mean"
    );
}

/// A seeded twin repeats a series of runs, and each run of the series draws its own noise.
#[test]
fn twins_of_one_seed_read_the_same_runs_the_same_and_each_run_anew() {
    let step = format!("play(q0_01, constant(0.025 * i, {PULSE_DURATION}ns));");
    let program = get_program(4, 4.8e9, READOUT_FREQUENCY, &step);
    let read_twice = || {
        let emulator = start(get_chip());
        [run(&emulator, &program), run(&emulator, &program)]
    };

    let [first, second] = read_twice();

    assert_eq!([first.clone(), second.clone()], read_twice());
    assert_ne!(first, second);
}

/// A transmon whose bath excites it is read in |1> about as often as its residual population,
/// though nothing drives it.
#[test]
fn a_residual_population_is_read_without_a_drive() {
    let step = format!("play(q0_01, constant({PI_AMPLITUDE} * i, {PULSE_DURATION}ns));");
    let program = get_program(2, 4.8e9, READOUT_FREQUENCY, &step);
    let excited_at_rest = |residual_population: f64| {
        let mut chip = get_chip();
        chip.transmons.get_mut("q0").unwrap().residual_population = residual_population;
        run(&start(chip), &program)
    };

    let cold = excited_at_rest(0.0);
    let warm = excited_at_rest(0.2);

    // From the ground state of the cold chip towards its excited state.
    let span = cold[1] - cold[0];
    let excited = ((warm[0] - cold[0]) * span.conj()).re / span.norm_sqr();
    // 0.19 of |1> and 0.05 of |2> at rest, over 200 shots.
    assert!((0.12..0.35).contains(&excited), "{excited} excited at rest");
}
